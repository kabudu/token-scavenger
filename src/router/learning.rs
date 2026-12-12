//! Local template inference shared by offline and live workflows.
use super::extraction::CompiledRecipe;
use serde::{Deserialize, Serialize};
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Case {
    pub input: String,
    /// Null means the recipe must abstain.
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub expected: Option<Expected>,
}

type Expected = std::collections::BTreeMap<String, String>;

pub(crate) fn infer(cases: &[Case], instruction: &str) -> Result<Vec<u8>, &'static str> {
    use serde_json::json;
    let mut positive = cases.iter().filter_map(|case| {
        case.expected.as_ref().map(|fields| {
            (
                case.input
                    .lines()
                    .take(super::extraction::MAX_LINES + 1)
                    .collect::<Vec<_>>(),
                fields,
            )
        })
    });
    let (first, fields) = positive.next().ok_or("missing training hits")?;
    let others = positive.collect::<Vec<_>>();
    if others.is_empty()
        || first.len() > super::extraction::MAX_LINES
        || fields.is_empty()
        || fields.len() >= first.len()
        || others
            .iter()
            .any(|(lines, values)| lines.len() != first.len() || !fields.keys().eq(values.keys()))
    {
        return Err("provide at least two consistent labelled examples");
    }
    let mut lines: Vec<_> = first
        .iter()
        .map(|text| json!({"op":"exact","text":text}))
        .collect();
    for (field, value) in fields {
        if value.is_empty() || others.iter().all(|(_, values)| values[field] == *value) {
            return Err("vary every field across training examples");
        }
        let mut candidates = first.iter().enumerate().filter_map(|(index, line)| {
            let (prefix, suffix) = line.split_once(value)?;
            if prefix.trim().is_empty() || suffix.contains(value) {
                return None;
            }
            others
                .iter()
                .all(|(rows, values)| {
                    rows[index]
                        .strip_prefix(prefix)
                        .and_then(|s| s.strip_suffix(suffix))
                        == Some(values[field].as_str())
                })
                .then_some((index, prefix, suffix))
        });
        let (index, prefix, suffix) = candidates.next().ok_or("no unique labelled line")?;
        if candidates.next().is_some() || lines[index]["op"] != "exact" {
            return Err("ambiguous training examples");
        }
        let values = std::iter::once(value).chain(others.iter().map(|(_, values)| &values[field]));
        let validator = if values
            .clone()
            .all(|v| v.bytes().all(|b| b.is_ascii_digit()))
        {
            "digits"
        } else if values
            .clone()
            .all(|v| chrono::NaiveDate::parse_from_str(v, "%Y-%m-%d").is_ok())
        {
            "date"
        } else {
            "text"
        };
        lines[index] = json!({"op":"capture","field":field,"prefix":prefix,"suffix":suffix,"validator":validator});
    }
    serde_json::to_vec(&json!({"version":1,"instruction":instruction,"lines":lines}))
        .map_err(|_| "invalid recipe")
}

pub(crate) fn same_fields(
    result: &crate::router::extraction::Extraction<'_>,
    expected: &Expected,
) -> bool {
    result.len() == expected.len()
        && result
            .iter()
            .all(|(key, value)| expected.get(key).map(String::as_str) == Some(*value))
}

pub(crate) fn matches_expected(recipe: &CompiledRecipe, case: &Case) -> bool {
    match (recipe.evaluate(&case.input), &case.expected) {
        (Ok(value), Some(expected)) => same_fields(&value, expected),
        (Err(_), None) => true,
        _ => false,
    }
}

use crate::api::openai::chat::{ChatRequest, ChatResponse};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    sync::Mutex,
    time::Duration,
};
use uuid::Uuid;

const WINDOW: Duration = Duration::from_secs(1800);
const TRAIN: usize = 3;
const VERIFY: usize = 5;

#[derive(Default)]
pub(crate) struct Learner(Mutex<HashMap<String, Session>>);

struct Session {
    id: Uuid,
    expires: tokio::time::Instant,
    permits: std::sync::Arc<tokio::sync::Semaphore>,
    timer: tokio::task::AbortHandle,
    project: String,
    prompt: Option<String>,
    seen: HashSet<[u8; 32]>,
    training: Vec<Case>,
    draft: Option<(String, CompiledRecipe)>,
    verified: usize,
    rejected: bool,
}

pub(crate) struct Observation {
    _permit: tokio::sync::OwnedSemaphorePermit,
    id: Uuid,
    group: String,
    prompt: String,
    input: String,
}

