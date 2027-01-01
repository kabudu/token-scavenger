-- December 2026 catalog refresh: replace deprecated/retired models in
-- unmodified seeded smart model groups and remove retired curated model rows.
-- Every UPDATE/DELETE guards against operator edits and live discovery rows.

UPDATE model_groups
SET target_json = '[{"model":"gemini-2.5-flash","provider":"google"},{"model":"openai/gpt-oss-120b","provider":"groq"},{"model":"gpt-oss-120b","provider":"cerebras"},{"model":"z-ai/glm-5.3:free","provider":"openrouter"}]',
    updated_at = datetime('now')
WHERE name = 'chat:default'
  AND target_json = '[{"model":"gemini-2.5-flash","provider":"google"},{"model":"llama-3.3-70b","provider":"cerebras"},{"model":"openai/gpt-oss-120b","provider":"groq"}]';

UPDATE model_groups
SET target_json = '[{"model":"openai/gpt-oss-20b","provider":"groq"},{"model":"gemini-2.5-flash-lite","provider":"google"},{"model":"qwen-3.8-27b","provider":"cerebras"},{"model":"llama3.2","provider":"ollama"}]',
    updated_at = datetime('now')
WHERE name = 'fast:chat'
  AND target_json = '[{"model":"openai/gpt-oss-20b","provider":"groq"},{"model":"gemini-2.5-flash-lite","provider":"google"},{"model":"llama3.1-8b","provider":"cerebras"},{"model":"llama3.2","provider":"ollama"}]';

UPDATE model_groups
SET target_json = '[{"model":"z-ai/glm-5.3:free","provider":"openrouter"},{"model":"deepseek-ai/DeepSeek-V3","provider":"siliconflow"},{"model":"qwen2.5-coder:7b","provider":"ollama"},{"model":"ministral-8b-latest","provider":"mistral"}]',
    updated_at = datetime('now')
WHERE name = 'cheap:code'
  AND target_json = '[{"model":"cohere/north-mini-code:free","provider":"openrouter"},{"model":"deepseek-ai/DeepSeek-V3","provider":"siliconflow"},{"model":"qwen2.5-coder:7b","provider":"ollama"},{"model":"open-mistral-nemo","provider":"mistral"}]';

UPDATE model_groups
SET target_json = '[{"model":"gpt-oss-120b","provider":"cerebras"},{"model":"openai/gpt-oss-120b","provider":"groq"},{"model":"nvidia/nemotron-3-ultra-550b-a55b:free","provider":"openrouter"},{"model":"deepseek-v4-pro","provider":"deepseek"},{"model":"grok-4.20-reasoning","provider":"xai"},{"model":"gpt-5.4","provider":"openai"}]',
    updated_at = datetime('now')
WHERE name = 'reasoning:deep'
  AND target_json = '[{"model":"gpt-oss-120b","provider":"cerebras"},{"model":"openai/gpt-oss-120b","provider":"groq"},{"model":"deepseek-ai/DeepSeek-V3","provider":"siliconflow"},{"model":"deepseek-v4-pro","provider":"deepseek"},{"model":"grok-4.20-reasoning","provider":"xai"}]';

UPDATE model_groups
SET target_json = '[{"model":"gemini-2.5-flash","provider":"google"},{"model":"google/gemma-4-31b-it:free","provider":"openrouter"},{"model":"gpt-4o-mini","provider":"github-models"},{"model":"gpt-4.1-mini","provider":"openai"}]',
    updated_at = datetime('now')
WHERE name = 'vision:balanced'
  AND target_json = '[{"model":"gemini-2.5-flash","provider":"google"},{"model":"google/gemma-3-27b-it:free","provider":"openrouter"},{"model":"gpt-4o-mini","provider":"github-models"}]';

UPDATE model_groups
SET target_json = '[{"model":"gemini-2.5-flash","provider":"google"},{"model":"openrouter/free","provider":"openrouter"},{"model":"glm-4.7-flash","provider":"zai"}]',
    updated_at = datetime('now')
WHERE name = 'longctx:frontier'
  AND target_json = '[{"model":"gemini-2.5-flash","provider":"google"},{"model":"openrouter/free","provider":"openrouter"},{"model":"glm-4.5-flash","provider":"zai"}]';

UPDATE model_groups
SET target_json = '[{"model":"openai/gpt-oss-20b","provider":"groq"},{"model":"gemini-2.5-flash-lite","provider":"google"},{"model":"qwen-3.8-27b","provider":"cerebras"}]',
    updated_at = datetime('now')
WHERE name = 'agent-economy'
  AND target_json = '[{"model":"openai/gpt-oss-20b","provider":"groq"},{"model":"gemini-2.5-flash-lite","provider":"google"},{"model":"llama3.1-8b","provider":"cerebras"}]';

UPDATE model_groups
SET target_json = '[{"model":"gemini-2.5-flash","provider":"google"},{"model":"openai/gpt-oss-120b","provider":"groq"},{"model":"gpt-oss-120b","provider":"cerebras"}]',
    updated_at = datetime('now')
WHERE name = 'agent-standard'
  AND target_json = '[{"model":"gemini-2.5-flash","provider":"google"},{"model":"llama-3.3-70b","provider":"cerebras"},{"model":"openai/gpt-oss-120b","provider":"groq"}]';

UPDATE model_groups
SET target_json = '[{"model":"gpt-oss-120b","provider":"cerebras"},{"model":"z-ai/glm-5.3:free","provider":"openrouter"},{"model":"deepseek-v4-pro","provider":"deepseek"},{"model":"gpt-5.4-mini","provider":"openai"}]',
    updated_at = datetime('now')
WHERE name = 'agent-advanced'
  AND target_json = '[{"model":"gpt-oss-120b","provider":"cerebras"},{"model":"cohere/north-mini-code:free","provider":"openrouter"},{"model":"deepseek-v4-pro","provider":"deepseek"}]';

-- Remove retired curated rows only (preserves live discovered rows).
DELETE FROM models
WHERE metadata_json LIKE '%"source":"curated"%'
  AND (
    (provider_id = 'openrouter' AND upstream_model_id IN (
      'cohere/north-mini-code:free',
      'google/gemma-3-27b-it:free',
      'meta-llama/llama-3.3-70b-instruct:free',
      'openai/gpt-oss-20b:free'
    ))
    OR (provider_id = 'cerebras' AND upstream_model_id IN ('llama3.1-8b', 'llama-3.3-70b', 'qwen-3-32b'))
    OR (provider_id = 'mistral' AND upstream_model_id = 'open-mistral-nemo')
    OR (provider_id = 'zai' AND upstream_model_id IN ('glm-4-flash', 'glm-4.5-flash'))
  );