impl Learner {
    pub fn start(
        self: &std::sync::Arc<Self>,
        group: String,
        project: String,
    ) -> Result<(), &'static str> {
        let id = Uuid::new_v4();
        let mut sessions = self.0.lock().unwrap();
        if sessions.len() >= 16 || sessions.contains_key(&group) {
            return Err("Learning capacity reached or group already learning");
        }
        let expires = tokio::time::Instant::now() + WINDOW;
        let learner = std::sync::Arc::downgrade(self);
        let timer = tokio::spawn(async move {
            tokio::time::sleep_until(expires).await;
            if let Some(learner) = learner.upgrade() {
                learner.0.lock().unwrap().retain(|_, s| s.id != id);
            }
        })
        .abort_handle();
        sessions.insert(
            group,
            Session {
                id,
                expires,
                permits: std::sync::Arc::new(tokio::sync::Semaphore::new(TRAIN + VERIFY)),
                timer,
                project,
                prompt: None,
                seen: Default::default(),
                training: Vec::new(),
                draft: None,
                verified: 0,
                rejected: false,
            },
        );
        Ok(())
    }

    pub fn cancel(&self, group: &str) {
        self.0.lock().unwrap().remove(group);
    }
    pub fn clear(&self) {
        self.0.lock().unwrap().clear();
    }

    pub fn capture(&self, req: &ChatRequest, project: &str) -> Option<Observation> {
        let sessions = self.0.try_lock().ok()?;
        let session = sessions.get(&req.model)?;
        if session.expired()
            || session.project != project
            || session.verified == VERIFY
            || session.rejected
            || !super::extraction::wire_eligible(req)
        {
            return None;
        }
        let prompt = req.messages.values[0].content.as_ref()?.as_str()?;
        let input = req.messages.values[1].content.as_ref()?.as_str()?;
        if prompt.len() > 4096
            || prompt.trim().is_empty()
            || input.len() > super::extraction::MAX_INPUT_BYTES
            || session.prompt.as_deref().is_some_and(|p| p != prompt)
        {
            return None;
        }
        Some(Observation {
            _permit: session.permits.clone().try_acquire_owned().ok()?,
            id: session.id,
            group: req.model.clone(),
            prompt: prompt.to_owned(),
            input: input.to_owned(),
        })
    }

    pub fn observe(&self, sample: Observation, response: &ChatResponse) {
        let [choice] = response.choices.as_slice() else {
            return;
        };
        if choice.finish_reason.as_deref() != Some("stop")
            || choice.message.role != "assistant"
            || choice.message.tool_calls.is_some()
        {
            return;
        }
        let Some(content) = choice
            .message
            .content
            .as_deref()
            .filter(|s| s.len() <= 4096)
        else {
            return;
        };
        // Bound temporary storage and normalize CRLF and the optional final newline.
        let mut hash = Sha256::new();
        for (index, line) in sample.input.lines().enumerate() {
            if index == super::extraction::MAX_LINES {
                return;
            }
            hash.update(line.as_bytes());
            hash.update(b"\n");
        }
        let fingerprint = hash.finalize().into();
        let labels = serde_json::from_str::<Labels>(content);
        let Ok(mut sessions) = self.0.try_lock() else {
            return;
        };
        let Some(session) = sessions.get_mut(&sample.group) else {
            return;
        };
        if session.expired()
            || session.id != sample.id
            || session.verified == VERIFY
            || session.rejected
            || session.prompt.as_ref().is_some_and(|p| p != &sample.prompt)
        {
            return;
        }
        let Ok(Labels(expected)) = labels else {
            if session
                .draft
                .as_ref()
                .is_some_and(|(_, recipe)| recipe.evaluate(&sample.input).is_ok())
            {
                session.reject();
            }
            return;
        };
        if let Some((_, recipe)) = &session.draft {
            if let Ok(result) = recipe.evaluate(&sample.input) {
                if !same_fields(&result, &expected) {
                    session.reject();
                } else if session.seen.insert(fingerprint) {
                    session.verified += 1;
                }
            }
            return;
        }
        let case = Case {
            input: sample.input,
            expected: Some(expected),
        };
        if !session.seen.insert(fingerprint) {
            if session.training.iter().any(|old| {
                old.input.lines().eq(case.input.lines()) && old.expected != case.expected
            }) {
                session.reject();
            }
            return;
        }
        session.prompt.get_or_insert(sample.prompt);
        session.training.push(case);
        if session.training.len() == TRAIN {
            session.draft = session.build();
            session.training.clear();
            if session.draft.is_none() {
                session.reject();
            }
        }
    }

    pub fn overview(&self) -> Vec<Value> {
        self.0.lock().unwrap().iter().filter(|(_,s)|!s.expired()).map(|(group,s)|{
            json!({"session":s.id.to_string(),"group":group,"project":s.project,"status":s.phase(),"seconds":s.expires.saturating_duration_since(tokio::time::Instant::now()).as_secs(),
            "training":s.seen.len().min(TRAIN),"target":TRAIN,"verified":s.verified,"required":VERIFY})
        }).collect()
    }

    pub fn status(&self, group: &str) -> Value {
        let sessions = self.0.lock().unwrap();
        let Some(s) = sessions.get(group).filter(|s| !s.expired()) else {
            return json!({"status":"inactive"});
        };
        let status = s.phase();
        let mut report = json!({"session":s.id.to_string(),"status":status,"project":s.project,"group":group,"distinct_inputs":s.seen.len(),"verified":s.verified,"required":VERIFY});
        if let Some((recipe, _)) = &s.draft {
            report["template"] = serde_json::from_str(recipe).unwrap();
            if s.verified == VERIFY {
                report["approval"] =
                    json!({"routing":{"approve_learning":{"group":group,"id":s.id.to_string()}}});
            }
        }
        report
    }

    pub fn approval(&self, group: &str, id: &str) -> Option<Value> {
        let sessions = self.0.lock().ok()?;
        let s = sessions.get(group)?;
        if s.expired() || s.verified != VERIFY || s.id.to_string() != id {
            return None;
        }
        let (recipe, _) = s.draft.as_ref()?;
        Some(
            json!({"group":group,"project":s.project,"recipe":{"json":recipe,"sha256":format!("{:x}",Sha256::digest(recipe.as_bytes()))}}),
        )
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.timer.abort();
    }
}

impl Session {
    fn phase(&self) -> &'static str {
        if self.rejected {
            "rejected"
        } else if self.verified == VERIFY {
            "ready"
        } else if self.draft.is_some() {
            "verifying"
        } else {
            "learning"
        }
    }

    fn expired(&self) -> bool {
        tokio::time::Instant::now() >= self.expires
    }

    fn reject(&mut self) {
        self.rejected = true;
        self.training.clear();
        self.prompt = None;
        self.draft = None;
    }
    fn build(&self) -> Option<(String, CompiledRecipe)> {
        let bytes = infer(&self.training, self.prompt.as_deref()?).ok()?;
        let compiled = CompiledRecipe::compile(&bytes).ok()?;
        for case in &self.training {
            if !matches_expected(&compiled, case)
                || compiled
                    .evaluate(&format!("{}\nUnexpected: extra", case.input))
                    .is_ok()
            {
                return None;
            }
        }
        Some((String::from_utf8(bytes).ok()?, compiled))
    }
}

// A map's default deserializer silently takes the last duplicate value.
#[derive(Deserialize)]
struct Labels(#[serde(deserialize_with = "unique_labels")] Expected);

fn unique_labels<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Expected, D::Error> {
    struct Fields;
    impl<'de> serde::de::Visitor<'de> for Fields {
        type Value = Expected;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("unique string fields")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Expected, A::Error> {
            let mut fields = Expected::new();
            while let Some((key, value)) = map.next_entry()? {
                if fields.len() >= 31 || fields.insert(key, value).is_some() {
                    return Err(serde::de::Error::custom("ambiguous labels"));
                }
            }
            Ok(fields)
        }
    }
    deserializer.deserialize_map(Fields)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn bounds_inflight_observations_and_releases_dropped_requests() {
        let learner = std::sync::Arc::new(Learner::default());
        learner.start("g".into(), "p".into()).unwrap();
        let req: ChatRequest = serde_json::from_value(json!({"model":"g","messages":[
            {"role":"system","content":"extract"},{"role":"user","content":"line"}],
            "response_format":{"type":"json_object"}}))
        .unwrap();
        let samples: Vec<_> = (0..TRAIN + VERIFY)
            .map(|_| learner.capture(&req, "p").unwrap())
            .collect();
        assert!(learner.capture(&req, "p").is_none());
        drop(samples);
        assert!(learner.capture(&req, "p").is_some());
    }

    #[test]
    fn ambiguous_model_output_cannot_label_a_sample() {
        for text in [r#"{"x":"a","x":"b"}"#, r#"{"x":null}"#, r#"{"x":1}"#] {
            assert!(serde_json::from_str::<Labels>(text).is_err());
        }
    }
}
