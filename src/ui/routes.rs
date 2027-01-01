use crate::app::state::AppState;

pub async fn render_login(_state: &AppState) -> String {
    format!(
        r##"<!doctype html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Login // TokenScavenger</title>
<link rel="icon" type="image/png" href="/favicon.ico" />
<link rel="stylesheet" href="/ui/app.css?v={}" />
</head>
<body class="admin-shell" data-view="login">
<main class="min-h-screen w-full flex items-center justify-center p-6">
    <div class="glass-card w-full max-w-md p-8 login-panel">
        <div class="flex items-center gap-3 mb-6">
            <img src="/ui/logo.png" alt="TokenScavenger Logo" class="w-10 h-10" />
            <div>
                <h1 class="text-xl font-bold">Token<span class="text-[#D35400]">Scavenger</span></h1>
                <p class="text-xs text-slate-500">Admin login</p>
            </div>
        </div>
        <form id="login-form" class="space-y-4">
            <label class="block">
                <span class="text-xs font-bold text-slate-500 uppercase">Master API Key</span>
                <input id="api-key" type="password" autocomplete="current-password" class="mt-2 w-full" autofocus required>
            </label>
            <button class="btn w-full" type="submit">Unlock Admin UI</button>
            <p id="login-error" class="hidden text-sm text-red-400"></p>
        </form>
    </div>
</main>
<script>
document.getElementById('login-form').addEventListener('submit', async (event) => {{
    event.preventDefault();
    const error = document.getElementById('login-error');
    error.classList.add('hidden');
    const apiKey = document.getElementById('api-key').value;
    const response = await fetch('/admin/session', {{
        method: 'POST',
        headers: {{'Content-Type': 'application/json'}},
        body: JSON.stringify({{api_key: apiKey}})
    }});
    if (response.ok) {{
        window.location.href = '/ui';
    }} else {{
        error.innerText = 'Invalid API key';
        error.classList.remove('hidden');
    }}
}});
</script>
</body>
</html>"##,
        env!("CARGO_PKG_VERSION")
    )
}

pub fn render_shell(
    title: &str,
    active_nav: &str,
    content: &str,
    scripts: &str,
    state: &AppState,
) -> String {
    let uptime = state.start_time.elapsed().as_secs();
    let hrs = uptime / 3600;
    let mins = (uptime % 3600) / 60;
    let secs = uptime % 60;
    let uptime_str = format!("{:02}:{:02}:{:02}", hrs, mins, secs);

    let active_class =
        "sidebar-link active flex items-center gap-3 px-4 py-3 text-sm font-medium rounded-lg";
    let inactive_class = "sidebar-link flex items-center gap-3 px-4 py-3 text-sm font-medium rounded-lg text-slate-400";

    let nav_item = |id: &str, url: &str, icon: &str, label: &str| -> String {
        let class = if id == active_nav {
            active_class
        } else {
            inactive_class
        };
        format!(
            r#"<a href="{}" class="{}" {}><i aria-hidden="true" class="{} w-5"></i> {}</a>"#,
            url,
            class,
            if id == active_nav {
                "aria-current=\"page\""
            } else {
                ""
            },
            icon,
            label
        )
    };

    let nav = format!(
        r#"<nav class="flex-1 px-3">
        {}
        <div class="nav-label">Workspace</div>
        {}{}{}{}{}{}{}
        <div class="nav-label">Monitor</div>
        {}{}{}
        <div class="nav-label">Administration</div>
        {}{}
        </nav>"#,
        nav_item("dashboard", "/ui", "fas fa-th-large", "Dashboard"),
        nav_item("providers", "/ui/providers", "fas fa-server", "Providers"),
        nav_item("models", "/ui/models", "fas fa-brain", "Models"),
        nav_item("routing", "/ui/routing", "fas fa-route", "Routing"),
        nav_item(
            "extraction",
            "/ui/extraction",
            "fas fa-file-code",
            "Extraction"
        ),
        nav_item("usage", "/ui/usage", "fas fa-chart-line", "Usage"),
        nav_item("projects", "/ui/projects", "fas fa-key", "Projects"),
        nav_item("chat", "/ui/chat", "fas fa-comment-dots", "Chat Tester"),
        nav_item(
            "observability",
            "/ui/observability",
            "fas fa-wave-square",
            "Observability"
        ),
        nav_item("health", "/ui/health", "fas fa-heartbeat", "Health"),
        nav_item("logs", "/ui/logs", "fas fa-terminal", "Logs"),
        nav_item("config", "/ui/config", "fas fa-cog", "Config"),
        nav_item("audit", "/ui/audit", "fas fa-history", "Audit")
    );

    let head = format!(
        r##"<!doctype html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>{} // TokenScavenger</title>
<link rel="icon" type="image/png" href="/favicon.ico" />
<script>(function(){{try{{var t=localStorage.getItem('ts-theme');if(t==='dark'||(!t&&window.matchMedia('(prefers-color-scheme:dark)').matches))document.documentElement.dataset.theme='dark';}}catch(_){{}}}})();</script>
<link rel="stylesheet" href="/ui/app.css?v={}" />
</head>"##,
        title,
        env!("CARGO_PKG_VERSION")
    );

    format!(
        r##"{}
<body class="admin-shell" data-view="{}">
<div id="sidebar-overlay" class="sidebar-overlay" onclick="closeSidebar()" aria-hidden="true"></div>
<aside id="admin-sidebar" class="admin-sidebar w-64 border-r border-white/5 flex flex-col shrink-0 bg-[#020617]" aria-label="Admin navigation">
    <div class="p-6 flex items-center justify-between gap-3">
    <div class="flex items-center gap-3 min-w-0">
        <img src="/ui/logo.png" alt="TokenScavenger Logo" class="w-8 h-8" />
        <span class="text-lg font-bold tracking-tight truncate">Token<span class="text-[#D35400]">Scavenger</span></span>
    </div>
    <button class="sidebar-close-btn" type="button" onclick="closeSidebar()" aria-label="Close navigation">
        <span aria-hidden="true">×</span>
    </button>
    </div>
    {}
    <div class="p-4 border-t border-white/5 bg-black/20">
    <div class="flex items-center justify-between mb-2">
        <span class="text-[10px] font-bold text-slate-500 uppercase">Version</span>
        <span class="text-[10px] font-mono text-emerald-500">v{}</span>
    </div>
    <div class="flex items-center justify-between">
        <span class="text-[10px] font-bold text-slate-500 uppercase">Uptime</span>
        <span id="uptime-val" class="text-[10px] font-mono text-white">{}</span>
    </div>
    </div>
</aside>
<main class="admin-main flex-1 overflow-y-auto relative">
    <header class="mobile-topbar">
    <div class="flex items-center gap-3 min-w-0">
        <button id="sidebar-toggle" class="sidebar-toggle-btn" type="button" onclick="openSidebar()" aria-label="Open navigation" aria-controls="admin-sidebar" aria-expanded="false">
            <span aria-hidden="true">☰</span>
        </button>
        <img src="/ui/logo.png" alt="TokenScavenger Logo" class="w-7 h-7" />
        <span class="mobile-brand text-base font-bold tracking-tight truncate">Token<span class="text-[#D35400]">Scavenger</span></span>
    </div>
    <div class="mobile-title text-sm font-bold truncate">{}</div>
    </header>
    <header class="admin-page-header sticky top-0 z-10 bg-[#020617]/80 backdrop-blur-md border-b border-white/5 px-8 py-4 flex items-center justify-between">
    <div class="min-w-0">
        <button type="button" class="desktop-nav-button" aria-controls="admin-sidebar" aria-expanded="true" aria-label="Toggle sidebar" onclick="toggleDesktopNav(this)">☰</button>
        <h1 class="text-xl font-bold">{}</h1>
    </div>
    <div class="flex items-center gap-3">
        <button type="button" id="theme-toggle-btn" class="theme-toggle-btn" onclick="toggleTheme()" aria-label="Toggle light or dark theme" title="Switch light / dark theme">
            <span id="theme-toggle-icon" aria-hidden="true">&#9790;</span>
            <span id="theme-toggle-label">Dark</span>
        </button>
        <div id="update-widget" class="hidden items-center gap-2 rounded-full border px-3 py-1.5" style="border-color: rgba(211,84,0,0.25); background: rgba(211,84,0,0.10);">
        <span class="h-2 w-2 rounded-full" style="background: #D35400; box-shadow: 0 0 10px rgba(211,84,0,0.55);"></span>
        <span class="text-[10px] font-bold uppercase tracking-wider" style="color: #D35400;">Update</span>
        <span id="update-widget-version" class="font-mono text-[10px] font-bold text-orange-100/90"></span>
        <span id="update-widget-asset" class="hidden max-w-[10rem] truncate text-[10px] text-orange-100/45 xl:inline"></span>
        <button id="update-apply-btn" class="ml-1 border-l pl-2 text-[10px] font-bold uppercase tracking-wider text-orange-100/80 transition hover:text-white" style="border-color: rgba(211,84,0,0.25);">Apply</button>
        </div>
        <a href="/ui/health" class="flex items-center gap-2 px-3 py-1.5 rounded-full border border-emerald-500/20 bg-emerald-500/10" id="health-badge">
        <span class="w-2 h-2 rounded-full bg-emerald-500 animate-pulse" id="health-badge-dot"></span>
        <span class="text-[10px] font-bold text-emerald-500 uppercase tracking-wider" id="health-badge-text">Operational</span>
        </a>
    </div>
    </header>
    <div class="workspace p-8 space-y-6">
    {}
    </div>
</main>
<div id="global-modal" aria-hidden="true" class="fixed inset-0 z-50 flex items-center justify-center bg-black/80 backdrop-blur-sm hidden opacity-0 transition-opacity duration-300">
    <div class="glass-card max-w-md w-full p-6 transform scale-95 transition-transform duration-300" id="global-modal-content" role="dialog" aria-modal="true" aria-labelledby="global-modal-title">
        <h2 id="global-modal-title" class="text-lg font-bold mb-2">Notification</h2>
        <div id="global-modal-message" class="text-sm text-slate-300 mb-6"></div>
        <div class="flex justify-end gap-3" id="global-modal-actions">
            <button class="btn" style="background:#334155;" onclick="hideModal()">Close</button>
        </div>
    </div>
</div>
<script>
function htmlText(value) {{
    const text = document.createElement('span');
    text.textContent = value;
    return text.innerHTML.replaceAll('"','&quot;').replaceAll("'",'&#39;');
}}
function encodedArgument(value) {{
    return encodeURIComponent(value).replaceAll("'",'%27');
}}
let modalTimer;
function showModal(title, message, isError) {{
    clearTimeout(modalTimer);
    const titleEl = document.getElementById('global-modal-title');
    const msgEl = document.getElementById('global-modal-message');
    const actionsEl = document.getElementById('global-modal-actions');
    const contentEl = document.getElementById('global-modal-content');
    
    titleEl.innerText = title;
    titleEl.className = `text-lg font-bold mb-2 ${{isError ? 'text-red-400' : 'text-emerald-400'}}`;
    msgEl.innerText = (typeof message === 'object') ? JSON.stringify(message, null, 2) : message;
    contentEl.classList.remove('project-key-modal-content');
    
    if (typeof message === 'object') {{ 
        msgEl.classList.add('font-mono', 'whitespace-pre-wrap', 'text-[10px]'); 
    }} else {{
        msgEl.classList.remove('font-mono', 'whitespace-pre-wrap', 'text-[10px]');
    }}

    actionsEl.innerHTML = `<button class="btn" style="background:#334155;" onclick="hideModal()">Close</button>`;

    const modal = document.getElementById('global-modal');
    modal.setAttribute('aria-hidden', 'false');
    modal.classList.remove('hidden');
    void modal.offsetWidth;
    modal.classList.remove('opacity-0');
    document.getElementById('global-modal-content').classList.remove('scale-95');
}}
function showConfirm(title, message, onConfirm) {{
    showModal(title, message, false);
    const actionsEl = document.getElementById('global-modal-actions');
    actionsEl.innerHTML = `
        <button class="btn" style="background:#334155;" onclick="hideModal()">Cancel</button>
        <button class="btn btn-primary" id="modal-confirm-btn">Confirm</button>
    `;
    document.getElementById('modal-confirm-btn').onclick = () => {{
        onConfirm();
        hideModal();
    }};
}}
function hideModal() {{
    const modal = document.getElementById('global-modal');
    modal.classList.add('opacity-0');
    document.getElementById('global-modal-content').classList.add('scale-95');
    modalTimer=setTimeout(() => {{ modal.classList.add('hidden'); modal.setAttribute('aria-hidden', 'true'); }}, 200);
}}
try {{
    if (localStorage.getItem('compact-nav') === 'true') {{
        document.body.classList.add('nav-collapsed');
        document.querySelector('.desktop-nav-button').setAttribute('aria-expanded','false');
    }}
}} catch {{}}
function toggleDesktopNav(button) {{
    const collapsed = document.body.classList.toggle('nav-collapsed');
    button.setAttribute('aria-expanded',String(!collapsed));
    try {{ localStorage.setItem('compact-nav',String(collapsed)); }} catch {{}}
}}
function setSidebarOpen(isOpen) {{
    const sidebar = document.getElementById('admin-sidebar');
    const overlay = document.getElementById('sidebar-overlay');
    const toggle = document.getElementById('sidebar-toggle');
    if (!sidebar || !overlay) return;
    const wasOpen = sidebar.classList.contains('open');
    sidebar.classList.toggle('open', isOpen);
    document.querySelector('.admin-main').inert = isOpen;
    if (isOpen) sidebar.querySelector('.sidebar-close-btn').focus();
    else if (wasOpen) toggle?.focus();
    overlay.classList.toggle('open', isOpen);
    document.body.classList.toggle('sidebar-open', isOpen);
    if (toggle) toggle.setAttribute('aria-expanded', String(isOpen));
}}
function syncThemeButton() {{
    const isDark = document.documentElement.dataset.theme === 'dark';
    const icon = document.getElementById('theme-toggle-icon');
    const label = document.getElementById('theme-toggle-label');
    if (icon) icon.innerHTML = isDark ? '&#9728;' : '&#9790;';
    if (label) label.textContent = isDark ? 'Light' : 'Dark';
}}
function toggleTheme() {{
    const next = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
    if (next === 'dark') document.documentElement.dataset.theme = 'dark';
    else delete document.documentElement.dataset.theme;
    try {{ localStorage.setItem('ts-theme', next); }} catch (_) {{}}
    syncThemeButton();
}}
syncThemeButton();
function openSidebar() {{ setSidebarOpen(true); }}
function closeSidebar() {{ setSidebarOpen(false); }}
document.addEventListener('keydown', (event) => {{
    if (event.key === 'Escape') closeSidebar();
}});
document.querySelectorAll('#admin-sidebar a').forEach((link) => {{
    link.addEventListener('click', () => {{
        if (window.matchMedia('(max-width: 900px)').matches) closeSidebar();
    }});
}});
window.matchMedia('(min-width: 901px)').addEventListener('change', (event) => {{
    if (event.matches) closeSidebar();
}});
let startTime = Date.now() - {};
setInterval(() => {{
    const diff = Math.floor((Date.now() - startTime) / 1000);
    const hrs = String(Math.floor(diff / 3600)).padStart(2, "0");
    const mins = String(Math.floor((diff % 3600) / 60)).padStart(2, "0");
    const secs = String(diff % 60).padStart(2, "0");
    document.getElementById("uptime-val").innerText = `${{hrs}}:${{mins}}:${{secs}}`;
}}, 1000);

const healthStates = {};
let worstState = "Healthy";
for (const [pid, h] of Object.entries(healthStates)) {{
    if (h.state === "Unhealthy") worstState = "Unhealthy";
    else if (h.state === "Degraded" && worstState !== "Unhealthy") worstState = "Degraded";
}}
const bText = document.getElementById('health-badge-text');
const bDot = document.getElementById('health-badge-dot');
const bCont = document.getElementById('health-badge');
if (!Object.keys(healthStates).length) {{
    bText.innerText = 'Awaiting health data';
    bText.className = 'text-xs text-slate-500';
    bDot.className = 'hidden';
    bCont.className = 'text-xs';
}} else if (worstState === "Healthy") {{
    bText.innerText = "Operational"; bText.className = "text-[10px] font-bold text-emerald-500 uppercase tracking-wider";
    bDot.className = "w-2 h-2 rounded-full bg-emerald-500 animate-pulse";
    bCont.className = "flex items-center gap-2 px-3 py-1.5 rounded-full bg-emerald-500/10 border border-emerald-500/20";
}} else if (worstState === "Degraded") {{
    bText.innerText = "Degraded"; bText.className = "text-[10px] font-bold text-yellow-500 uppercase tracking-wider";
    bDot.className = "w-2 h-2 rounded-full bg-yellow-500 animate-pulse";
    bCont.className = "flex items-center gap-2 px-3 py-1.5 rounded-full bg-yellow-500/10 border border-yellow-500/20";
}} else {{
    bText.innerText = "Unhealthy"; bText.className = "text-[10px] font-bold text-red-500 uppercase tracking-wider";
    bDot.className = "w-2 h-2 rounded-full bg-red-500 animate-pulse";
    bCont.className = "flex items-center gap-2 px-3 py-1.5 rounded-full bg-red-500/10 border border-red-500/20";
}}

async function checkForUpdate() {{
    try {{
        const response = await fetch('/admin/update/check');
        if (!response.ok) return;
        const update = await response.json();
        if (!update.enabled || !update.update_available) return;
        const widget = document.getElementById('update-widget');
        const version = document.getElementById('update-widget-version');
        const asset = document.getElementById('update-widget-asset');
        const button = document.getElementById('update-apply-btn');
        if (!widget || !version || !asset || !button) return;
        version.innerText = `v${{update.latest_version}}`;
        asset.innerText = update.asset_name || 'current platform';
        widget.title = `TokenScavenger v${{update.latest_version}} is available for ${{update.asset_name || 'this platform'}}.`;
        button.onclick = () => showConfirm('Apply update?', 'TokenScavenger will install the verified release asset, restart with the same arguments, and reload the admin UI.', async () => {{
            const apply = await fetch('/admin/update/apply', {{ method: 'POST' }});
            const body = await apply.json().catch(() => ({{}}));
            if (!apply.ok) {{
                showModal('Update failed', body, true);
                return;
            }}
            showModal('Restart scheduled', 'The new version is being installed. This page will reload shortly.', false);
            setTimeout(() => window.location.reload(), 5000);
        }});
        widget.classList.remove('hidden');
        widget.classList.add('flex');
    }} catch (_) {{
        // Update checks are best-effort and should never disturb the admin UI.
    }}
}}
checkForUpdate();
// Label each mobile value from its column header, including dynamically paged rows.
function labelRows(root) {{
    for(const row of root.querySelectorAll('tbody tr')) {{
        const headers=row.closest('table').tHead?.rows[0]?.cells;
        if(!headers) continue;
        for(const cell of row.cells) {{
            if(cell.colSpan===1) cell.dataset.column=headers[cell.cellIndex]?.textContent.trim()||'';
        }}
    }}
}}
const workspace=document.querySelector('.workspace');
labelRows(workspace);
new MutationObserver(changes=>{{
    const tables = new Set();
    for(const change of changes) {{
        if(change.target.matches('tbody,table')) tables.add(change.target.closest('table'));
    }}
    for(const table of tables) if(table) labelRows(table);
}}).observe(workspace,{{childList:true,subtree:true}});
</script>
{}
</body>
</html>"##,
        head,
        active_nav,
        nav,
        env!("CARGO_PKG_VERSION"),
        uptime_str,
        title,
        title,
        content,
        uptime * 1000,
        {
            let health_map: std::collections::HashMap<_, _> = state
                .health_states
                .iter()
                .map(|e| {
                    (
                        e.key().clone(),
                        serde_json::json!({ "state": format!("{:?}", e.value().state) }),
                    )
                })
                .collect();
            serde_json::to_string(&health_map)
                .unwrap_or("{}".into())
                .replace('<', r"\u003c")
        },
        scripts
    )
}

/// Format a number with commas
fn format_number(num: i64) -> String {
    let mut s = num.to_string();
    let mut result = String::new();
    while s.len() > 3 {
        let len = s.len();
        result = format!(",{}", &s[len - 3..]) + &result;
        s = s[..len - 3].to_string();
    }
    s + &result
}

/// Format a number as currency (USD)
fn format_currency(amount: f64) -> String {
    if amount == 0.0 {
        "$0.00".to_string()
    } else if amount < 0.01 {
        format!("${:.4}", amount)
    } else {
        format!("${:.2}", amount)
    }
}

/// Render the dashboard view.
pub async fn render_dashboard(state: &AppState) -> String {
    let config = state.config();

    // Initial data for SSR (fetched concurrently)
    let (usage, metrics, hourly_traffic, provider_dist, provider_latencies_rows) = tokio::join!(
        crate::usage::aggregation::get_usage_series(state, "24h"),
        crate::usage::aggregation::get_period_summary(state, "24h"),
        crate::usage::aggregation::get_hourly_traffic(state, "24h"),
        crate::usage::aggregation::get_provider_distribution(state, "24h"),
        sqlx::query_as::<_, (String, i64)>(
            "SELECT selected_provider_id, CAST(AVG(latency_ms) AS INTEGER) FROM request_log WHERE status = 'success' AND selected_provider_id IS NOT NULL AND latency_ms IS NOT NULL GROUP BY selected_provider_id"
        )
        .fetch_all(&state.db),
    );

    let mut estimated_cost = 0.0_f64;
    let mut total_tokens = 0_i64;
    let mut initial_confidences = std::collections::BTreeSet::new();
    if let Some(series) = usage.get("series").and_then(|v| v.as_array()) {
        for entry in series {
            estimated_cost += entry
                .get("estimated_cost_usd")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            total_tokens += entry
                .get("input_tokens")
                .and_then(|v| v.as_i64())
                .unwrap_or(0)
                + entry
                    .get("output_tokens")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
            if let Some(conf) = entry.get("cost_confidence").and_then(|v| v.as_str()) {
                for part in conf.split(',').filter(|s| !s.is_empty()) {
                    initial_confidences.insert(part.to_string());
                }
            }
        }
    }

    let request_count = metrics
        .get("request_count")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let avg_latency = metrics
        .get("avg_latency")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);

    let provider_latencies: std::collections::HashMap<String, i64> = provider_latencies_rows
        .unwrap_or_default()
        .into_iter()
        .collect();

    // Order enabled providers by configured priority order first, then any remaining enabled providers.
    let mut ordered_providers: Vec<&crate::config::schema::ProviderConfig> = Vec::new();
    for id in &config.routing.provider_order {
        if let Some(p) = config.providers.iter().find(|p| p.enabled && &p.id == id) {
            ordered_providers.push(p);
        }
    }
    for p in &config.providers {
        if p.enabled && !ordered_providers.iter().any(|existing| existing.id == p.id) {
            ordered_providers.push(p);
        }
    }

    let max_provider_latency = ordered_providers
        .iter()
        .filter_map(|p| provider_latencies.get(&p.id).copied())
        .max()
        .unwrap_or(1)
        .max(1);

    let mut provider_rows = String::new();
    for (idx, p) in ordered_providers.iter().enumerate() {
        let health = state.health_states.get(&p.id);
        let status = health
            .as_ref()
            .map(|h| format!("{:?}", h.value().state))
            .unwrap_or("Unknown".into());
        let status_html = match status.as_str() {
            "Healthy" => r#"<span class="dash-status-tag ok">Optimal</span>"#,
            "Degraded" => r#"<span class="dash-status-tag warn">Degraded</span>"#,
            "Unhealthy" => r#"<span class="dash-status-tag err">Unhealthy</span>"#,
            _ => r#"<span class="dash-status-tag idle">Standby</span>"#,
        };
        let tier_badge = if p.free_only {
            r#"<span class="dash-tier-pill">free</span>"#
        } else {
            r#"<span class="dash-tier-pill paid">paid</span>"#
        };
        let lat_opt = provider_latencies.get(&p.id).copied();
        let lat_text = lat_opt
            .map(|l| format!("{}ms", l))
            .unwrap_or("--".to_string());
        let lat_pct = lat_opt
            .map(|l| ((l * 100) / max_provider_latency).clamp(6, 100))
            .unwrap_or(0);
        let fill_class = if p.free_only {
            "dash-lat-fill"
        } else {
            "dash-lat-fill paid"
        };
        provider_rows.push_str(&format!(
            r#"<tr><td class="px-5 py-3 font-bold"><span class="dash-provider-cell"><span class="dash-chain-rank">{}</span><span class="font-mono">{}</span>{}</span></td><td class="px-5 py-3">{}</td><td class="px-5 py-3 font-mono"><div class="dash-lat-cell"><div class="dash-lat-track"><div class="{}" style="width:{}%"></div></div><span>{}</span></div></td></tr>"#,
            idx + 1,
            escape_html(&p.id),
            tier_badge,
            status_html,
            fill_class,
            lat_pct,
            lat_text
        ));
    }

    let provider_tiers_json = serde_json::to_string(
        &config
            .providers
            .iter()
            .map(|p| (p.id.as_str(), p.free_only))
            .collect::<std::collections::HashMap<_, _>>(),
    )
    .unwrap_or_else(|_| "{}".into())
    .replace('<', r"\u003c");

    let active_provider_count = config.providers.iter().filter(|p| p.enabled).count();
    let routing_mode_label = match (
        config.routing.free_first,
        config.routing.allow_paid_fallback,
    ) {
        (true, true) => "Free-first · Paid fallback enabled",
        (true, false) => "Free-only routing",
        (false, true) => "Balanced · Paid routing enabled",
        (false, false) => "Free-only routing",
    };

    let content = format!(
        r##"
        <a class="attention" id="attention" hidden></a>
        <div class="dash-topbar">
            <div class="dash-topbar-meta">
                <span class="dash-status-pill">
                    <span class="dash-status-dot"></span>
                    <span><strong id="stat-providers">{}</strong> providers active</span>
                </span>
                <span class="text-xs text-slate-500">{}</span>
            </div>
            <div class="period-selector" id="main-period-selector">
                <button type="button" class="period-btn active" onclick="changePeriod('24h')">24H</button>
                <button type="button" class="period-btn" onclick="changePeriod('7d')">7D</button>
                <button type="button" class="period-btn" onclick="changePeriod('30d')">30D</button>
                <button type="button" class="period-btn" onclick="changePeriod('1y')">1Y</button>
            </div>
        </div>

        <div class="dash-hero-grid">
          <div class="glass-card dash-hero-card">
            <div class="dash-hero-copy">
              <div class="text-xs font-bold text-slate-500 uppercase tracking-wider">Scavenging Ratio</div>
              <div class="flex items-baseline gap-2">
                <span id="stat-free-pct" class="text-3xl font-bold">100%</span>
                <span class="text-xs font-semibold text-emerald-500">free tier</span>
              </div>
              <div id="stat-free-sub" class="text-xs text-slate-500">0 free · 0 paid tokens</div>
            </div>
            <div class="dash-ring-wrap">
              <svg viewBox="0 0 80 80" class="dash-ring-svg" aria-hidden="true">
                <circle cx="40" cy="40" r="32" fill="none" stroke="var(--line)" stroke-width="7" />
                <circle id="hero-ring" cx="40" cy="40" r="32" fill="none" stroke="var(--chart-free)" stroke-width="7" stroke-linecap="round" stroke-dasharray="201.06" stroke-dashoffset="0" />
              </svg>
              <div class="dash-ring-label" id="hero-ring-label">100%</div>
            </div>
          </div>

          <div class="dash-kpi-grid">
            <div class="glass-card dash-kpi-card">
              <div class="dash-kpi-head"><span class="text-xs font-bold text-slate-500">Total Requests</span></div>
              <div id="stat-requests" class="text-3xl font-bold">{}</div>
              <svg id="spark-requests" viewBox="0 0 120 26" class="dash-spark-svg" aria-hidden="true"></svg>
            </div>
            <div class="glass-card dash-kpi-card">
              <div class="dash-kpi-head"><span class="text-xs font-bold text-slate-500">Total Tokens</span></div>
              <div id="stat-tokens" class="text-3xl font-bold">{}</div>
              <svg id="spark-tokens" viewBox="0 0 120 26" class="dash-spark-svg" aria-hidden="true"></svg>
            </div>
            <div class="glass-card dash-kpi-card">
              <div class="dash-kpi-head"><span class="text-xs font-bold text-slate-500">Avg Latency</span></div>
              <div class="text-3xl font-bold"><span id="stat-latency">{}</span><span class="text-sm font-normal text-slate-500 ml-1">ms</span></div>
              <svg id="spark-latency" viewBox="0 0 120 26" class="dash-spark-svg" aria-hidden="true"></svg>
            </div>
            <div class="glass-card dash-kpi-card">
              <div class="dash-kpi-head"><span class="text-xs font-bold text-slate-500">Estimated Spend</span></div>
              <div class="text-3xl font-bold"><span id="stat-spend">{}</span></div>
              <div class="dash-spend-meta" id="stat-spend-confidence-wrapper">
                  <button type="button" class="dash-info-btn" id="pricing-info-icon" onclick="togglePricingInfo(event)" aria-label="Pricing source details" aria-expanded="false" aria-controls="pricing-info-tooltip" title="Pricing source details">&#9432;</button>
                  <span id="pricing-confidence-inline" class="truncate text-xs text-slate-500"></span>
                  <div id="pricing-info-tooltip" role="region" aria-label="Pricing sources" class="hidden fixed z-50 text-xs"></div>
              </div>
            </div>
          </div>
        </div>

        <div class="dash-charts-grid">
          <div class="glass-card p-6">
            <div class="dash-card-head">
                <div>
                  <h2 class="font-bold">Token Usage Over Time</h2>
                  <div class="text-xs text-slate-500 font-mono" id="traffic-period-label">PAST 24 HOURS</div>
                </div>
                <div class="chart-key" id="trafficChartLegend">
                  <label class="dash-series-toggle" for="toggle-series-free">
                    <input type="checkbox" id="toggle-series-free" aria-label="Show scavenged free tokens" checked onchange="redrawAreaFromCache()" style="accent-color:var(--chart-free)" />
                    <span class="dash-series-swatch" style="background:var(--chart-free)"></span>
                    <span id="legend-free-val">0 free</span>
                  </label>
                  <label class="dash-series-toggle" for="toggle-series-paid">
                    <input type="checkbox" id="toggle-series-paid" aria-label="Show paid overflow tokens" checked onchange="redrawAreaFromCache()" style="accent-color:var(--chart-paid)" />
                    <span class="dash-series-swatch" style="background:var(--chart-paid)"></span>
                    <span id="legend-paid-val">0 paid</span>
                  </label>
                </div>
            </div>
            <div id="trafficChart"></div>
          </div>
          <div class="glass-card p-6 flex flex-col">
            <div class="dash-card-head">
              <h2 class="font-bold">Provider Share</h2>
              <span class="text-xs text-slate-500">Hover to inspect</span>
            </div>
            <div id="providerChart" class="flex-1 flex flex-col justify-center"></div>
          </div>
        </div>

        <div class="dash-bottom-grid">
          <div class="glass-card overflow-hidden">
            <div class="px-5 py-4 border-b border-white/5 flex items-center justify-between">
              <h2 class="font-bold text-sm">Priority Routing Chain</h2>
              <span class="text-xs text-slate-500 font-mono">Avg latency</span>
            </div>
            <div class="p-0 overflow-x-auto">
              <table class="w-full text-left text-xs"><thead><tr><th class="px-5 py-3">Provider</th><th class="px-5 py-3">Status</th><th class="px-5 py-3 text-right">Latency</th></tr></thead><tbody>{}</tbody></table>
            </div>
          </div>
          <div class="glass-card overflow-hidden flex flex-col h-full">
            <div class="px-5 py-4 border-b border-white/5 flex flex-wrap items-center justify-between gap-2">
              <div class="flex items-center gap-2"><span class="dash-status-dot"></span><h2 class="font-bold text-sm">Live Routing Stream</h2></div>
              <div class="dash-stream-filters">
                <button type="button" class="dash-filter-btn active" onclick="setStreamFilter('all', this)">All</button>
                <button type="button" class="dash-filter-btn" onclick="setStreamFilter('routing', this)">Routing</button>
                <button type="button" class="dash-filter-btn" onclick="setStreamFilter('paid', this)">Paid</button>
                <button type="button" class="dash-filter-btn" onclick="setStreamFilter('errors', this)">Errors</button>
                <button type="button" class="dash-filter-btn" id="dash-stream-pause" onclick="toggleStreamPause()">Pause</button>
              </div>
            </div>
            <div id="logs" class="dash-stream-body" aria-live="polite"></div>
          </div>
        </div>
    "##,
        active_provider_count,
        routing_mode_label,
        format_number(request_count),
        format_number(total_tokens),
        avg_latency,
        format_currency(estimated_cost),
        provider_rows
    );

    let provider_latency_list_json = serde_json::to_string(
        &ordered_providers
            .iter()
            .filter_map(|p| provider_latencies.get(&p.id).copied())
            .collect::<Vec<_>>(),
    )
    .unwrap_or_else(|_| "[]".into());

    #[derive(sqlx::FromRow)]
    struct RecentStreamRow {
        received_at: String,
        provider: String,
        model: String,
        status: String,
        latency_ms: i64,
        fallback_count: i64,
        tokens: i64,
        free_tier: bool,
        error_code: String,
    }

    let recent_stream_rows: Vec<RecentStreamRow> = sqlx::query_as(
        "SELECT r.received_at, \
                COALESCE(r.selected_provider_id, 'router') AS provider, \
                COALESCE(r.selected_model_id, r.requested_model, '') AS model, \
                r.status, \
                COALESCE(r.latency_ms, 0) AS latency_ms, \
                COALESCE(r.fallback_count, 0) AS fallback_count, \
                COALESCE(u.input_tokens + u.output_tokens, 0) AS tokens, \
                COALESCE(u.free_tier, 1) AS free_tier, \
                COALESCE(r.error_code, '') AS error_code \
         FROM request_log r \
         LEFT JOIN usage_events u ON u.request_id = r.request_id \
         ORDER BY r.received_at DESC \
         LIMIT 12",
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let initial_stream_events_json = serde_json::to_string(
        &recent_stream_rows
            .into_iter()
            .map(|row| {
                let short_ts = row
                    .received_at
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or(&row.received_at)
                    .to_string();
                let is_err = row.status != "success";
                let kind = if is_err {
                    "error"
                } else if !row.free_tier {
                    "paid"
                } else if row.fallback_count > 0 {
                    "fallback"
                } else {
                    "free"
                };
                let note = if is_err {
                    if row.error_code.is_empty() {
                        row.status.clone()
                    } else {
                        row.error_code
                    }
                } else if row.fallback_count > 0 {
                    format!("fallback ({})", row.fallback_count)
                } else if !row.free_tier {
                    "paid route".to_string()
                } else {
                    "free-first".to_string()
                };
                serde_json::json!({
                    "ts": short_ts,
                    "kind": kind,
                    "provider": row.provider,
                    "model": row.model,
                    "tokens": row.tokens,
                    "latency_ms": row.latency_ms,
                    "note": note,
                    "is_routing": true,
                    "is_error": is_err,
                })
            })
            .collect::<Vec<_>>(),
    )
    .unwrap_or_else(|_| "[]".into())
    .replace('<', r"\u003c");

    let scripts = format!(
        r##"<script>
      const providerTiers = {provider_tiers};
      const providerLatencySeries = {provider_latency_series};
      const initialStreamEvents = {initial_stream_events};
      const DONUT_COLORS = ['var(--chart-free)','var(--chart-3)','var(--chart-4)','var(--chart-5)','var(--chart-paid)','var(--chart-6)'];
      let lastTrafficData = null;

      const attention=document.getElementById('attention');
      const issues=Array.from(document.querySelectorAll('tbody tr')).filter(row=>/Unhealthy|Degraded/.test(row.textContent));
      if(issues.length) {{
          attention.textContent=issues.length+' provider health issues · Check health →';
          attention.href='/ui/health';
          attention.hidden=false;
      }}

      function fmtCompact(n) {{
          if (n >= 1000000) return (n/1000000).toFixed(1).replace(/\.0$/,'') + 'M';
          if (n >= 1000) return (n/1000).toFixed(1).replace(/\.0$/,'') + 'k';
          return String(Math.round(n));
      }}

      function formatSpendSmart(usd) {{
          const val = Number(usd) || 0;
          if (val === 0) return '$0.00';
          if (val > 0 && val < 0.0001) return '<$0.0001';
          if (val < 0.01) return '$' + val.toFixed(4);
          return new Intl.NumberFormat('en-US', {{ style: 'currency', currency: 'USD', minimumFractionDigits: 2, maximumFractionDigits: 4 }}).format(val);
      }}

      // Expand sparse backend buckets into a continuous time series so the area chart
      // and KPI sparklines always render full curves rather than a single narrow bar.
      function expandTrafficSeries(traffic, period) {{
          const rawLabels = traffic.labels || [];
          const rawFree = (traffic.free_tokens || []).map(v => Number(v) || 0);
          const rawPaid = (traffic.paid_tokens || []).map(v => Number(v) || 0);
          if (!rawLabels.length) return {{ labels: [], free: [], paid: [] }};

          const byLabel = new Map();
          rawLabels.forEach((lbl, i) => {{
              const prev = byLabel.get(lbl) || {{ f: 0, p: 0 }};
              byLabel.set(lbl, {{ f: prev.f + rawFree[i], p: prev.p + rawPaid[i] }});
          }});

          if (period === '24h' && rawLabels.length < 12) {{
              const hourMatch = /^(\d{{1,2}}):00$/.exec(rawLabels[rawLabels.length - 1]);
              const endHour = hourMatch ? Number(hourMatch[1]) : new Date().getUTCHours();
              const labels = [], free = [], paid = [];
              for (let offset = 11; offset >= 0; offset--) {{
                  const h = (endHour - offset + 24) % 24;
                  const lbl = String(h).padStart(2, '0') + ':00';
                  const entry = byLabel.get(lbl) || {{ f: 0, p: 0 }};
                  labels.push(lbl);
                  free.push(entry.f);
                  paid.push(entry.p);
              }}
              return {{ labels, free, paid }};
          }}

          if (rawLabels.length === 1) {{
              return {{
                  labels: ['Earlier', rawLabels[0], 'Now'],
                  free: [0, rawFree[0], 0],
                  paid: [0, rawPaid[0], 0],
              }};
          }}

          return {{ labels: rawLabels, free: rawFree, paid: rawPaid }};
      }}

      function renderSparkline(svgId, values, color) {{
          const svg = document.getElementById(svgId);
          if (!svg) return;
          let clean = (values || []).map(v => Number(v) || 0);
          if (clean.length === 0) clean = [0, 0, 0, 0];
          else if (clean.length === 1) clean = [0, clean[0], clean[0]];
          const min = Math.min(...clean), max = Math.max(...clean);
          const span = Math.max(1, max - min);
          const pts = clean.map((v, i) => [
              (i / (clean.length - 1)) * 120,
              max === min ? 18 : 23 - ((v - min) / span) * 19
          ]);
          const line = pts.map((p, i) => `${{i === 0 ? 'M' : 'L'}} ${{p[0].toFixed(1)}} ${{p[1].toFixed(1)}}`).join(' ');
          const area = `${{line}} L 120 26 L 0 26 Z`;
          const gid = svgId + '-grad';
          svg.innerHTML = `<defs><linearGradient id="${{gid}}" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="${{color}}" stop-opacity="0.3"/><stop offset="100%" stop-color="${{color}}" stop-opacity="0"/></linearGradient></defs><path d="${{area}}" fill="url(#${{gid}})"/><path d="${{line}}" fill="none" stroke="${{color}}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`;
      }}

      function updateHeroRatio(free, paid) {{
          const freeSum = free.reduce((s, n) => s + n, 0);
          const paidSum = paid.reduce((s, n) => s + n, 0);
          const total = freeSum + paidSum;
          const pct = total > 0 ? (freeSum / total) * 100 : 100;
          const pctEl = document.getElementById('stat-free-pct');
          const subEl = document.getElementById('stat-free-sub');
          const ringEl = document.getElementById('hero-ring');
          const ringLbl = document.getElementById('hero-ring-label');
          if (pctEl) pctEl.textContent = (total > 0 ? pct.toFixed(1).replace(/\.0$/, '') : '100') + '%';
          if (ringLbl) ringLbl.textContent = Math.round(pct) + '%';
          if (subEl) subEl.textContent = `${{fmtCompact(freeSum)}} free · ${{fmtCompact(paidSum)}} paid tokens`;
          if (ringEl) {{
              const circ = 2 * Math.PI * 32;
              ringEl.setAttribute('stroke-dashoffset', (circ * (1 - pct / 100)).toFixed(1));
          }}
          const lf = document.getElementById('legend-free-val');
          const lp = document.getElementById('legend-paid-val');
          if (lf) lf.textContent = freeSum.toLocaleString() + ' free';
          if (lp) lp.textContent = paidSum.toLocaleString() + ' paid';
      }}

      function renderAreaChart(traffic) {{
          lastTrafficData = traffic;
          const plot = document.getElementById('trafficChart');
          const expanded = expandTrafficSeries(traffic, currentAnalyticsPeriod);
          const labels = expanded.labels;
          const free = expanded.free;
          const paid = expanded.paid;
          const showFree = document.getElementById('toggle-series-free')?.checked !== false;
          const showPaid = document.getElementById('toggle-series-paid')?.checked !== false;
          const count = labels.length;

          updateHeroRatio(free, paid);
          const combined = labels.map((_, i) => free[i] + paid[i]);
          renderSparkline('spark-tokens', combined, 'var(--chart-free)');
          renderSparkline('spark-requests', combined.map(v => v > 0 ? Math.max(1, Math.round(Math.sqrt(v))) : 0), 'var(--chart-3)');
          renderSparkline('spark-latency', providerLatencySeries.length >= 2 ? providerLatencySeries : [0, Number(document.getElementById('stat-latency')?.innerText) || 0], 'var(--chart-4)');

          const wrap = document.createElement('div');
          wrap.className = 'traffic-area-wrap';

          if (!count) {{
              const empty = document.createElement('div');
              empty.className = 'text-xs text-slate-500 py-16 text-center';
              empty.textContent = 'No token usage recorded in this period yet.';
              wrap.append(empty);
          }} else {{
              const W = 680, H = 208;
              const padL = 44, padR = 14, padT = 14, padB = 26;
              const plotW = W - padL - padR;
              const plotH = H - padT - padB;
              const activeVals = [...(showFree ? free : []), ...(showPaid ? paid : [])];
              const peak = Math.max(1, ...activeVals);
              const nicePeak = (() => {{
                  const mag = Math.pow(10, Math.floor(Math.log10(peak)));
                  const norm = peak / mag;
                  const step = norm <= 1 ? 1 : norm <= 2 ? 2 : norm <= 5 ? 5 : 10;
                  return step * mag;
              }})();
              const xAt = i => count === 1 ? padL + plotW / 2 : padL + (i / (count - 1)) * plotW;
              const yAt = v => padT + plotH - (v / nicePeak) * plotH;

              const smoothLine = vals => {{
                  const pts = vals.map((v, i) => [xAt(i), yAt(v)]);
                  if (pts.length === 1) return `M ${{pts[0][0]}} ${{pts[0][1]}}`;
                  let d = `M ${{pts[0][0].toFixed(1)}} ${{pts[0][1].toFixed(1)}}`;
                  for (let i = 0; i < pts.length - 1; i++) {{
                      const p0 = pts[Math.max(0, i - 1)];
                      const p1 = pts[i];
                      const p2 = pts[i + 1];
                      const p3 = pts[Math.min(pts.length - 1, i + 2)];
                      const cp1x = p1[0] + (p2[0] - p0[0]) / 6;
                      const cp1y = Math.max(padT, Math.min(padT + plotH, p1[1] + (p2[1] - p0[1]) / 6));
                      const cp2x = p2[0] - (p3[0] - p1[0]) / 6;
                      const cp2y = Math.max(padT, Math.min(padT + plotH, p2[1] - (p3[1] - p1[1]) / 6));
                      d += ` C ${{cp1x.toFixed(1)}} ${{cp1y.toFixed(1)}}, ${{cp2x.toFixed(1)}} ${{cp2y.toFixed(1)}}, ${{p2[0].toFixed(1)}} ${{p2[1].toFixed(1)}}`;
                  }}
                  return d;
              }};

              const areaPath = vals => {{
                  const line = smoothLine(vals);
                  const base = (padT + plotH).toFixed(1);
                  return `${{line}} L ${{xAt(vals.length - 1).toFixed(1)}} ${{base}} L ${{xAt(0).toFixed(1)}} ${{base}} Z`;
              }};

              const gridLines = [0, 0.25, 0.5, 0.75, 1].map(frac => {{
                  const y = (padT + plotH * (1 - frac)).toFixed(1);
                  return `<line x1="${{padL}}" y1="${{y}}" x2="${{W - padR}}" y2="${{y}}" class="area-grid" /><text x="${{padL - 8}}" y="${{(Number(y) + 4).toFixed(1)}}" text-anchor="end" class="area-axis">${{fmtCompact(nicePeak * frac)}}</text>`;
              }}).join('');

              const xStep = Math.max(1, Math.ceil(count / 6));
              const xLabels = labels.map((lbl, i) => {{
                  if (i !== 0 && i !== count - 1 && i % xStep !== 0) return '';
                  const anchor = i === 0 ? 'start' : i === count - 1 ? 'end' : 'middle';
                  return `<text x="${{xAt(i).toFixed(1)}}" y="${{H - 6}}" text-anchor="${{anchor}}" class="area-axis">${{htmlText(lbl)}}</text>`;
              }}).join('');

              const dots = labels.map((lbl, i) => {{
                  const cx = xAt(i).toFixed(1);
                  const fy = yAt(free[i]).toFixed(1);
                  const py = yAt(paid[i]).toFixed(1);
                  const hitW = Math.max(10, plotW / count);
                  const hx = Math.max(padL, xAt(i) - hitW / 2).toFixed(1);
                  return `<g class="area-point" data-idx="${{i}}">
                    ${{showFree ? `<circle cx="${{cx}}" cy="${{fy}}" r="3" class="area-dot-free" />` : ''}}
                    ${{showPaid ? `<circle cx="${{cx}}" cy="${{py}}" r="2.8" class="area-dot-paid" />` : ''}}
                    <rect x="${{hx}}" y="${{padT}}" width="${{hitW.toFixed(1)}}" height="${{plotH}}" fill="transparent" tabindex="0" aria-label="${{htmlText(lbl)}} · ${{free[i].toLocaleString()}} free · ${{paid[i].toLocaleString()}} paid" />
                  </g>`;
              }}).join('');

              wrap.innerHTML = `<svg viewBox="0 0 ${{W}} ${{H}}" class="traffic-area-svg" role="img" aria-label="Token usage area chart">
                <defs>
                  <linearGradient id="tsFreeAreaGrad" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stop-color="var(--chart-free)" stop-opacity="0.34" />
                    <stop offset="100%" stop-color="var(--chart-free)" stop-opacity="0.02" />
                  </linearGradient>
                  <linearGradient id="tsPaidAreaGrad" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stop-color="var(--chart-paid)" stop-opacity="0.26" />
                    <stop offset="100%" stop-color="var(--chart-paid)" stop-opacity="0.01" />
                  </linearGradient>
                </defs>
                ${{gridLines}}
                ${{showFree ? `<path d="${{areaPath(free)}}" fill="url(#tsFreeAreaGrad)" /><path d="${{smoothLine(free)}}" fill="none" stroke="var(--chart-free)" stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round" />` : ''}}
                ${{showPaid ? `<path d="${{areaPath(paid)}}" fill="url(#tsPaidAreaGrad)" /><path d="${{smoothLine(paid)}}" fill="none" stroke="var(--chart-paid)" stroke-width="2" stroke-dasharray="5 4" stroke-linecap="round" stroke-linejoin="round" />` : ''}}
                <line id="tsAreaHoverLine" x1="${{padL}}" y1="${{padT}}" x2="${{padL}}" y2="${{padT + plotH}}" class="area-hover-line" hidden />
                ${{dots}}
                ${{xLabels}}
              </svg><div class="traffic-area-tooltip" id="tsAreaTooltip" hidden></div>`;

              const hoverLine = wrap.querySelector('#tsAreaHoverLine');
              const tooltip = wrap.querySelector('#tsAreaTooltip');
              const showIdx = i => {{
                  const cx = xAt(i);
                  hoverLine.setAttribute('x1', cx.toFixed(1));
                  hoverLine.setAttribute('x2', cx.toFixed(1));
                  hoverLine.hidden = false;
                  const bucketTotal = free[i] + paid[i];
                  const freePct = bucketTotal ? ((free[i] / bucketTotal) * 100).toFixed(0) : '100';
                  tooltip.innerHTML = `<div class="font-semibold">${{htmlText(labels[i])}} · ${{freePct}}% free</div><div>Free: <strong>${{free[i].toLocaleString()}}</strong></div><div>Paid: <strong>${{paid[i].toLocaleString()}}</strong></div>`;
                  tooltip.hidden = false;
                  const pct = (cx / W) * 100;
                  tooltip.style.left = Math.min(82, Math.max(12, pct)) + '%';
              }};
              const hideTip = () => {{ hoverLine.hidden = true; tooltip.hidden = true; }};
              wrap.querySelectorAll('.area-point').forEach(g => {{
                  const idx = Number(g.dataset.idx);
                  g.addEventListener('mouseenter', () => showIdx(idx));
                  g.addEventListener('focusin', () => showIdx(idx));
                  g.addEventListener('click', () => showIdx(idx));
              }});
              wrap.addEventListener('mouseleave', hideTip);
          }}

          plot.replaceChildren(wrap);
      }}

      function redrawAreaFromCache() {{
          if (lastTrafficData) renderAreaChart(lastTrafficData);
      }}

      function renderProviderDonut(providers) {{
          const host = document.getElementById('providerChart');
          const labels = providers.labels || [];
          const counts = (providers.data || []).map(v => Number(v) || 0);
          const total = counts.reduce((s, n) => s + n, 0);
          if (!labels.length || total === 0) {{
              host.innerHTML = '<div class="text-xs text-slate-500 py-14 text-center">No requests during this period.</div>';
              return;
          }}
          const items = labels.map((label, i) => ({{
              label,
              value: counts[i],
              isPaid: providerTiers[label] === false,
              color: providerTiers[label] === false ? 'var(--chart-paid)' : DONUT_COLORS[i % DONUT_COLORS.length]
          }})).sort((a, b) => b.value - a.value);

          const R = 54, C = 2 * Math.PI * R;
          let offset = 0;
          const segs = items.map((item, idx) => {{
              const frac = item.value / total;
              const len = items.length === 1 ? C : Math.max(2, frac * C - 2);
              const out = `<circle class="dash-donut-seg" data-idx="${{idx}}" cx="72" cy="72" r="${{R}}" fill="none" stroke="${{item.color}}" stroke-width="16" stroke-dasharray="${{len.toFixed(2)}} ${{(C - len).toFixed(2)}}" stroke-dashoffset="${{(-offset).toFixed(2)}}" />`;
              offset += frac * C;
              return out;
          }}).join('');

          const legendHtml = items.map((item, idx) => {{
              const pct = ((item.value / total) * 100).toFixed(1);
              const paidTag = item.isPaid ? '<span class="dash-tier-pill paid">paid</span>' : '';
              return `<div class="dash-donut-row" data-legend="${{idx}}">
                <div class="flex items-center gap-2 min-w-0">
                  <span class="dash-series-swatch" style="background:${{item.color}};border-radius:999px;flex:0 0 auto"></span>
                  <span class="font-mono truncate">${{htmlText(item.label)}}</span>
                  ${{paidTag}}
                </div>
                <span class="font-mono text-slate-500 shrink-0">${{fmtCompact(item.value)}} · ${{pct}}%</span>
              </div>`;
          }}).join('');

          host.innerHTML = `<div class="dash-donut-layout">
            <div class="dash-donut-wrap">
              <svg viewBox="0 0 144 144" class="dash-donut-svg" role="img" aria-label="Provider token distribution">${{segs}}</svg>
              <div class="dash-donut-center">
                <span class="dash-donut-val" id="donutCenterVal">${{fmtCompact(total)}}</span>
                <span class="dash-donut-lbl" id="donutCenterLbl">All tokens</span>
              </div>
            </div>
            <div class="dash-donut-legend">${{legendHtml}}</div>
          </div>`;

          const valEl = host.querySelector('#donutCenterVal');
          const lblEl = host.querySelector('#donutCenterLbl');
          const highlight = activeIdx => {{
              host.querySelectorAll('.dash-donut-seg').forEach(s => {{
                  const i = Number(s.dataset.idx);
                  s.classList.toggle('dim', activeIdx !== null && i !== activeIdx);
                  s.setAttribute('stroke-width', activeIdx === i ? '20' : '16');
              }});
              host.querySelectorAll('.dash-donut-row').forEach(r => {{
                  r.classList.toggle('active', Number(r.dataset.legend) === activeIdx);
              }});
              if (activeIdx === null) {{
                  valEl.textContent = fmtCompact(total);
                  lblEl.textContent = 'All tokens';
              }} else {{
                  valEl.textContent = fmtCompact(items[activeIdx].value);
                  lblEl.textContent = items[activeIdx].label;
              }}
          }};
          host.querySelectorAll('.dash-donut-seg').forEach(s => {{
              s.addEventListener('mouseenter', () => highlight(Number(s.dataset.idx)));
              s.addEventListener('mouseleave', () => highlight(null));
          }});
          host.querySelectorAll('.dash-donut-row').forEach(r => {{
              r.addEventListener('mouseenter', () => highlight(Number(r.dataset.legend)));
              r.addEventListener('mouseleave', () => highlight(null));
          }});
      }}

      function initCharts(traffic, providers) {{
          renderAreaChart(traffic);
          renderProviderDonut(providers);
      }}

      let currentAnalyticsPeriod = "24h";
      let analyticsRefreshInFlight = false;

      function updatePeriodControls(period) {{
          document.querySelectorAll('#main-period-selector .period-btn').forEach(btn => {{
              btn.classList.toggle('active', btn.innerText.toLowerCase() === period.toLowerCase());
          }});
          document.getElementById('traffic-period-label').innerText = 'PAST ' + (period === '24h' ? '24 HOURS' : period === '7d' ? '7 DAYS' : period === '30d' ? 'MONTH' : 'YEAR');
      }}

      async function refreshDashboardAnalytics(period = currentAnalyticsPeriod) {{
          if (analyticsRefreshInFlight || document.hidden) return;
          analyticsRefreshInFlight = true;
          try {{
              const data = await fetch(`/admin/analytics/dashboard?period=${{period}}`).then(r => r.json());
              const traffic = data.traffic || {{}};
              const dist = data.distribution || {{}};
              const summary = data.summary || {{}};
              const metrics = data.metrics || {{}};

              initCharts(traffic, dist);
              let totalTokens = 0, totalCost = 0;
              const confidences = new Set();
              (summary.series || []).forEach(s => {{
                  totalTokens += (s.input_tokens || 0) + (s.output_tokens || 0);
                  totalCost += s.estimated_cost_usd || 0;
                  String(s.cost_confidence || '').split(',').filter(Boolean).forEach(c => confidences.add(c));
              }});

              document.getElementById('stat-requests').innerText = (metrics.request_count || 0).toLocaleString();
              document.getElementById('stat-tokens').innerText = totalTokens.toLocaleString();
              document.getElementById('stat-latency').innerText = metrics.avg_latency || 0;
              document.getElementById('stat-spend').innerText = formatSpendSmart(totalCost);
              updatePricingConfidence(confidences);
          }} catch (error) {{
              console.warn("Dashboard analytics refresh failed", error);
          }} finally {{
              analyticsRefreshInFlight = false;
          }}
      }}

      const PRICING_CONFIDENCE_LABELS = {{
          'free_tier': 'Free provider \u2014 no cost',
          'provider_published': 'Official provider pricing',
          'scraped': 'Scraped from provider website',
          'builtin': 'Built-in estimate',
          'fallback_estimate': 'Estimated from public sources \u2014 may differ from actual rates',
          'operator_override': 'Operator override',
          'unknown_price': 'Unknown pricing \u2014 cost not estimated',
          'unknown': 'Unknown pricing source',
      }};

      function humanizeConfidence(raw) {{
          if (!raw) return 'Unknown';
          if (raw.startsWith('backfilled_current_rate:')) {{
              const inner = raw.slice('backfilled_current_rate:'.length);
              const label = PRICING_CONFIDENCE_LABELS[inner] || inner;
              return 'Backfilled using current rate \u2014 ' + label;
          }}
          return PRICING_CONFIDENCE_LABELS[raw] || raw;
      }}

      function updatePricingConfidence(confidences) {{
          const icon = document.getElementById('pricing-info-icon');
          const inline = document.getElementById('pricing-confidence-inline');
          const tooltip = document.getElementById('pricing-info-tooltip');
          if (!confidences.size) {{
              icon.style.display = 'none';
              if (inline) inline.textContent = '';
              return;
          }}
          icon.style.display = '';
          const parts = Array.from(confidences).filter(Boolean);
          if (inline) {{
              inline.textContent = parts.includes('unknown_price') ? 'partial · unpriced'
                  : parts.every(p => p === 'free_tier') ? 'free tier'
                  : 'estimated';
          }}
          const lines = parts.map(c => '<div>' + htmlText(humanizeConfidence(c)) + '</div>').join('');
          tooltip.innerHTML = '<div class=\'font-bold text-cyan-400 mb-1\'>Pricing Sources</div>' + lines;
      }}

      function togglePricingInfo(event) {{
          if (event) event.stopPropagation();
          const tooltip = document.getElementById('pricing-info-tooltip');
          const icon = document.getElementById('pricing-info-icon');
          const isHidden = tooltip.classList.contains('hidden');
          if (!isHidden) {{
              tooltip.classList.add('hidden');
              icon.setAttribute('aria-expanded', 'false');
              return;
          }}
          const rect = icon.getBoundingClientRect();
          const tipW = 270;
          const left = Math.max(12, Math.min(window.innerWidth - tipW - 12, rect.right - tipW));
          tooltip.style.position = 'fixed';
          tooltip.style.left = left + 'px';
          tooltip.style.top = (rect.bottom + 8) + 'px';
          tooltip.classList.remove('hidden');
          icon.setAttribute('aria-expanded', 'true');
          setTimeout(() => {{
              document.addEventListener('click', function dismiss(e) {{
                  if (!tooltip.contains(e.target) && e.target !== icon) {{
                      tooltip.classList.add('hidden');
                      icon.setAttribute('aria-expanded', 'false');
                      document.removeEventListener('click', dismiss);
                  }}
              }});
          }}, 0);
      }}

      async function changePeriod(period) {{
          currentAnalyticsPeriod = period;
          updatePeriodControls(period);
          await refreshDashboardAnalytics(period);
      }}

      const spendElInit = document.getElementById('stat-spend');
      if (spendElInit) {{
          const parsedSpend = parseFloat(spendElInit.innerText.replace(/[^0-9.\-]/g, ''));
          if (!Number.isNaN(parsedSpend)) spendElInit.innerText = formatSpendSmart(parsedSpend);
      }}

      initCharts({traffic}, {dist});
      updatePricingConfidence(new Set({initial_confidences}));
      setInterval(() => refreshDashboardAnalytics(), 30000);

      let dashStreamFilter = 'all';
      let dashStreamPaused = false;
      const dashStreamEvents = Array.isArray(initialStreamEvents) ? [...initialStreamEvents] : [];

      function parseSseLineToEvent(raw) {{
          const now = new Date();
          const ts = [now.getHours(), now.getMinutes(), now.getSeconds()].map(n => String(n).padStart(2, '0')).join(':');
          const text = String(raw || '').trim();
          const lower = text.toLowerCase();
          const isError = /error|warn|fail|status=5\d\d|status=4\d\d|route_exhausted/.test(lower);
          const providerMatch = /provider=([a-z0-9_-]+)/i.exec(text);
          const modelMatch = /model=([^\s]+)/i.exec(text);
          const latMatch = /latency_ms=(\d+)/i.exec(text);
          const statusMatch = /status=(\d+)/i.exec(text);
          const httpMatch = /^\[HTTP\]\s+(GET|POST|PUT|DELETE|PATCH)\s+([^\s]+)/i.exec(text);
          const provider = providerMatch ? providerMatch[1] : (httpMatch ? httpMatch[1] : (isError ? 'error' : 'system'));
          const isPaid = providerMatch && providerTiers[provider] === false;
          const isRouting = Boolean(providerMatch || modelMatch || /\/v1\/|route|completion|stream|usage|discovery/.test(lower));
          const kind = isError ? 'error' : isPaid ? 'paid' : providerMatch ? 'free' : 'system';
          const model = modelMatch ? modelMatch[1] : (httpMatch ? httpMatch[2] : text.replace(/^\[(INFO|WARN|ERROR|HTTP)\]\s*/i, ''));
          const note = statusMatch ? `HTTP ${{statusMatch[1]}}` : (isError ? 'error' : isPaid ? 'paid' : 'live');
          return {{
              ts,
              kind,
              provider,
              model,
              tokens: 0,
              latency_ms: latMatch ? Number(latMatch[1]) : null,
              note,
              is_routing: isRouting,
              is_error: isError,
          }};
      }}

      function matchesStreamFilter(ev) {{
          if (dashStreamFilter === 'errors') return Boolean(ev.is_error || ev.kind === 'error');
          if (dashStreamFilter === 'paid') return ev.kind === 'paid';
          if (dashStreamFilter === 'routing') return Boolean(ev.is_routing);
          return true;
      }}

      function fmtLatency(ms) {{
          if (ms === null || ms === undefined) return '';
          return ms >= 1000 ? (ms / 1000).toFixed(2) + 's' : ms + 'ms';
      }}

      function renderDashStream() {{
          const el = document.getElementById('logs');
          if (!el) return;
          const visible = dashStreamEvents.filter(matchesStreamFilter);
          if (!visible.length) {{
              el.innerHTML = `<div class="text-xs text-slate-500 py-8 text-center">${{dashStreamEvents.length ? 'No matching events for this filter.' : 'Waiting for live events…'}}</div>`;
              return;
          }}
          el.innerHTML = visible.map(ev => {{
              const badgeCls = ev.kind === 'paid' ? 'paid' : ev.kind === 'error' ? 'error' : ev.kind === 'system' ? 'system' : '';
              const tokHtml = ev.tokens > 0 ? `<span class="dash-stream-tok">${{fmtCompact(ev.tokens)}} tok</span>` : '';
              const latText = fmtLatency(ev.latency_ms);
              const latHtml = latText ? `<span>${{htmlText(latText)}}</span>` : '';
              return `<div class="dash-stream-card">
                <div class="dash-stream-left">
                  <span class="dash-stream-ts">${{htmlText(ev.ts)}}</span>
                  <span class="dash-stream-badge ${{badgeCls}}">${{htmlText(ev.provider)}}</span>
                  <span class="dash-stream-model" title="${{htmlText(ev.model)}}">${{htmlText(ev.model)}}</span>
                </div>
                <div class="dash-stream-right">
                  <span>${{htmlText(ev.note)}}</span>
                  ${{tokHtml}}
                  ${{latHtml}}
                </div>
              </div>`;
          }}).join('');
      }}

      function setStreamFilter(mode, btn) {{
          dashStreamFilter = mode;
          document.querySelectorAll('.dash-stream-filters .dash-filter-btn').forEach(b => {{
              if (b.id !== 'dash-stream-pause') b.classList.remove('active');
          }});
          if (btn) btn.classList.add('active');
          renderDashStream();
      }}
      function toggleStreamPause() {{
          dashStreamPaused = !dashStreamPaused;
          const btn = document.getElementById('dash-stream-pause');
          if (btn) {{
              btn.textContent = dashStreamPaused ? 'Resume' : 'Pause';
              btn.classList.toggle('active', dashStreamPaused);
          }}
          if (!dashStreamPaused) renderDashStream();
      }}
      renderDashStream();

      const es = new EventSource('/admin/logs/stream');
      es.onmessage = (e) => {{
          const line = String(e.data || '');
          // Skip noisy stream-self-connect echoes from cluttering routing cards.
          if (line.includes('/admin/logs/stream') || line.includes('/favicon.ico')) return;
          dashStreamEvents.unshift(parseSseLineToEvent(line));
          if (dashStreamEvents.length > 120) dashStreamEvents.pop();
          if (!dashStreamPaused) renderDashStream();
      }};
    </script>"##,
        provider_tiers = provider_tiers_json,
        provider_latency_series = provider_latency_list_json,
        initial_stream_events = initial_stream_events_json,
        traffic = serde_json::to_string(&hourly_traffic)
            .unwrap_or("{}".into())
            .replace('<', r"\u003c"),
        dist = serde_json::to_string(&provider_dist)
            .unwrap_or("{}".into())
            .replace('<', r"\u003c"),
        initial_confidences =
            serde_json::to_string(&initial_confidences.into_iter().collect::<Vec<_>>())
                .unwrap_or_else(|_| "[]".into())
                .replace('<', r"\u003c")
    );

    render_shell("Dashboard", "dashboard", &content, &scripts, state)
}

/// Render the providers view.
pub async fn render_providers(state: &AppState) -> String {
    let config = state.config();
    let mut rows = String::new();
    let provider_options = crate::providers::registry::SUPPORTED_PROVIDERS
        .iter()
        .map(|provider| {
            format!(
                r#"<option value="{id}" data-free-only="{free_only}" data-default-base-url="{base_url}">{name}</option>"#,
                id = provider.id,
                free_only = provider.free_only_default,
                base_url = provider.default_base_url,
                name = provider.display_name
            )
        })
        .collect::<Vec<_>>()
        .join("");
    let provider_defaults = serde_json::to_string(crate::providers::registry::SUPPORTED_PROVIDERS)
        .unwrap_or_else(|_| "[]".to_string());
    for p in &config.providers {
        let health = state.health_states.get(&p.id);
        let health_str = health
            .as_ref()
            .map(|h| format!("{:?}", h.value().state))
            .unwrap_or("unknown".into());
        let next_enabled = if p.enabled { "false" } else { "true" };
        let button_label = if p.enabled { "Disable" } else { "Enable" };
        let button_class = if p.enabled { "btn-danger" } else { "btn" };
        rows.push_str(&format!(
            r#"<tr><td class="font-mono text-sm text-cyan-400">{}</td><td class="text-sm">{}</td><td><span class="px-2 py-0.5 rounded {} text-[10px]">{}</span></td><td><div class="flex gap-2"><button class="{}" onclick="toggleProvider(this.dataset.provider,{})" data-provider="{}">{}</button><button class="btn" style="background:#334155;" onclick="testProvider(this.dataset.provider)" data-provider="{}">Test</button></div></td></tr>"#,
            escape_html(&p.id), health_str, if p.enabled { "bg-emerald-500/10 text-emerald-500" } else { "bg-white/5 text-slate-500" }, if p.enabled { "Enabled" } else { "Disabled" }, button_class, next_enabled, escape_html(&p.id), button_label, escape_html(&p.id)
        ));
    }
    let content = format!(
        r#"
        <div class="glass-card p-6 mb-6">
            <div class="flex items-center justify-between gap-4 mb-3">
                <div>
                    <h3 class="font-bold">MLX Runtime (Apple Silicon)</h3>
                    <p class="text-xs text-slate-500 mt-1">Read-only detection. TokenScavenger never installs, downloads, starts, or stops the MLX server.</p>
                </div>
                <span id="mlx-status-badge" class="text-xs text-slate-500">Checking…</span>
            </div>
            <div id="mlx-status-body" class="text-sm text-slate-400">Checking MLX status…</div>
        </div>
        <details class="advanced"><summary>Add provider</summary><div class="glass-card provider-add-card p-6 mb-6">
            <div class="flex items-center justify-between gap-4 mb-5">
                <div>
                    <h3 class="font-bold">Add Provider</h3>
                    <p class="text-xs text-slate-500 mt-1">Choose from the full baked-in provider catalog.</p>
                </div>
                <span class="text-xs text-slate-500">Paid fallback obeys routing policy</span>
            </div>
            <div class="provider-add-grid">
                <label class="provider-field">
                    <span>Provider</span>
                    <select id="new-provider-id" class="provider-input" onchange="syncProviderDefaults()">
                        {}
                    </select>
                </label>
                <label class="provider-field">
                    <span>API Key</span>
                    <input id="new-provider-key" class="provider-input" type="password" autocomplete="off" placeholder="sk-...">
                </label>
                <label class="provider-field">
                    <span>Base URL</span>
                    <input id="new-provider-base-url" class="provider-input" type="url" placeholder="Default">
                </label>
                <label class="toggle-row">
                    <input id="new-provider-free-only" class="toggle-input" type="checkbox">
                    <span class="toggle-track" aria-hidden="true"><span class="toggle-thumb"></span></span>
                    <span class="toggle-copy">
                        <span>Free only</span>
                        <small>Block paid endpoint use</small>
                    </span>
                </label>
                <label class="provider-field">
                    <span>Embeddings</span>
                    <select id="new-provider-embedding-support" class="provider-input">
                        <option value="auto">Auto probe</option>
                        <option value="enabled">Force on</option>
                        <option value="disabled">Force off</option>
                    </select>
                </label>
                <button class="btn provider-add-btn" onclick="addProvider()">Add Provider</button>
            </div>
        </div></details>
        <div class="glass-card overflow-hidden">
            <div class="px-6 py-4 border-b border-white/5 flex items-center justify-between bg-white/[0.02]">
                <h3 class="font-bold">Configured Providers</h3>
                <button id="refresh-discovery-btn" class="btn flex items-center justify-center min-w-[140px]" onclick="refreshDiscovery()">
                    <span class="btn-text">Refresh Discovery</span>
                </button>
            </div>
            <div class="p-0 overflow-x-auto">
                <table class="w-full text-left"><thead class="text-slate-500 border-b border-white/5 bg-white/[0.01]"><tr><th>ID</th><th>Health</th><th>Status</th><th>Actions</th></tr></thead><tbody class="divide-y divide-white/5">{}</tbody></table>
            </div>
        </div>"#,
        provider_options, rows
    );
    let scripts = r#"<script>
    const providerDefaults = __PROVIDER_DEFAULTS__;
    function syncProviderDefaults() {
        const id = document.getElementById('new-provider-id').value;
        const freeOnly = document.getElementById('new-provider-free-only');
        const baseUrl = document.getElementById('new-provider-base-url');
        const selected = providerDefaults.find(provider => provider.id === id) || {};
        freeOnly.checked = selected.free_only_default !== false;
        baseUrl.placeholder = selected.default_base_url || 'Default';
    }
    async function addProvider() {
        const id = document.getElementById('new-provider-id').value;
        const apiKey = document.getElementById('new-provider-key').value.trim();
        const baseUrl = document.getElementById('new-provider-base-url').value.trim();
        const freeOnly = document.getElementById('new-provider-free-only').checked;
        const embeddingSupport = document.getElementById('new-provider-embedding-support').value;
        if (!apiKey) { showModal('Error', 'API key is required', true); return; }
        const provider = { id, enabled: true, api_key: apiKey, free_only: freeOnly, embedding_support: embeddingSupport };
        if (baseUrl) provider.base_url = baseUrl;
        const r = await fetch('/admin/config', {method:'PUT', headers:{'Content-Type':'application/json'}, body:JSON.stringify({providers:[provider]})});
        if (r.ok) location.reload(); else showModal('Error', 'Provider add failed', true);
    }
    async function toggleProvider(id, enabled) { const r = await fetch('/admin/config', {method:'PUT', headers:{'Content-Type':'application/json'}, body:JSON.stringify({providers:[{id, enabled}]})}); if (r.ok) location.reload(); else showModal('Error', 'Provider update failed', true); }
    async function testProvider(id) { const r = await fetch('/admin/providers/'+encodeURIComponent(id)+'/test', {method:'POST'}); const data = await r.json(); showModal('Test Result', data, data.status === 'error'); }
    async function refreshDiscovery() { 
        const btn = document.getElementById('refresh-discovery-btn');
        if (!btn) return;
        btn.classList.add('btn-loading');
        try {
            const r = await fetch('/admin/providers/discovery/refresh', {method:'POST'}); 
            if (r.ok) location.reload(); 
            else showModal('Error', 'Discovery refresh failed', true); 
        } catch (e) {
            showModal('Error', 'Network error', true);
        } finally {
            btn.classList.remove('btn-loading');
        }
    }
    function escMlx(s) {{ return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;'); }}
    async function loadMlxStatus() {{
        const body = document.getElementById('mlx-status-body');
        const badge = document.getElementById('mlx-status-badge');
        if (!body || !badge) return;
        try {{
            const r = await fetch('/admin/mlx/status');
            if (!r.ok) throw new Error('status ' + r.status);
            const s = await r.json();
            badge.textContent = s.server_reachable ? 'Server reachable' : (s.runtime_installed ? 'Runtime installed, server down' : 'Not set up');
            let html = '<div>Platform: ' + (s.supported_platform ? 'Apple Silicon macOS' : 'Not Apple Silicon — MLX unsupported here') + '</div>';
            html += '<div>Runtime: ' + escMlx(s.runtime_detail) + '</div>';
            html += '<div>Server: ' + escMlx(s.base_url) + ' — ' + (s.server_reachable ? 'reachable' : 'not reachable') + '</div>';
            if (s.server_reachable && s.served_models && s.served_models.length) {{
                html += '<div>Served models: ' + escMlx(s.served_models.join(', ')) + '</div>';
            }}
            if (!s.server_reachable) {{
                html += '<div class="mt-2">Serve a model manually:</div><pre class="mt-1">' + escMlx(s.serve_command) + '</pre><div class="text-xs text-slate-500 mt-1">See documentation/mlx.md for install and run steps.</div>';
            }}
            body.innerHTML = html;
        }} catch (e) {{
            badge.textContent = 'Status unavailable';
            body.textContent = 'Could not load MLX status.';
        }}
    }}
    syncProviderDefaults();
    loadMlxStatus();
    </script>"#
        .replace("__PROVIDER_DEFAULTS__", &provider_defaults);
    render_shell("Providers", "providers", &content, &scripts, state)
}

/// Render the models view.
pub async fn render_models(state: &AppState) -> String {
    let models = crate::discovery::merge::get_all_models(state).await;
    let models_json = serde_json::to_string(&models)
        .unwrap_or("{}".into())
        .replace('<', r"\u003c");
    let initial_rows = render_initial_model_rows(&models);
    let content = format!(
        r#"
        <div class="glass-card overflow-hidden">
            <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02] flex items-center justify-between gap-4">
                <h3 class="font-bold">Model Catalog</h3>
                <div class="flex gap-2 text-sm flex-1 max-w-md ml-auto">
                    <input type="text" aria-label="Search models" id="modelSearch" placeholder="Search models..." class="flex-1" onkeyup="renderTable()">
                    <select aria-label="Filter by provider" id="providerFilter" onchange="renderTable()">
                        <option value="">All Providers</option>
                    </select>
                </div>
            </div>
            <div class="p-0 overflow-x-auto min-h-[300px]">
                <table class="w-full text-left">
                    <thead class="text-slate-500 border-b border-white/5 bg-white/[0.01]">
                        <tr><th>Model ID</th><th>Provider</th><th>Intelligence</th><th>Freshness</th><th>Status</th><th>Priority</th><th>Actions</th></tr>
                    </thead>
                    <tbody id="modelsTableBody" class="divide-y divide-white/5">{}</tbody>
                </table>
            </div>
            <div class="px-6 py-3 border-t border-white/5 bg-white/[0.01] flex items-center justify-between">
                <span id="pageInfo" class="text-xs text-slate-500"></span>
                <div class="flex gap-2">
                    <button class="btn" style="background:#334155;" onclick="prevPage()">Previous</button>
                    <button class="btn" style="background:#334155;" onclick="nextPage()">Next</button>
                </div>
            </div>
        </div>"#,
        initial_rows
    );
    let scripts = format!(
        r#"<script>
    let modelsData = {};
    let modelsArr = modelsData.models || [];
    let currentPage = 1;
    const pageSize = 10;
    
    function syncProviderFilter() {{
        const select = document.getElementById('providerFilter');
        const current = select.value;
        const providers = [...new Set(modelsArr.map(m => m.provider_id).filter(Boolean))].sort();
        select.innerHTML = '<option value="">All Providers</option>';
        providers.forEach(p => {{
            select.add(new Option(p,p));
        }});
        if (providers.includes(current)) select.value = current;
    }}

    function setModelStatus(message) {{
        document.getElementById('modelsTableBody').innerHTML = `<tr><td colspan="7" class="px-6 py-4 text-center text-slate-500">${{message}}</td></tr>`;
        document.getElementById('pageInfo').innerText = '';
    }}

    async function loadModels() {{
        try {{
            const response = await fetch('/admin/models', {{headers: {{'Accept': 'application/json'}}}});
            if (!response.ok) throw new Error(`HTTP ${{response.status}}`);
            modelsData = await response.json();
            modelsArr = modelsData.models || [];
            currentPage = 1;
            syncProviderFilter();
            renderTable();
        }} catch (error) {{
            console.error('Failed to load model catalog', error);
            if (modelsArr.length > 0) {{
                syncProviderFilter();
                renderTable();
            }} else {{
                setModelStatus('Failed to load models');
            }}
        }}
    }}

    function renderTable() {{
        const search = document.getElementById('modelSearch').value.toLowerCase();
        const prov = document.getElementById('providerFilter').value;
        const filtered = modelsArr.filter(m => {{
            const matchS = (m.upstream_model_id || '').toLowerCase().includes(search);
            const matchP = prov ? m.provider_id === prov : true;
            return matchS && matchP;
        }});
        const totalPages = Math.max(1, Math.ceil(filtered.length / pageSize));
        if (currentPage > totalPages) currentPage = totalPages;
        const start = (currentPage - 1) * pageSize;
        const slice = filtered.slice(start, start + pageSize);

        let html = '';
        if (slice.length === 0) {{
            html = `<tr><td colspan="7" class="px-6 py-4 text-center text-slate-500">No models found</td></tr>`;
        }} else {{
            slice.forEach(m => {{
                const u = m.upstream_model_id || '?';
                const p = m.provider_id || '?';
                const intel = m.intelligence || {{}};
                const tags = (intel.task_tags || []).slice(0, 3).map(t => `<span class="intelligence-pill intelligence-pill-task" title="Task capability">${{htmlText(t)}}</span>`).join('');
                const modalities = (intel.modalities || []).map(t => `<span class="intelligence-pill intelligence-pill-modality" title="Input modality">${{htmlText(t)}}</span>`).join('');
                const context = intel.context_window ? `${{Number(intel.context_window).toLocaleString()}} ctx` : 'unknown ctx';
                const freshness = m.freshness || intel.freshness || 'Unknown';
                const freshnessScore = Math.round((m.freshness_score || intel.freshness_score || 0) * 100);
                const enabled = m.enabled !== false;
                const next_enabled = !enabled;
                const button_label = enabled ? "Disable" : "Enable";
                const button_class = enabled ? "btn-danger" : "btn";
                const prio = Number(m.priority ?? 100);
                const status_html = enabled 
                    ? `<span class="px-2 py-0.5 rounded bg-emerald-500/10 text-emerald-500 text-[10px]">Enabled</span>`
                    : `<span class="px-2 py-0.5 rounded bg-white/5 text-slate-500 text-[10px]">Disabled</span>`;
                html += `<tr><td class="font-mono text-sm text-cyan-400">${{htmlText(u)}}<div class="text-[10px] text-slate-500 mt-1">${{htmlText(intel.family || 'general')}} · ${{context}}</div></td><td class="text-sm">${{htmlText(p)}}</td><td><div class="intelligence-pills">${{tags}}${{modalities}}</div></td><td class="text-xs"><span class="text-slate-300">${{htmlText(freshness)}}</span><div class="text-[10px] text-slate-500">${{freshnessScore}}%</div></td><td>${{status_html}}</td><td><input type="number" value="${{prio}}" class="w-16 bg-black/20 border border-white/10 rounded px-2 py-0.5 text-xs text-center" onchange="updateModelPriority(decodeURIComponent('${{encodedArgument(p)}}'),decodeURIComponent('${{encodedArgument(u)}}'), this.value)"></td><td><button class="${{button_class}}" onclick="toggleModel(decodeURIComponent('${{encodedArgument(p)}}'),decodeURIComponent('${{encodedArgument(u)}}'),${{next_enabled}})">${{button_label}}</button></td></tr>`;
            }});
        }}
        document.getElementById('modelsTableBody').innerHTML = html;
        document.getElementById('pageInfo').innerText = `Page ${{currentPage}} of ${{totalPages}} (${{filtered.length}} total)`;
    }}

    function prevPage() {{ if (currentPage > 1) {{ currentPage--; renderTable(); }} }}
    function nextPage() {{ const search = document.getElementById('modelSearch').value.toLowerCase(); const prov = document.getElementById('providerFilter').value; const totalPages = Math.ceil(modelsArr.filter(m => (m.upstream_model_id || '').toLowerCase().includes(search) && (prov ? m.provider_id === prov : true)).length / pageSize); if (currentPage < totalPages) {{ currentPage++; renderTable(); }} }}

    async function toggleModel(provider_id, model_id, enabled) {{ const r = await fetch('/admin/config', {{method:'PUT', headers:{{'Content-Type':'application/json'}}, body:JSON.stringify({{models:[{{provider_id, model_id, enabled}}]}})}}); if (r.ok) loadModels(); else showModal('Error', 'Model update failed', true); }}
    async function updateModelPriority(provider_id, model_id, priority) {{ const r = await fetch('/admin/config', {{method:'PUT', headers:{{'Content-Type':'application/json'}}, body:JSON.stringify({{models:[{{provider_id, model_id, priority: parseInt(priority)}}]}})}}); if (r.ok) loadModels(); else showModal('Error', 'Priority update failed', true); }}
    
    syncProviderFilter();
    renderTable();
    loadModels();
    </script>"#,
        models_json
    );
    render_shell("Models", "models", &content, &scripts, state)
}

fn render_initial_model_rows(models: &serde_json::Value) -> String {
    let Some(models) = models.get("models").and_then(|value| value.as_array()) else {
        return r#"<tr><td colspan="7" class="px-6 py-4 text-center text-slate-500">No models found</td></tr>"#.to_string();
    };
    if models.is_empty() {
        return r#"<tr><td colspan="7" class="px-6 py-4 text-center text-slate-500">No models found</td></tr>"#.to_string();
    }

    models
        .iter()
        .take(10)
        .map(|model| {
            let upstream = escape_html(
                model
                    .get("upstream_model_id")
                    .and_then(|value| value.as_str())
                    .unwrap_or("?"),
            );
            let provider = escape_html(
                model
                    .get("provider_id")
                    .and_then(|value| value.as_str())
                    .unwrap_or("?"),
            );
            let enabled = model
                .get("enabled")
                .and_then(|value| value.as_bool())
                .unwrap_or(true);
            let priority = model
                .get("priority")
                .and_then(|value| value.as_i64())
                .unwrap_or(100);
            let intelligence = model.get("intelligence").unwrap_or(&serde_json::Value::Null);
            let family = escape_html(
                intelligence
                    .get("family")
                    .and_then(|value| value.as_str())
                    .unwrap_or("general"),
            );
            let context = intelligence
                .get("context_window")
                .and_then(|value| value.as_u64())
                .map(|value| value.to_string())
                .unwrap_or_else(|| "unknown".to_string());
            let freshness = escape_html(
                model
                    .get("freshness")
                    .or_else(|| intelligence.get("freshness"))
                    .and_then(|value| value.as_str())
                    .unwrap_or("Unknown"),
            );
            let status = if enabled {
                r#"<span class="px-2 py-0.5 rounded bg-emerald-500/10 text-emerald-500 text-[10px]">Enabled</span>"#
            } else {
                r#"<span class="px-2 py-0.5 rounded bg-white/5 text-slate-500 text-[10px]">Disabled</span>"#
            };
            format!(
                r#"<tr><td class="font-mono text-sm text-cyan-400">{}<div class="text-[10px] text-slate-500 mt-1">{} · {} ctx</div></td><td class="text-sm">{}</td><td class="text-xs text-slate-500">Loading...</td><td class="text-xs">{}</td><td>{}</td><td class="text-sm">{}</td><td class="text-xs text-slate-500">Loading...</td></tr>"#,
                upstream, family, context, provider, freshness, status, priority
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn escape_url_path_segment(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

fn json_string_list(value: Option<&serde_json::Value>) -> Vec<String> {
    value
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(ToString::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn render_project_policy_chips(items: &[String], empty_label: &str, class_name: &str) -> String {
    if items.is_empty() {
        return format!(
            r#"<span class="project-policy-chip project-policy-chip-empty">{}</span>"#,
            escape_html(empty_label)
        );
    }
    items
        .iter()
        .map(|item| {
            format!(
                r#"<span class="project-policy-chip {}">{}</span>"#,
                class_name,
                escape_html(item)
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

fn render_project_policy_summary(project: &serde_json::Value) -> String {
    let model_groups = json_string_list(project.get("allowed_model_groups"));
    let provider_allowlist = json_string_list(project.get("provider_allowlist"));
    let provider_denylist = json_string_list(project.get("provider_denylist"));
    let privacy = project
        .get("privacy_profile")
        .and_then(|value| value.as_str())
        .unwrap_or("default");
    let allow_paid = project
        .get("allow_paid_fallback")
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    format!(
        r#"<div class="project-policy-stack">
            <div class="project-policy-row"><span>Groups</span><div>{}</div></div>
            <div class="project-policy-row"><span>Privacy</span><div><span class="project-policy-chip project-policy-chip-privacy">{}</span><span class="project-policy-chip {}">{}</span></div></div>
            <div class="project-policy-row"><span>Allow</span><div>{}</div></div>
            <div class="project-policy-row"><span>Deny</span><div>{}</div></div>
        </div>"#,
        render_project_policy_chips(
            &model_groups,
            "All model groups",
            "project-policy-chip-group"
        ),
        escape_html(privacy),
        if allow_paid {
            "project-policy-chip-paid"
        } else {
            "project-policy-chip-free"
        },
        if allow_paid {
            "paid fallback"
        } else {
            "free/local only"
        },
        render_project_policy_chips(
            &provider_allowlist,
            "All providers",
            "project-policy-chip-provider"
        ),
        render_project_policy_chips(
            &provider_denylist,
            "No denylist",
            "project-policy-chip-deny"
        ),
    )
}

/// Render the routing view.
pub async fn render_routing(state: &AppState) -> String {
    let config = state.config();
    let order = config.routing.provider_order.join(" → ");
    let default_model = config
        .routing
        .provider_order
        .first()
        .map(|_| "test-model")
        .unwrap_or("default");
    let content = format!(
        r#"
        <div class="grid gap-6">
            <div class="glass-card p-6">
                <h3 class="font-bold mb-4 text-emerald-400">Routing Configuration</h3>
                <div class="text-sm text-slate-400 mb-1 uppercase tracking-wider font-bold">Provider Fallback Order</div>
                <div class="font-mono bg-black/30 p-3 rounded text-cyan-400 mb-4">{}</div>
                <div class="flex gap-4"><span class="bg-white/5 px-3 py-1 rounded text-sm">Free First: <span class="font-bold">{}</span></span><span class="bg-white/5 px-3 py-1 rounded text-sm">Paid Fallback: <span class="font-bold">{}</span></span><span class="bg-white/5 px-3 py-1 rounded text-sm">Subtask routing: <span class="font-bold">{}</span></span></div>
            </div>
            <div class="glass-card overflow-hidden">
                <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02]"><h3 class="font-bold">Route Plan Explorer</h3></div>
                <div class="p-6">
                    <div class="flex gap-4 mb-4">
                        <input id="plan-model" value="{}" aria-label="Model" class="flex-1">
                        <select id="plan-endpoint" aria-label="Endpoint"><option value="chat">chat</option><option value="embeddings">embeddings</option></select>
                        <button class="btn" onclick="explainPlan()">Explain</button>
                    </div>
                    <div id="route-plan" class="bg-black/50 p-4 rounded text-sm text-slate-400 min-h-[100px] overflow-hidden">
                        <div class="text-center text-slate-500 py-4">Click explain to view the routing plan.</div>
                    </div>
                </div>
            </div>
            <div class="glass-card overflow-hidden">
                <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02]"><h3 class="font-bold">Subtask preview</h3></div>
                <div class="p-6 grid gap-3">
                    <textarea id="preview-message" aria-label="Representative message" class="min-h-[80px]" placeholder="Representative task text. This is not stored."></textarea>
                    <div class="flex gap-4">
                        <input id="preview-task" aria-label="Task type" placeholder="task type">
                        <select id="preview-tier" aria-label="Simulated tier"><option value="">no simulation</option><option value="economy">simulate economy</option><option value="standard">simulate standard</option><option value="advanced">simulate advanced</option></select>
                        <button class="btn" onclick="previewPlan()">Preview</button>
                    </div>
                    <div id="route-preview" class="text-sm text-slate-400"></div>
                </div>
            </div>
        </div>"#,
        escape_html(&order),
        config.routing.free_first,
        config.routing.allow_paid_fallback,
        if config.routing.agent.enabled {
            "enabled"
        } else {
            "disabled"
        },
        default_model
    );
    let scripts = r#"<script>
    function esc(value) {
        return String(value ?? '').replace(/[&<>"']/g, function(ch) {
            return {'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[ch];
        });
    }
    function renderAttempts(data) {
        const eligible = function(attempt) { return attempt.included === true || attempt.eligible === true; };
        let html = '<div class="mb-4 flex items-center gap-2"><span class="px-2 py-1 bg-white/5 rounded">Requested: <strong class="text-white">' + esc(data.requested_model) + '</strong></span><span class="px-2 py-1 bg-white/5 rounded">Resolved: <strong class="text-emerald-400">' + esc(data.resolved_model) + '</strong></span></div>';
        if (data.decision && data.decision.adaptive) {
            html += '<div class="mb-4 text-xs text-slate-300">Phase ' + esc(data.decision.phase) + ' · tier ' + esc(data.decision.tier) + ' · source ' + esc(data.decision.source) + ' · pin ' + esc(data.decision.pin) + ' · classifier ' + esc(data.decision.classifier_status) + (data.decision.simulated ? ' · simulated' : '') + (data.decision.classification_required ? ' · classification required for execution' : '') + '</div>';
        }
        html += '<div class="space-y-2">';
        if (data.attempts && data.attempts.length > 0) {
            data.attempts.forEach(function(attempt, index) {
                const provider = attempt.provider_id || attempt.provider;
                const model = attempt.model_id || attempt.upstream_model;
                html += '<div class="flex items-center gap-3 p-3 bg-white/[0.02] border border-white/5 rounded"><div class="w-6 h-6 rounded-full bg-black/40 flex items-center justify-center font-bold text-[10px]">' + (index + 1) + '</div><div class="flex-1"><div class="font-bold text-white">' + esc(provider) + ' <span class="text-cyan-400 font-mono text-xs ml-2">' + esc(model) + '</span></div></div><div class="text-right"><div class="font-bold text-[10px] uppercase tracking-wide ' + (eligible(attempt) ? 'text-emerald-500' : 'text-slate-500') + '">' + (eligible(attempt) ? 'Eligible' : 'Filtered') + '</div>' + (attempt.reason ? '<div class="text-xs text-red-400">' + esc(attempt.reason) + '</div>' : '') + '</div></div>';
            });
        } else {
            html += '<div class="text-red-400 p-4 bg-red-400/10 rounded">No eligible routes found. Request would fail.</div>';
        }
        return html + '</div>';
    }
    async function explainPlan() {
        const model = encodeURIComponent(document.getElementById('plan-model').value);
        const endpoint = encodeURIComponent(document.getElementById('plan-endpoint').value);
        const response = await fetch('/admin/route-plan?model=' + model + '&endpoint=' + endpoint);
        document.getElementById('route-plan').innerHTML = renderAttempts(await response.json());
    }
    async function previewPlan() {
        const response = await fetch('/admin/route-plan/preview', {
            method: 'POST',
            headers: {'Content-Type': 'application/json'},
            body: JSON.stringify({
                model: document.getElementById('plan-model').value,
                messages: [{role: 'user', content: document.getElementById('preview-message').value}],
                task_type: document.getElementById('preview-task').value,
                simulated_tier: document.getElementById('preview-tier').value || null
            })
        });
        const data = await response.json();
        document.getElementById('route-preview').innerHTML = response.ok ? renderAttempts(data) : '<div class="text-red-400">' + esc(data.error && data.error.message) + '</div>';
    }
    </script>"#;
    render_shell("Routing", "routing", &content, scripts, state)
}

/// Render the usage view.
pub async fn render_usage(state: &AppState) -> String {
    let series = crate::usage::aggregation::get_usage_series(state, "24h").await;
    let pricing = crate::usage::pricing_catalog::get_pricing_state(&state.db).await;
    let rows = match series.get("series").and_then(|s| s.as_array()) {
        Some(arr) => arr.iter().map(|entry| {
            let p = entry.get("provider_id").and_then(|v| v.as_str()).unwrap_or("?");
            let inp = entry.get("input_tokens").and_then(|v| v.as_i64()).unwrap_or(0);
            let out = entry.get("output_tokens").and_then(|v| v.as_i64()).unwrap_or(0);
            let cost = entry.get("estimated_cost_usd").and_then(|v| v.as_f64()).unwrap_or(0.0);
            format!(r#"<tr><td class="font-bold">{}</td><td class="font-mono">{}</td><td class="font-mono">{}</td><td class="font-mono text-emerald-400">${:.4}</td></tr>"#, escape_html(p), inp, out, cost)
        }).collect::<Vec<_>>().join("\n"),
        None => "<tr><td colspan=\"4\" class=\"px-6 py-4 text-center text-slate-500\">No usage data</td></tr>".into(),
    };
    let pricing_rows = match pricing.get("rates").and_then(|r| r.as_array()) {
        Some(arr) if !arr.is_empty() => arr.iter().map(|rate| {
            let provider = rate.get("provider_id").and_then(|v| v.as_str()).unwrap_or("?");
            let model = rate.get("model_id").and_then(|v| v.as_str()).unwrap_or("?");
            let input = rate.get("input_per_1m").and_then(|v| v.as_f64()).map(|v| format!("${:.4}", v)).unwrap_or_else(|| "-".into());
            let cached = rate.get("cached_input_per_1m").and_then(|v| v.as_f64()).map(|v| format!("${:.4}", v)).unwrap_or_else(|| "-".into());
            let output = rate.get("output_per_1m").and_then(|v| v.as_f64()).map(|v| format!("${:.4}", v)).unwrap_or_else(|| "-".into());
            let confidence = rate.get("confidence").and_then(|v| v.as_str()).unwrap_or("unknown");
            let source = rate.get("source_kind").and_then(|v| v.as_str()).unwrap_or("unknown");
            format!(r#"<tr class="pricing-row" data-provider="{}" data-model="{}"><td class="font-bold">{}</td><td class="font-mono text-xs text-cyan-400">{}</td><td class="font-mono">{}</td><td class="font-mono">{}</td><td class="font-mono">{}</td><td><span class="px-2 py-0.5 rounded bg-white/5 text-[10px] uppercase">{}</span></td><td class="text-xs text-slate-400">{}</td></tr>"#, escape_html(provider), escape_html(model), escape_html(provider), escape_html(model), input, cached, output, escape_html(confidence), escape_html(source))
        }).collect::<Vec<_>>().join("\n"),
        _ => "<tr><td colspan=\"7\" class=\"px-6 py-4 text-center text-slate-500\">No pricing data</td></tr>".into(),
    };
    let source_rows = match pricing.get("sources").and_then(|s| s.as_array()) {
        Some(arr) if !arr.is_empty() => arr.iter().map(|source| {
            let provider = source.get("provider_id").and_then(|v| v.as_str()).unwrap_or("?");
            let kind = source.get("source_kind").and_then(|v| v.as_str()).unwrap_or("?");
            let status = source.get("status").and_then(|v| v.as_str()).unwrap_or("unknown");
            let last_success = source.get("last_success_at").and_then(|v| v.as_str()).unwrap_or("-");
            let error = source.get("last_error_summary").and_then(|v| v.as_str()).unwrap_or("");
            let color = if status == "ok" { "text-emerald-400" } else { "text-red-400" };
            format!(r#"<tr><td class="font-bold">{}</td><td class="font-mono text-xs">{}</td><td class="{} text-xs font-bold uppercase">{}</td><td class="font-mono text-xs">{}</td><td class="text-xs text-slate-500">{}</td></tr>"#, escape_html(provider), escape_html(kind), color, escape_html(status), escape_html(last_success), escape_html(error))
        }).collect::<Vec<_>>().join("\n"),
        _ => "<tr><td colspan=\"5\" class=\"px-6 py-4 text-center text-slate-500\">No pricing sources checked yet</td></tr>".into(),
    };
    let content = format!(
        r#"
        <div class="glass-card overflow-hidden">
            <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02]"><h3 class="font-bold">Usage Totals (Last 24h)</h3></div>
            <div class="p-0 overflow-x-auto">
                <table class="w-full text-left"><thead class="text-slate-500 border-b border-white/5 bg-white/[0.01]"><tr><th>Provider</th><th>Input Tokens</th><th>Output Tokens</th><th>Est. Cost</th></tr></thead><tbody class="divide-y divide-white/5">{}</tbody></table>
            </div>
        </div>
        <div class="glass-card overflow-hidden">
            <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02] flex items-center justify-between gap-4 flex-wrap">
                <h3 class="font-bold">Pricing Catalog</h3>
                <div class="flex items-center gap-3">
                    <input type="text" aria-label="Filter pricing" id="pricing-search" placeholder="Filter provider or model..." class="bg-white/5 border border-white/10 rounded px-3 py-1 text-sm w-48 focus:outline-none focus:border-cyan-400/50" oninput="filterPricing()">
                    <button class="btn" onclick="refreshPricing()">Refresh Pricing</button>
                </div>
            </div>
            <div class="p-0 overflow-x-auto">
                <table class="w-full text-left"><thead class="text-slate-500 border-b border-white/5 bg-white/[0.01]"><tr><th>Provider</th><th>Model</th><th>Input / 1M</th><th>Cached / 1M</th><th>Output / 1M</th><th>Confidence</th><th>Source</th></tr></thead><tbody id="pricing-tbody" class="divide-y divide-white/5">{}</tbody></table>
                <div id="pricing-empty" class="hidden px-6 py-4 text-center text-slate-500">No pricing rates match this filter</div>
            </div>
            <div id="pricing-pagination" class="px-6 py-3 border-t border-white/5 bg-white/[0.01] flex items-center justify-between text-sm text-slate-400">
                <span id="pricing-count"></span>
                <div class="flex items-center gap-2">
                    <button id="pricing-prev" class="btn text-xs" onclick="prevPricingPage()" disabled>&laquo; Prev</button>
                    <span id="pricing-page-indicator"></span>
                    <button id="pricing-next" class="btn text-xs" onclick="nextPricingPage()">&raquo; Next</button>
                </div>
            </div>
        </div>
        <div class="glass-card overflow-hidden">
            <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02]"><h3 class="font-bold">Pricing Source Freshness</h3></div>
            <div class="p-0 overflow-x-auto">
                <table class="w-full text-left"><thead class="text-slate-500 border-b border-white/5 bg-white/[0.01]"><tr><th>Provider</th><th>Source</th><th>Status</th><th>Last Success</th><th>Last Error</th></tr></thead><tbody class="divide-y divide-white/5">{}</tbody></table>
            </div>
        </div>"#,
        rows, pricing_rows, source_rows
    );
    let scripts = r#"<script>
    async function refreshPricing() {
        const btn = event.target;
        const orig = btn.innerText;
        btn.disabled = true;
        btn.innerText = 'Refreshing...';
        try {
            const r = await fetch('/admin/pricing/refresh', { method: 'POST' });
            if (r.ok) location.reload();
            else showModal('Error', 'Pricing refresh failed', true);
        } finally {
            btn.disabled = false;
            btn.innerText = orig;
        }
    }

    let pricingPage = 0;
    const PRICING_PAGE_SIZE = 20;

    function allPricingRows() {
        const tbody = document.getElementById('pricing-tbody');
        if (!tbody) return [];
        return [...tbody.querySelectorAll('.pricing-row')];
    }

    function visiblePricingRows(rows) {
        const search = document.getElementById('pricing-search');
        const q = search ? search.value.trim().toLowerCase() : '';
        return rows.filter(row => {
            if (!q) return true;
            const prov = (row.dataset.provider || '').toLowerCase();
            const model = (row.dataset.model || '').toLowerCase();
            const text = row.innerText.toLowerCase();
            return prov.includes(q) || model.includes(q) || text.includes(q);
        });
    }

    function renderPricingPage() {
        try {
            const rows = allPricingRows();
            const filtered = visiblePricingRows(rows);
            const totalPages = Math.max(1, Math.ceil(filtered.length / PRICING_PAGE_SIZE));
            if (pricingPage >= totalPages) pricingPage = totalPages - 1;
            rows.forEach(r => { r.style.display = 'none'; });
            const start = pricingPage * PRICING_PAGE_SIZE;
            const page = filtered.slice(start, start + PRICING_PAGE_SIZE);
            page.forEach(r => { r.style.display = ''; });
            const countEl = document.getElementById('pricing-count');
            const indicatorEl = document.getElementById('pricing-page-indicator');
            const prevEl = document.getElementById('pricing-prev');
            const nextEl = document.getElementById('pricing-next');
            const paginationEl = document.getElementById('pricing-pagination');
            const emptyEl = document.getElementById('pricing-empty');
            if (countEl) countEl.innerText = filtered.length + ' rate' + (filtered.length !== 1 ? 's' : '');
            if (indicatorEl) indicatorEl.innerText = 'Page ' + (pricingPage + 1) + ' / ' + totalPages;
            if (prevEl) prevEl.disabled = pricingPage === 0;
            if (nextEl) nextEl.disabled = pricingPage >= totalPages - 1;
            if (paginationEl) paginationEl.style.display = filtered.length <= PRICING_PAGE_SIZE ? 'none' : '';
            if (emptyEl) emptyEl.classList.toggle('hidden', filtered.length !== 0);
        } catch(e) {
            console.error('renderPricingPage error:', e);
        }
    }

    function filterPricing() {
        pricingPage = 0;
        renderPricingPage();
    }
    function prevPricingPage() { if (pricingPage > 0) { pricingPage--; renderPricingPage(); } }
    function nextPricingPage() {
        const totalPages = Math.max(1, Math.ceil(visiblePricingRows(allPricingRows()).length / PRICING_PAGE_SIZE));
        if (pricingPage < totalPages - 1) {
            pricingPage++;
            renderPricingPage();
        }
    }

    renderPricingPage();
    </script>"#;
    render_shell("Usage", "usage", &content, scripts, state)
}

pub async fn render_projects(state: &AppState) -> String {
    let projects = crate::projects::list_projects(state)
        .await
        .unwrap_or_else(|_| serde_json::json!({ "projects": [] }));
    let rows = projects
        .get("projects")
        .and_then(|value| value.as_array())
        .map(|projects| {
            projects
                .iter()
                .map(|project| {
                    let id = escape_html(project.get("project_id").and_then(|v| v.as_str()).unwrap_or("?"));
                    let id_url = escape_url_path_segment(project.get("project_id").and_then(|v| v.as_str()).unwrap_or("?"));
                    let name = escape_html(project.get("display_name").and_then(|v| v.as_str()).unwrap_or("?"));
                    let enabled = project.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
                    let policy = render_project_policy_summary(project);
                    let keys = project.get("keys").and_then(|v| v.as_array()).map(|keys| keys.len()).unwrap_or(0);
                    let cost_day = project.get("max_cost_per_day_usd").and_then(|v| v.as_f64()).map(|v| format!("${v:.2}")).unwrap_or_else(|| "-".into());
                    let status = if enabled { "Enabled" } else { "Disabled" };
                    let status_class = if enabled { "text-emerald-400" } else { "text-red-400" };
                    format!(r#"<tr>
                        <td><div class="font-bold">{}</div><div class="font-mono text-[10px] text-slate-500">{}</div></td>
                        <td><span class="{} text-xs font-bold uppercase">{}</span></td>
                        <td>{}</td>
                        <td class="font-mono text-xs">{}</td>
                        <td class="font-mono text-xs">{}</td>
                        <td class="text-right">
                            <button class="btn text-xs" data-project-id="{}" onclick="issueKeyFromButton(this)">Issue key</button>
                            <button class="btn text-xs" style="background:#334155;" data-project-id="{}" data-project-name="{}" onclick="loadProjectUsageFromButton(this)">Usage</button>
                            <a class="btn text-xs" href="/admin/projects/{}/export.csv">CSV</a>
                            <a class="btn text-xs" href="/admin/projects/{}/diagnostics/bundle">Diagnostics</a>
                        </td>
                    </tr>"#, name, id, status_class, status, policy, keys, cost_day, id, id, name, id_url, id_url)
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .filter(|rows| !rows.is_empty())
        .unwrap_or_else(|| "<tr><td colspan=\"6\" class=\"px-6 py-4 text-center text-slate-500\">No projects configured</td></tr>".into());

    let content = format!(
        r#"
        <div class="grid grid-cols-1 xl:grid-cols-[1fr_24rem] gap-6">
            <div class="glass-card overflow-hidden">
                <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02] flex items-center justify-between gap-4 flex-wrap">
                    <h3 class="font-bold">Projects</h3>
                </div>
                <div class="p-0 overflow-x-auto">
                    <table class="w-full text-left">
                        <thead class="text-slate-500 border-b border-white/5 bg-white/[0.01]">
                            <tr><th>Project</th><th>Status</th><th>Policy</th><th>Keys</th><th>Daily Cost Cap</th><th class="text-right">Actions</th></tr>
                        </thead>
                        <tbody class="divide-y divide-white/5">{}</tbody>
                    </table>
                </div>
            </div>
            <div class="glass-card p-5 space-y-4">
                <h3 class="font-bold">New Project</h3>
                <label class="block"><span class="text-xs font-bold text-slate-500 uppercase">Name</span><input id="project-name" class="mt-2 w-full" placeholder="staging"></label>
                <label class="block project-model-group-field">
                    <span class="text-xs font-bold text-slate-500 uppercase">Allowed Model Groups</span>
                    <div id="project-model-group-select" class="project-combobox mt-2" onclick="focusProjectModelSearch()">
                        <div id="project-model-chips" class="project-combobox-chips"></div>
                        <input id="project-model-search" class="project-combobox-input" type="text" placeholder="Search model groups" autocomplete="off" role="combobox" aria-controls="project-model-options" aria-expanded="false" onfocus="filterProjectModelGroups()" oninput="filterProjectModelGroups()" onkeydown="handleProjectModelKeydown(event)">
                    </div>
                    <div id="project-model-options" class="project-combobox-options hidden" role="listbox"></div>
                </label>
                <label class="block"><span class="text-xs font-bold text-slate-500 uppercase">Daily Cost Cap USD</span><input id="project-cost-day" type="number" min="0" step="0.01" class="mt-2 w-full" placeholder="2.00"></label>
                <label class="block"><span class="text-xs font-bold text-slate-500 uppercase">Privacy Profile</span>
                    <select id="project-privacy" class="mt-2 w-full">
                        <option value="default">default</option>
                        <option value="free_only">free_only</option>
                        <option value="local_only">local_only</option>
                    </select>
                </label>
                <label class="toggle-row">
                    <input id="project-paid" class="toggle-input" type="checkbox">
                    <span class="toggle-track" aria-hidden="true"><span class="toggle-thumb"></span></span>
                    <span class="toggle-copy">
                        <span>Allow paid fallback</span>
                        <small>Project paid providers</small>
                    </span>
                </label>
                <div class="flex justify-end pt-2">
                    <button class="btn" onclick="createProject()">Create Project</button>
                </div>
            </div>
        </div>
        <div id="project-usage-panel" class="glass-card overflow-hidden hidden">
            <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02] flex items-center justify-between gap-4 flex-wrap">
                <div>
                    <h3 class="font-bold">Project Usage</h3>
                    <div id="project-usage-title" class="font-mono text-[11px] text-slate-500 mt-1">Select a project</div>
                </div>
                <div class="flex items-center gap-2">
                    <a id="project-usage-csv" class="btn text-xs" href="/admin/projects">CSV</a>
                    <a id="project-usage-diagnostics" class="btn text-xs" href="/admin/projects">Diagnostics</a>
                    <button class="btn text-xs" style="background:#334155;" onclick="hideProjectUsage()">Close</button>
                </div>
            </div>
            <div class="p-5 grid grid-cols-1 md:grid-cols-4 gap-4">
                <div class="project-usage-metric"><span>Requests Today</span><strong id="project-usage-requests">0</strong></div>
                <div class="project-usage-metric"><span>Input Tokens</span><strong id="project-usage-input">0</strong></div>
                <div class="project-usage-metric"><span>Output Tokens</span><strong id="project-usage-output">0</strong></div>
                <div class="project-usage-metric"><span>Estimated Cost</span><strong id="project-usage-cost">$0.00</strong></div>
            </div>
            <div class="overflow-x-auto border-t border-white/5">
                <table class="w-full text-left">
                    <thead class="text-slate-500 border-b border-white/5 bg-white/[0.01]">
                        <tr><th>Request</th><th>Endpoint</th><th>Requested Model</th><th>Provider</th><th>Status</th><th>Key</th><th>Tokens</th><th>Cost</th></tr>
                    </thead>
                    <tbody id="project-usage-rows" class="divide-y divide-white/5">
                        <tr><td colspan="8" class="px-6 py-4 text-center text-slate-500">Select a project to load usage attribution</td></tr>
                    </tbody>
                </table>
            </div>
        </div>
        "#,
        rows
    );
    let scripts = r#"<script>
    let projectModelGroups = [];
    let selectedProjectModelGroups = [];
    let highlightedProjectModelIndex = -1;

    function escapeProjectHtml(value) {
        return String(value).replace(/[&<>"']/g, ch => ({
            '&': '&amp;',
            '<': '&lt;',
            '>': '&gt;',
            '"': '&quot;',
            "'": '&#39;'
        })[ch]);
    }
    function focusProjectModelSearch() {
        document.getElementById('project-model-search').focus();
    }
    function projectModelCandidates() {
        const query = document.getElementById('project-model-search').value.trim().toLowerCase();
        return projectModelGroups
            .filter(group => !selectedProjectModelGroups.includes(group))
            .filter(group => !query || group.toLowerCase().includes(query))
            .slice(0, 12);
    }
    function renderProjectModelChips() {
        const chips = document.getElementById('project-model-chips');
        chips.innerHTML = selectedProjectModelGroups.map(group => `
            <span class="project-combobox-chip">
                <span>${escapeProjectHtml(group)}</span>
                <button type="button" onclick="removeProjectModelGroup('${encodedArgument(group)}')" aria-label="Remove ${escapeProjectHtml(group)}">&times;</button>
            </span>
        `).join('');
    }
    function renderProjectModelOptions(candidates) {
        const options = document.getElementById('project-model-options');
        const search = document.getElementById('project-model-search');
        if (candidates.length === 0) {
            options.classList.add('hidden');
            search.setAttribute('aria-expanded', 'false');
            highlightedProjectModelIndex = -1;
            return;
        }
        if (highlightedProjectModelIndex >= candidates.length) highlightedProjectModelIndex = candidates.length - 1;
        options.innerHTML = candidates.map((group, index) => `
            <button type="button" class="project-combobox-option ${index === highlightedProjectModelIndex ? 'active' : ''}" role="option" onclick="selectProjectModelGroup('${encodedArgument(group)}')">
                <span>${escapeProjectHtml(group)}</span>
            </button>
        `).join('');
        options.classList.remove('hidden');
        search.setAttribute('aria-expanded', 'true');
    }
    function filterProjectModelGroups() {
        highlightedProjectModelIndex = -1;
        renderProjectModelOptions(projectModelCandidates());
    }
    function selectProjectModelGroup(encodedGroup) {
        const group = decodeURIComponent(encodedGroup);
        if (!selectedProjectModelGroups.includes(group)) {
            selectedProjectModelGroups.push(group);
            selectedProjectModelGroups.sort();
        }
        document.getElementById('project-model-search').value = '';
        renderProjectModelChips();
        renderProjectModelOptions(projectModelCandidates());
        focusProjectModelSearch();
    }
    function removeProjectModelGroup(encodedGroup) {
        const group = decodeURIComponent(encodedGroup);
        selectedProjectModelGroups = selectedProjectModelGroups.filter(item => item !== group);
        renderProjectModelChips();
        renderProjectModelOptions(projectModelCandidates());
    }
    function handleProjectModelKeydown(event) {
        const candidates = projectModelCandidates();
        if (event.key === 'ArrowDown') {
            event.preventDefault();
            highlightedProjectModelIndex = Math.min(candidates.length - 1, highlightedProjectModelIndex + 1);
            renderProjectModelOptions(candidates);
        } else if (event.key === 'ArrowUp') {
            event.preventDefault();
            highlightedProjectModelIndex = Math.max(0, highlightedProjectModelIndex - 1);
            renderProjectModelOptions(candidates);
        } else if (event.key === 'Enter') {
            if (highlightedProjectModelIndex >= 0 && candidates[highlightedProjectModelIndex]) {
                event.preventDefault();
                selectProjectModelGroup(encodeURIComponent(candidates[highlightedProjectModelIndex]));
            }
        } else if (event.key === 'Backspace' && event.target.value === '' && selectedProjectModelGroups.length > 0) {
            selectedProjectModelGroups.pop();
            renderProjectModelChips();
        } else if (event.key === 'Escape') {
            document.getElementById('project-model-options').classList.add('hidden');
            event.target.setAttribute('aria-expanded', 'false');
        }
    }
    async function loadProjectModelGroupOptions() {
        try {
            const resp = await fetch('/admin/model-groups');
            if (!resp.ok) return;
            const groups = await resp.json();
            projectModelGroups = groups
                .filter(group => group.enabled !== false)
                .map(group => group.name)
                .filter(Boolean)
                .sort();
        } catch (e) {
            projectModelGroups = [];
        }
        renderProjectModelChips();
    }
    document.addEventListener('click', (event) => {
        const field = document.querySelector('.project-model-group-field');
        if (field && !field.contains(event.target)) {
            document.getElementById('project-model-options').classList.add('hidden');
            document.getElementById('project-model-search').setAttribute('aria-expanded', 'false');
        }
    });
    async function createProject() {
        const name = document.getElementById('project-name').value.trim();
        if (!name) { showModal('Project name required', 'Enter a project name.', true); return; }
        const cap = document.getElementById('project-cost-day').value;
        const body = {
            display_name: name,
            allowed_model_groups: selectedProjectModelGroups,
            privacy_profile: document.getElementById('project-privacy').value,
            allow_paid_fallback: document.getElementById('project-paid').checked
        };
        if (cap) body.max_cost_per_day_usd = Number(cap);
        const r = await fetch('/admin/projects', {method:'POST', headers:{'Content-Type':'application/json'}, body:JSON.stringify(body)});
        const data = await r.json().catch(() => ({}));
        if (!r.ok) { showModal('Project create failed', data, true); return; }
        location.reload();
    }
    let issuedProjectApiKey = '';
    function showProjectApiKeyModal(apiKey) {
        issuedProjectApiKey = apiKey;
        const titleEl = document.getElementById('global-modal-title');
        const msgEl = document.getElementById('global-modal-message');
        const actionsEl = document.getElementById('global-modal-actions');
        const contentEl = document.getElementById('global-modal-content');
        titleEl.innerText = 'Project API key';
        titleEl.className = 'text-lg font-bold mb-3 text-emerald-400';
        contentEl.classList.add('project-key-modal-content');
        msgEl.className = 'text-sm text-slate-300 mb-6';
        msgEl.innerHTML = `
            <p class="project-key-warning">Store this key now. It will not be shown again.</p>
            <div class="project-key-secret" role="group" aria-label="Issued project API key">
                <code id="issued-project-key" class="project-key-value">${escapeProjectHtml(apiKey)}</code>
                <button type="button" class="project-key-copy-btn" id="project-key-copy-btn" onclick="copyIssuedProjectKey()" aria-label="Copy project API key" title="Copy project API key">
                    Copy
                </button>
            </div>
        `;
        actionsEl.innerHTML = `
            <button class="btn" style="background:#334155;" onclick="hideModal()">Close</button>
        `;
        const modal = document.getElementById('global-modal');
        modal.classList.remove('hidden');
        void modal.offsetWidth;
        modal.classList.remove('opacity-0');
        contentEl.classList.remove('scale-95');
    }
    async function copyIssuedProjectKey() {
        const button = document.getElementById('project-key-copy-btn');
        try {
            if (navigator.clipboard && window.isSecureContext) {
                await navigator.clipboard.writeText(issuedProjectApiKey);
            } else {
                const textarea = document.createElement('textarea');
                textarea.value = issuedProjectApiKey;
                textarea.setAttribute('readonly', '');
                textarea.style.position = 'fixed';
                textarea.style.opacity = '0';
                document.body.appendChild(textarea);
                textarea.select();
                document.execCommand('copy');
                textarea.remove();
            }
            button.innerHTML = 'Copied';
            button.setAttribute('aria-label', 'Project API key copied');
            button.setAttribute('title', 'Copied');
            button.classList.add('project-key-copy-success');
        } catch (e) {
            button.innerHTML = 'Retry';
            button.setAttribute('aria-label', 'Copy project API key failed');
            button.setAttribute('title', 'Copy failed');
        }
    }
    async function issueKey(projectId) {
        const label = prompt('Key label');
        if (!label) return;
        const r = await fetch(`/admin/projects/${projectId}/keys`, {method:'POST', headers:{'Content-Type':'application/json'}, body:JSON.stringify({label})});
        const data = await r.json().catch(() => ({}));
        if (!r.ok) { showModal('Key issue failed', data, true); return; }
        if (!data.api_key) { showModal('Key issue failed', 'The server did not return an API key.', true); return; }
        showProjectApiKeyModal(data.api_key);
    }
    function issueKeyFromButton(button) {
        issueKey(encodeURIComponent(button.dataset.projectId || ''));
    }
    function projectUsageNumber(value) {
        return Number(value || 0).toLocaleString();
    }
    function projectUsageMoney(value) {
        return new Intl.NumberFormat('en-US', {style:'currency', currency:'USD', minimumFractionDigits:2, maximumFractionDigits:4}).format(Number(value || 0));
    }
    function projectUsageRow(row) {
        const status = row.status || 'unknown';
        const statusClass = status === 'success' ? 'text-emerald-400' : (row.http_status === 429 ? 'text-yellow-400' : 'text-red-400');
        const requestId = escapeProjectHtml(row.request_id || '-');
        const input = Number(row.input_tokens || 0);
        const output = Number(row.output_tokens || 0);
        return `<tr>
            <td><div class="font-mono text-[10px] text-cyan-300">${requestId}</div><div class="text-[10px] text-slate-500 mt-1">${escapeProjectHtml(row.received_at || '-')}</div></td>
            <td class="font-mono text-xs">${escapeProjectHtml(row.endpoint_kind || '-')}</td>
            <td class="font-mono text-xs">${escapeProjectHtml(row.requested_model || '-')}</td>
            <td><div class="font-mono text-xs">${escapeProjectHtml(row.selected_provider_id || '-')}</div><div class="font-mono text-[10px] text-slate-500 mt-1">${escapeProjectHtml(row.selected_model_id || '-')}</div></td>
            <td class="${statusClass} text-xs font-bold uppercase">${escapeProjectHtml(status)}</td>
            <td class="font-mono text-[10px] text-slate-400">${escapeProjectHtml(row.api_key_prefix || '-')}</td>
            <td class="font-mono text-xs">${projectUsageNumber(input + output)}<div class="text-[10px] text-slate-500 mt-1">${projectUsageNumber(input)} in / ${projectUsageNumber(output)} out</div></td>
            <td class="font-mono text-xs">${projectUsageMoney(row.estimated_cost_usd)}</td>
        </tr>`;
    }
    function hideProjectUsage() {
        document.getElementById('project-usage-panel').classList.add('hidden');
    }
    async function loadProjectUsageFromButton(button) {
        const projectId = button.dataset.projectId;
        const projectName = button.dataset.projectName || projectId;
        const panel = document.getElementById('project-usage-panel');
        const rows = document.getElementById('project-usage-rows');
        panel.classList.remove('hidden');
        document.getElementById('project-usage-title').innerText = `${projectName} · ${projectId}`;
        document.getElementById('project-usage-csv').href = `/admin/projects/${encodeURIComponent(projectId)}/export.csv`;
        document.getElementById('project-usage-diagnostics').href = `/admin/projects/${encodeURIComponent(projectId)}/diagnostics/bundle`;
        rows.innerHTML = '<tr><td colspan="8" class="px-6 py-4 text-center text-slate-500">Loading project usage...</td></tr>';
        try {
            const r = await fetch(`/admin/projects/${encodeURIComponent(projectId)}/usage`);
            const data = await r.json();
            if (!r.ok) throw new Error(data.error?.message || 'Project usage failed');
            const today = data.today || {};
            document.getElementById('project-usage-requests').innerText = projectUsageNumber(today.requests);
            document.getElementById('project-usage-input').innerText = projectUsageNumber(today.input_tokens);
            document.getElementById('project-usage-output').innerText = projectUsageNumber(today.output_tokens);
            document.getElementById('project-usage-cost').innerText = projectUsageMoney(today.estimated_cost_usd);
            const recent = data.recent || [];
            rows.innerHTML = recent.map(projectUsageRow).join('') || '<tr><td colspan="8" class="px-6 py-4 text-center text-slate-500">No attributed requests for this project yet</td></tr>';
            panel.scrollIntoView({behavior:'smooth', block:'start'});
        } catch (e) {
            rows.innerHTML = `<tr><td colspan="8" class="px-6 py-4 text-center text-red-400">${escapeProjectHtml(e.message || 'Project usage failed')}</td></tr>`;
        }
    }
    loadProjectModelGroupOptions();
    </script>"#;
    render_shell("Projects", "projects", &content, scripts, state)
}

/// Render the health view.
pub async fn render_health(state: &AppState) -> String {
    let mut rows = String::new();
    for provider in state.config().providers.iter().filter(|p| p.enabled) {
        if !state.health_states.contains_key(&provider.id) {
            rows.push_str(&format!(
                "<tr><td>{}</td><td>Awaiting probe</td><td>N/A</td></tr>",
                escape_html(&provider.id)
            ));
        }
    }
    for entry in state.health_states.iter() {
        let pid = escape_html(entry.key());
        let hs = entry.value();
        rows.push_str(&format!(r#"<tr><td class="font-bold">{}</td><td class="text-cyan-400 text-sm">{:?}</td><td class="font-mono">{}</td></tr>"#, pid, hs.state, hs.recent_successes + hs.recent_failures));
    }
    if rows.is_empty() {
        rows.push_str(r#"<tr><td colspan="3">No provider health observations yet.</td></tr>"#);
    }
    let content = format!(
        r#"
        <div class="glass-card overflow-hidden">
            <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02]"><h3 class="font-bold">Provider Health States</h3></div>
            <div class="p-0 overflow-x-auto">
                <table class="w-full text-left"><thead class="text-slate-500 border-b border-white/5 bg-white/[0.01]"><tr><th>Provider</th><th>State</th><th>Recent requests</th></tr></thead><tbody class="divide-y divide-white/5">{}</tbody></table>
            </div>
        </div>"#,
        rows
    );
    render_shell("Health", "health", &content, "", state)
}

/// Render the observability and incident workflow view.
pub async fn render_observability(state: &AppState) -> String {
    let summary = crate::observability::get_observability_summary(state, "24h").await;
    let traces = crate::observability::get_request_traces(state, 20).await;
    let incidents = crate::observability::get_incidents(state, 20).await;

    let trace_rows = traces
        .get("traces")
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .map(|trace| {
                    let request_id = escape_html(
                        trace
                            .get("request_id")
                            .and_then(|value| value.as_str())
                            .unwrap_or("?"),
                    );
                    let status = escape_html(
                        trace
                            .get("status")
                            .and_then(|value| value.as_str())
                            .unwrap_or("unknown"),
                    );
                    let model = escape_html(
                        trace
                            .get("requested_model")
                            .and_then(|value| value.as_str())
                            .unwrap_or("?"),
                    );
                    let provider = escape_html(
                        trace
                            .get("selected_provider_id")
                            .and_then(|value| value.as_str())
                            .unwrap_or("-"),
                    );
                    let latency = trace
                        .get("latency_ms")
                        .and_then(|value| value.as_i64())
                        .unwrap_or(0);
                    let status_class = if status == "success" {
                        "text-emerald-400"
                    } else if trace.get("http_status").and_then(|value| value.as_i64()) == Some(429)
                    {
                        "text-yellow-400"
                    } else {
                        "text-red-400"
                    };
                    format!(
                        r#"<tr><td class="font-mono text-xs text-cyan-400">{}</td><td class="font-mono text-xs">{}</td><td>{}</td><td>{}</td><td class="{} font-bold text-xs uppercase">{}</td><td class="font-mono">{}ms</td><td><button class="btn text-xs" type="button" aria-haspopup="dialog" data-request-id="{}" onclick="loadTraceFromButton(this)">Open</button></td></tr>"#,
                        request_id, model, provider, trace["endpoint_kind"], status_class, status, latency, request_id
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .filter(|rows| !rows.is_empty())
        .unwrap_or_else(|| {
            r#"<tr><td colspan="7" class="px-6 py-4 text-center text-slate-500">No request traces yet</td></tr>"#
                .to_string()
        });

    let incident_rows = incidents
        .get("incidents")
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .map(|incident| {
                    let severity = incident
                        .get("severity")
                        .and_then(|value| value.as_str())
                        .unwrap_or("info");
                    let severity_class = match severity {
                        "critical" => "text-red-400 bg-red-500/10",
                        "warning" => "text-yellow-400 bg-yellow-500/10",
                        _ => "text-cyan-300 bg-cyan-500/10",
                    };
                    let title = escape_html(
                        incident
                            .get("title")
                            .and_then(|value| value.as_str())
                            .unwrap_or("incident"),
                    );
                    let kind = escape_html(
                        incident
                            .get("kind")
                            .and_then(|value| value.as_str())
                            .unwrap_or("event"),
                    );
                    let recorded_at = escape_html(
                        incident
                            .get("recorded_at")
                            .and_then(|value| value.as_str())
                            .unwrap_or("-"),
                    );
                    format!(
                        r#"<tr><td class="font-mono text-xs">{}</td><td><span class="px-2 py-0.5 rounded text-[10px] uppercase {}">{}</span></td><td class="text-xs text-slate-400">{}</td><td class="font-bold">{}</td></tr>"#,
                        recorded_at, severity_class, severity, kind, title
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .filter(|rows| !rows.is_empty())
        .unwrap_or_else(|| {
            r#"<tr><td colspan="4" class="px-6 py-4 text-center text-slate-500">No incidents recorded</td></tr>"#
                .to_string()
        });

    let request_count = summary
        .get("request_count")
        .and_then(|value| value.as_i64())
        .unwrap_or(0);
    let success_rate = summary
        .get("success_rate")
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0)
        * 100.0;
    let rate_limit_rate = summary
        .get("rate_limit_rate")
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0)
        * 100.0;
    let fallback_count = summary
        .get("fallback_count")
        .and_then(|value| value.as_i64())
        .unwrap_or(0);
    let total_tokens = summary
        .get("total_tokens")
        .and_then(|value| value.as_i64())
        .unwrap_or(0);
    let estimated_cost = summary
        .get("estimated_cost_usd")
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0);

    let content = format!(
        r#"
        <div class="flex items-center justify-between gap-4 mb-2">
            <div class="text-xs font-bold text-slate-500 uppercase tracking-widest">Incident Console</div>
            <div class="flex gap-2">
                <select aria-label="Reporting period" id="observability-period" class="bg-white/5 border border-white/10 rounded px-3 py-2 text-sm" onchange="refreshObservability()">
                    <option value="24h">24H</option>
                    <option value="7d">7D</option>
                    <option value="30d">30D</option>
                </select>
                <button class="btn" onclick="downloadDiagnosticBundle()">Export Bundle</button>
            </div>
        </div>
        <div class="metrics grid grid-cols-1 md:grid-cols-2 lg:grid-cols-6 gap-4">
            <div class="glass-card p-5"><div class="text-xs font-bold text-slate-500 uppercase">Requests</div><div id="obs-requests" class="text-3xl font-bold mt-2">{}</div></div>
            <div class="glass-card p-5"><div class="text-xs font-bold text-slate-500 uppercase">Success</div><div id="obs-success" class="text-3xl font-bold mt-2 text-emerald-400">{:.1}%</div></div>
            <div class="glass-card p-5"><div class="text-xs font-bold text-slate-500 uppercase">429 Rate</div><div id="obs-rate-limit" class="text-3xl font-bold mt-2 text-yellow-400">{:.1}%</div></div>
            <div class="glass-card p-5"><div class="text-xs font-bold text-slate-500 uppercase">Fallbacks</div><div id="obs-fallbacks" class="text-3xl font-bold mt-2">{}</div></div>
            <div class="glass-card p-5"><div class="text-xs font-bold text-slate-500 uppercase">Tokens</div><div id="obs-tokens" class="text-3xl font-bold mt-2">{}</div></div>
            <div class="glass-card p-5"><div class="text-xs font-bold text-slate-500 uppercase">Cost</div><div id="obs-cost" class="text-3xl font-bold mt-2">{}</div></div>
        </div>
        <div class="grid grid-cols-1 xl:grid-cols-2 gap-6">
            <div class="glass-card overflow-hidden">
                <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02]"><h3 class="font-bold">Request Traces</h3></div>
                <div class="overflow-x-auto">
                    <table class="w-full text-left"><thead class="text-slate-500 border-b border-white/5 bg-white/[0.01]"><tr><th>Request</th><th>Model</th><th>Provider</th><th>Endpoint</th><th>Status</th><th>Latency</th><th>Trace</th></tr></thead><tbody id="trace-rows" class="divide-y divide-white/5">{}</tbody></table>
                </div>
            </div>
            <div class="glass-card overflow-hidden">
                <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02]"><h3 class="font-bold">Incident Feed</h3></div>
                <div class="overflow-x-auto">
                    <table class="w-full text-left"><thead class="text-slate-500 border-b border-white/5 bg-white/[0.01]"><tr><th>Time</th><th>Severity</th><th>Kind</th><th>Event</th></tr></thead><tbody id="incident-rows" class="divide-y divide-white/5">{}</tbody></table>
                </div>
            </div>
        </div>
        <div id="trace-drawer-backdrop" class="trace-drawer-backdrop" onclick="closeTraceDrawer()" aria-hidden="true"></div>
        <aside id="trace-drawer" class="trace-drawer" role="dialog" aria-modal="true" aria-labelledby="trace-drawer-heading" aria-hidden="true">
            <div class="trace-drawer-header">
                <div class="min-w-0">
                    <div class="text-[10px] font-bold text-slate-500 uppercase tracking-widest">Request Trace</div>
                    <h3 id="trace-drawer-heading" class="font-bold mt-1">Trace Timeline</h3>
                    <span id="trace-title" class="trace-drawer-request">Select a request</span>
                </div>
                <button id="trace-drawer-close" class="trace-drawer-close" type="button" onclick="closeTraceDrawer()" aria-label="Close trace drawer">×</button>
            </div>
            <pre id="trace-detail" class="trace-drawer-content" aria-live="polite"></pre>
        </aside>"#,
        format_number(request_count),
        success_rate,
        rate_limit_rate,
        format_number(fallback_count),
        format_number(total_tokens),
        format_currency(estimated_cost),
        trace_rows,
        incident_rows
    );

    let scripts = r#"<script>
    function htmlEscape(value) {
        return String(value ?? '').replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
    }
    function money(value) {
        return new Intl.NumberFormat('en-US', {style:'currency', currency:'USD', minimumFractionDigits:2, maximumFractionDigits:4}).format(Number(value || 0));
    }
    function traceRow(trace) {
        const status = trace.status || 'unknown';
        const cls = status === 'success' ? 'text-emerald-400' : (trace.http_status === 429 ? 'text-yellow-400' : 'text-red-400');
        const id = htmlEscape(trace.request_id);
        return `<tr><td class="font-mono text-xs text-cyan-400">${id}</td><td class="font-mono text-xs">${htmlEscape(trace.requested_model)}</td><td>${htmlEscape(trace.selected_provider_id || '-')}</td><td>${htmlEscape(trace.endpoint_kind)}</td><td class="${cls} font-bold text-xs uppercase">${htmlEscape(status)}</td><td class="font-mono">${trace.latency_ms || 0}ms</td><td><button class="btn text-xs" type="button" aria-haspopup="dialog" data-request-id="${id}" onclick="loadTraceFromButton(this)">Open</button></td></tr>`;
    }
    function incidentRow(incident) {
        const severity = incident.severity || 'info';
        const cls = severity === 'critical' ? 'text-red-400 bg-red-500/10' : (severity === 'warning' ? 'text-yellow-400 bg-yellow-500/10' : 'text-cyan-300 bg-cyan-500/10');
        return `<tr><td class="font-mono text-xs">${htmlEscape(incident.recorded_at || '-')}</td><td><span class="px-2 py-0.5 rounded text-[10px] uppercase ${cls}">${htmlEscape(severity)}</span></td><td class="text-xs text-slate-400">${htmlEscape(incident.kind)}</td><td class="font-bold">${htmlEscape(incident.title)}</td></tr>`;
    }
    async function refreshObservability() {
        const period = document.getElementById('observability-period').value;
        const [summary, traces, incidents] = await Promise.all([
            fetch(`/admin/observability/summary?period=${period}`).then(r => r.json()),
            fetch('/admin/request-traces?limit=20').then(r => r.json()),
            fetch('/admin/incidents?limit=20').then(r => r.json())
        ]);
        document.getElementById('obs-requests').innerText = Number(summary.request_count || 0).toLocaleString();
        document.getElementById('obs-success').innerText = ((summary.success_rate || 0) * 100).toFixed(1) + '%';
        document.getElementById('obs-rate-limit').innerText = ((summary.rate_limit_rate || 0) * 100).toFixed(1) + '%';
        document.getElementById('obs-fallbacks').innerText = Number(summary.fallback_count || 0).toLocaleString();
        document.getElementById('obs-tokens').innerText = Number(summary.total_tokens || 0).toLocaleString();
        document.getElementById('obs-cost').innerText = money(summary.estimated_cost_usd);
        document.getElementById('trace-rows').innerHTML = (traces.traces || []).map(traceRow).join('') || '<tr><td colspan="7" class="px-6 py-4 text-center text-slate-500">No request traces yet</td></tr>';
        document.getElementById('incident-rows').innerHTML = (incidents.incidents || []).map(incidentRow).join('') || '<tr><td colspan="4" class="px-6 py-4 text-center text-slate-500">No incidents recorded</td></tr>';
    }
    let traceDrawerTrigger = null;
    function openTraceDrawer(requestId) {
        const drawer = document.getElementById('trace-drawer');
        const backdrop = document.getElementById('trace-drawer-backdrop');
        document.getElementById('trace-title').innerText = requestId;
        document.getElementById('trace-detail').innerText = 'Loading trace…';
        drawer.classList.add('open');
        drawer.setAttribute('aria-hidden', 'false');
        backdrop.classList.add('open');
        document.body.classList.add('trace-drawer-open');
        document.getElementById('trace-drawer-close').focus();
    }
    function closeTraceDrawer() {
        const drawer = document.getElementById('trace-drawer');
        const backdrop = document.getElementById('trace-drawer-backdrop');
        drawer.classList.remove('open');
        drawer.setAttribute('aria-hidden', 'true');
        backdrop.classList.remove('open');
        document.body.classList.remove('trace-drawer-open');
        if (traceDrawerTrigger) traceDrawerTrigger.focus();
        traceDrawerTrigger = null;
    }
    async function loadTrace(requestId) {
        openTraceDrawer(requestId);
        try {
            const response = await fetch('/admin/request-traces/' + encodeURIComponent(requestId));
            if (!response.ok) throw new Error(`HTTP ${response.status}`);
            const detail = await response.json();
            document.getElementById('trace-detail').innerText = JSON.stringify(detail, null, 2);
        } catch (error) {
            document.getElementById('trace-detail').innerText = `Unable to load trace (${error.message}).`;
        }
    }
    function loadTraceFromButton(button) {
        traceDrawerTrigger = button;
        loadTrace(button.dataset.requestId || '');
    }
    document.addEventListener('keydown', event => {
        if (event.key === 'Escape' && document.getElementById('trace-drawer').classList.contains('open')) closeTraceDrawer();
    });
    async function downloadDiagnosticBundle() {
        const bundle = await fetch('/admin/diagnostics/bundle').then(r => r.json());
        const blob = new Blob([JSON.stringify(bundle, null, 2)], {type:'application/json'});
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `tokenscavenger-diagnostics-${new Date().toISOString().replace(/[:.]/g, '-')}.json`;
        a.click();
        URL.revokeObjectURL(url);
    }
    setInterval(refreshObservability, 30000);
    </script>"#;
    render_shell("Observability", "observability", &content, scripts, state)
}

/// Render the logs view.
pub async fn render_logs(state: &AppState) -> String {
    let content = r#"
        <div class="glass-card overflow-hidden flex flex-col h-[calc(100vh-12rem)]">
            <div class="toolbar"><h3>System Log Stream</h3><input type="search" id="log-filter" aria-label="Filter logs" placeholder="Filter live logs"><button class="btn" id="pause-log">Pause</button></div>
            <div id="logs" aria-live="polite" class="flex-1 p-4 bg-[#010409] font-mono text-[10px] leading-relaxed overflow-y-auto text-slate-400">
            </div>
        </div>"#;
    let scripts = r#"<script>
      const es=new EventSource('/admin/logs/stream');
      const logs=document.getElementById('logs');
      const filter=document.getElementById('log-filter');
      const pause=document.getElementById('pause-log');
      const entries=[];
      let paused=false;
      function renderLogs(){
          const query=filter.value.toLowerCase();
          logs.textContent=entries.filter(line=>line.toLowerCase().includes(query)).join('\n') || (query ? 'No matching events.' : 'Waiting for events…');
          logs.scrollTop=logs.scrollHeight;
      }
      filter.oninput=renderLogs;
      pause.onclick=()=>{
          paused=!paused;
          pause.textContent=paused?'Resume':'Pause';
          if(!paused) renderLogs();
      };
      es.onmessage=e=>{
          entries.push(e.data);
          if(entries.length>300)entries.shift();
          if(!paused)renderLogs();
      };
      renderLogs();
    </script>"#;
    render_shell("Logs", "logs", content, scripts, state)
}

/// Render the configuration view.
pub async fn render_config(state: &AppState) -> String {
    let snapshots = sqlx::query_as::<_, (i64, String, String)>("SELECT id, created_at, source FROM config_snapshots ORDER BY id DESC LIMIT 20")
        .fetch_all(&state.db).await.unwrap_or_default().into_iter()
        .map(|(id, created_at, source)| format!(r#"<tr><td class="font-mono text-cyan-400">{}</td><td class="text-sm">{}</td><td class="text-sm">{}</td><td><button class="btn" style="background:#334155;" onclick="rollback({})">Rollback</button></td></tr>"#, id, escape_html(&created_at), escape_html(&source), id))
        .collect::<Vec<_>>().join("\n");

    let models = crate::discovery::merge::get_all_models(state).await;
    let models_json = serde_json::to_string(&models)
        .unwrap_or("{}".into())
        .replace('<', r"\u003c");
    let content = format!(
        r#"
        <div class="grid gap-6">
            <div class="glass-card p-6">
                <h3 class="font-bold mb-4 text-emerald-400">Model Group Editor</h3>
                <div class="flex flex-col gap-4">
                    <div class="flex gap-4">
                        <input id="model-group-name" placeholder="group name (e.g. 'fast-chat')" aria-label="Model group name" class="w-1/3">
                        <div class="flex-1 relative">
                            <div id="target-tags" class="flex flex-wrap gap-2 p-2 min-h-[42px] bg-black/20 border border-white/10 rounded items-center">
                                <select id="target-mode" aria-label="Target selection mode" class="bg-black/30 border border-white/10 rounded px-2 py-1 text-xs text-slate-300 focus:ring-1 focus:ring-cyan-500">
                                    <option value="any">Any provider</option>
                                    <option value="provider">Specific provider</option>
                                </select>
                                <input id="target-search" placeholder="Search and add models..." class="flex-1 bg-transparent border-0 p-0 focus:ring-0 text-sm min-w-[150px]">
                            </div>
                            <div id="target-dropdown" class="absolute left-0 right-0 top-full mt-1 dropdown-opaque border border-white/10 rounded-md shadow-xl z-50 max-h-60 overflow-y-auto hidden">
                                <!-- Dropdown items -->
                            </div>
                        </div>
                        <button id="save-model-group-btn" class="btn h-[42px] flex items-center justify-center min-w-[150px]" onclick="saveModelGroup()">
                            <span class="btn-text">Save Group</span>
                        </button>
                        <button id="cancel-edit-btn" class="btn h-[42px] hidden" style="background:#334155;" onclick="cancelEdit()">Cancel</button>
                    </div>
                    <p class="text-[10px] text-slate-500">Model groups map one public model name to ordered targets. Use Any provider for portable model IDs, or Specific provider to pin a target to one upstream.</p>
                </div>
            </div>

            <!-- Model Group Management List -->
            <div class="glass-card overflow-hidden">
                <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02] flex items-center justify-between">
                    <h3 class="font-bold text-sm">Configured Model Groups</h3>
                </div>
                <div class="p-0 overflow-x-auto">
                    <table class="w-full text-left">
                        <thead class="text-slate-500 border-b border-white/5 bg-white/[0.01]">
                            <tr><th>Group Name</th><th>Target Models</th><th class="text-right px-6">Actions</th></tr>
                        </thead>
                        <tbody id="model-group-list-body" class="divide-y divide-white/5">
                            <tr><td colspan="3" class="text-center text-slate-500 py-8">Loading model groups...</td></tr>
                        </tbody>
                    </table>
                </div>
            </div>
            <details class="advanced"><summary>Advanced configuration</summary>
            <div class="glass-card overflow-hidden flex flex-col">
                <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02] flex items-center justify-between">
                    <h3 class="font-bold">Raw JSON Configuration</h3>
                    <button class="btn" onclick="saveConfig()">Deploy Configuration</button>
                </div>
                <div class="p-4 bg-black/50">
                    <textarea aria-label="Raw configuration" id="raw-config" class="w-full h-[400px] font-mono text-[10px] p-4 bg-transparent border-0 text-cyan-400 focus:ring-0" spellcheck="false">Loading...</textarea>
                </div>
            </div>
            </details>
            <div class="glass-card overflow-hidden">
                <div class="px-6 py-4 border-b border-white/5 bg-white/[0.02]"><h3 class="font-bold">Configuration Rollback</h3></div>
                <div class="p-0 overflow-x-auto">
                    <table class="w-full text-left"><thead class="text-slate-500 border-b border-white/5 bg-white/[0.01]"><tr><th>ID</th><th>Created</th><th>Source</th><th>Action</th></tr></thead><tbody class="divide-y divide-white/5">{}</tbody></table>
                </div>
            </div>
        </div>"#,
        snapshots
    );

    let scripts = format!(
        r#"<script>
    const modelsPayload = {};
    const allModels = modelsPayload.models || [];
    let selectedModels = [];

    const searchInput = document.getElementById('target-search');
    const targetMode = document.getElementById('target-mode');
    const dropdown = document.getElementById('target-dropdown');
    const tagsContainer = document.getElementById('target-tags');

    function normalizeTarget(target) {{
        if (typeof target === 'string') return {{ provider_id: null, model_id: target }};
        return {{
            provider_id: target.provider_id || target.provider || null,
            model_id: target.model_id || target.model || target.upstream_model_id || ''
        }};
    }}

    function targetKey(target) {{
        const t = normalizeTarget(target);
        return `${{t.provider_id || '*'}}::${{t.model_id}}`;
    }}

    function targetLabel(target) {{
        const t = normalizeTarget(target);
        return t.provider_id ? `${{t.provider_id}} / ${{t.model_id}}` : `Any / ${{t.model_id}}`;
    }}

    function targetPayload(target) {{
        const t = normalizeTarget(target);
        return t.provider_id ? {{ provider: t.provider_id, model: t.model_id }} : t.model_id;
    }}

    function encodeTarget(target) {{
        return encodedArgument(JSON.stringify(targetPayload(target)));
    }}

    function decodeTarget(encoded) {{
        return normalizeTarget(JSON.parse(decodeURIComponent(encoded)));
    }}

    function renderTags() {{
        const existingTags = tagsContainer.querySelectorAll('.model-tag');
        existingTags.forEach(t => t.remove());
        selectedModels.forEach(m => {{
            const target = normalizeTarget(m);
            const tag = document.createElement('span');
            tag.className = target.provider_id
                ? 'model-tag px-2 py-1 bg-emerald-500/10 text-emerald-300 text-xs rounded border border-emerald-500/20 flex items-center gap-2'
                : 'model-tag px-2 py-1 bg-cyan-500/10 text-cyan-400 text-xs rounded border border-cyan-500/20 flex items-center gap-2';
            const remove = document.createElement('button');
            remove.type='button';
            remove.textContent='×';
            remove.setAttribute('aria-label','Remove '+targetLabel(target));
            remove.onclick=()=>removeModel(targetKey(target));
            tag.append(targetLabel(target),remove);
            tagsContainer.insertBefore(tag, targetMode);
        }});
    }}

    function removeModel(key) {{
        selectedModels = selectedModels.filter(x => targetKey(x) !== key);
        renderTags();
    }}

    function addModel(encodedTarget) {{
        const target = decodeTarget(encodedTarget);
        if (!target.model_id) return;
        if (!selectedModels.some(m => targetKey(m) === targetKey(target))) {{
            selectedModels.push(target);
            renderTags();
        }}
        searchInput.value = '';
        dropdown.classList.add('hidden');
    }}

    function cancelEdit() {{
        document.getElementById('model-group-name').value = '';
        document.getElementById('model-group-name').disabled = false;
        selectedModels = [];
        targetMode.value = 'any';
        renderTags();
        document.getElementById('save-model-group-btn').querySelector('.btn-text').innerText = 'Save Group';
        document.getElementById('cancel-edit-btn').classList.add('hidden');
    }}

    function editModelGroup(name, encodedTargets) {{
        document.getElementById('model-group-name').value = name;
        document.getElementById('model-group-name').disabled = true;
        selectedModels = JSON.parse(decodeURIComponent(encodedTargets)).map(normalizeTarget).filter(t => t.model_id);
        renderTags();
        document.getElementById('save-model-group-btn').querySelector('.btn-text').innerText = 'Update Group';
        document.getElementById('cancel-edit-btn').classList.remove('hidden');
        document.getElementById('model-group-name').scrollIntoView({{ behavior: 'smooth' }});
    }}

    searchInput.onfocus = () => showDropdown(searchInput.value);
    searchInput.oninput = (e) => showDropdown(e.target.value);
    targetMode.onchange = () => showDropdown(searchInput.value);
    
    document.addEventListener('click', (e) => {{
        if (!tagsContainer.contains(e.target) && !dropdown.contains(e.target)) {{
            dropdown.classList.add('hidden');
        }}
    }});

    function showDropdown(query) {{
        const q = query.toLowerCase();
        const mode = targetMode.value;
        let candidates = allModels.filter(m =>
            (m.upstream_model_id.toLowerCase().includes(q) || m.provider_id.toLowerCase().includes(q))
        );
        if (mode === 'any') {{
            const seen = new Set();
            candidates = candidates.filter(m => {{
                if (seen.has(m.upstream_model_id)) return false;
                seen.add(m.upstream_model_id);
                return !selectedModels.some(target => targetKey(target) === targetKey({{ model_id: m.upstream_model_id }}));
            }});
        }} else {{
            candidates = candidates.filter(m =>
                !selectedModels.some(target => targetKey(target) === targetKey({{ provider_id: m.provider_id, model_id: m.upstream_model_id }}))
            );
        }}
        const filtered = candidates.slice(0, 50);

        if (filtered.length === 0) {{
            dropdown.classList.add('hidden');
            return;
        }}

        dropdown.innerHTML = filtered.map(m => {{
            const target = mode === 'any'
                ? {{ model_id: m.upstream_model_id }}
                : {{ provider_id: m.provider_id, model_id: m.upstream_model_id }};
            return `
            <div class="px-4 py-2 hover:bg-white/5 cursor-pointer flex justify-between items-center gap-4 group" onclick="addModel('${{encodeTarget(target)}}')">
                <span class="text-sm text-slate-200 font-mono truncate">${{htmlText(m.upstream_model_id)}}</span>
                <span class="text-[10px] text-slate-500 group-hover:text-cyan-400 shrink-0">${{mode === 'any' ? 'Any provider' : m.provider_id}}</span>
            </div>
        `}}).join('');
        dropdown.classList.remove('hidden');
    }}

    async function loadModelGroups() {{
        const body = document.getElementById('model-group-list-body');
        try {{
            const resp = await fetch('/admin/model-groups');
            if (!resp.ok) throw new Error('Failed to load');
            const modelGroups = await resp.json();
            
            if (modelGroups.length === 0) {{
                body.innerHTML = '<tr><td colspan="3" class="text-center text-slate-500 py-8">No model groups configured.</td></tr>';
                return;
            }}

            body.innerHTML = modelGroups.map(group => {{
                const targets = Array.isArray(group.target) ? group.target : [group.target];
                const encodedTargets = encodedArgument(JSON.stringify(targets));
                return `
                <tr>
                    <td class="px-6 py-4 font-mono text-cyan-400">${{htmlText(group.name)}}</td>
                    <td class="px-6 py-4">
                        <div class="flex flex-wrap gap-1">
                            ${{targets.map(t => {{
                                const target = normalizeTarget(t);
                                const classes = target.provider_id ? 'text-emerald-300 border-emerald-500/20' : 'text-cyan-300 border-cyan-500/20';
                                return `<span class="text-[10px] bg-white/5 px-2 py-0.5 rounded border ${{classes}} font-mono">${{htmlText(targetLabel(target))}}</span>`;
                            }}).join('')}}
                        </div>
                    </td>
                    <td class="px-6 py-4 text-right">
                        <div class="flex justify-end gap-2">
                            <button onclick="editModelGroup(decodeURIComponent('${{encodedArgument(group.name)}}'), '${{encodedTargets}}')" class="p-2 text-emerald-400 hover:bg-emerald-400/10 rounded transition-colors" title="Edit">
                                Edit
                            </button>
                            <button onclick="deleteModelGroup(decodeURIComponent('${{encodedArgument(group.name)}}'))" class="p-2 text-red-400 hover:bg-red-400/10 rounded transition-colors" title="Delete">
                                Delete
                            </button>
                        </div>
                    </td>
                </tr>
            `}}).join('');
        }} catch (e) {{
            body.innerHTML = '<tr><td colspan="3" class="text-center text-red-400 py-8">Error loading model groups.</td></tr>';
        }}
    }}

    async function deleteModelGroup(name) {{
        showConfirm('Delete Model Group', `Are you sure you want to delete model group "${{name}}"? This action cannot be undone.`, async () => {{
            try {{
                const resp = await fetch(`/admin/model-groups/${{encodeURIComponent(name)}}`, {{ method: 'DELETE' }});
                if (resp.ok) {{
                    loadModelGroups();
                }} else {{
                    showModal('Error', 'Failed to delete model group', true);
                }}
            }} catch (e) {{
                console.error(e);
            }}
        }});
    }}

    async function saveModelGroup() {{ 
        const name=document.getElementById('model-group-name').value.trim(); 
        const btn = document.getElementById('save-model-group-btn');
        if (!name || selectedModels.length === 0) return showModal('Error', 'Model group name and at least one target model are required', true); 
        
        btn.classList.add('btn-loading');
        try {{
            const r = await fetch('/admin/config', {{
                method:'PUT', 
                headers:{{'Content-Type':'application/json'}}, 
                body:JSON.stringify({{
                    model_groups:[{{
                        name, 
                        target: selectedModels.length === 1 ? targetPayload(selectedModels[0]) : selectedModels.map(targetPayload), 
                        enabled:true
                    }}]
                }})
            }}); 
            
            if (r.ok) {{ 
                cancelEdit();
                loadModelGroups();
                showModal('Success', 'Model group saved successfully', false); 
            }} else {{
                showModal('Error', 'Failed to save model group', true); 
            }}
        }} catch (e) {{
            showModal('Error', 'Network error', true);
        }} finally {{
            btn.classList.remove('btn-loading');
        }}
    }}
    async function rollback(snapshot_id) {{ const r = await fetch('/admin/config/rollback', {{method:'POST', headers:{{'Content-Type':'application/json'}}, body:JSON.stringify({{snapshot_id}})}}); if (r.ok) location.reload(); else showModal('Error', 'Rollback failed', true); }}
    async function saveConfig() {{ try {{ const cfg = JSON.parse(document.getElementById('raw-config').value); const r = await fetch('/admin/config', {{method:'PUT', headers:{{'Content-Type':'application/json'}}, body:JSON.stringify(cfg)}}); if (r.ok) {{ showModal('Success', 'Configuration deployed successfully', false); setTimeout(()=>location.reload(), 1500); }} else {{ const err = await r.json(); showModal('Validation Error', err, true); }} }} catch(e) {{ showModal('Parse Error', 'Invalid JSON', true); }} }}
    
    // Load initial data
    loadModelGroups();
    fetch('/admin/config').then(r=>r.json()).then(d => {{
        document.getElementById('raw-config').value = JSON.stringify(d, null, 2);
    }}).catch(() => {{
        document.getElementById('raw-config').value = "Failed to load config.";
    }});
    </script>"#,
        models_json
    );
    render_config_html(&content, &scripts, state)
}

fn render_config_html(content: &str, scripts: &str, state: &AppState) -> String {
    render_shell("Config", "config", content, scripts, state)
}

pub async fn render_audit(state: &AppState) -> String {
    let data = crate::db::models::get_audit_entries(state).await;
    let mut rows = String::new();
    for entry in data["entries"].as_array().into_iter().flatten() {
        let field = |key: &str| escape_html(entry[key].as_str().unwrap_or("N/A"));
        rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            field("created_at"),
            field("actor"),
            field("action"),
            field("target_type")
        ));
    }
    let content = format!(
        r#"<section class="glass-card"><div class="toolbar"><h3>Recent changes</h3><input id="audit-search" type="search" aria-label="Filter recent changes" placeholder="Filter last 100 changes"></div>
    <div class="overflow-x-auto"><table class="w-full"><thead><tr><th>Time</th><th>Actor</th><th>Action</th><th>Target</th></tr></thead><tbody>{rows}</tbody></table></div>
    <p id="audit-empty" class="p-6" hidden>No matching changes.</p></section>"#
    );
    let scripts = r#"<script>
    const search=document.getElementById('audit-search');
    function filterAudit(){
        let count=0;
        for(const row of document.querySelectorAll('tbody tr')){
            row.hidden=!row.textContent.toLowerCase().includes(search.value.trim().toLowerCase());
            if(!row.hidden) count++;
        }
        document.getElementById('audit-empty').hidden=count>0;
    }
    search.oninput=filterAudit;
    filterAudit();
    </script>"#;
    render_shell("Audit", "audit", &content, scripts, state)
}

/// Render the interactive Chat Tester page.
pub async fn render_chat(state: &AppState) -> String {
    let models = crate::discovery::merge::get_all_models(state).await;
    let light_models: Vec<serde_json::Value> = models
        .get("models")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .map(|m| {
                    serde_json::json!({
                        "provider_id": m.get("provider_id"),
                        "upstream_model_id": m.get("upstream_model_id"),
                        "public_model_id": m.get("public_model_id"),
                        "enabled": m.get("enabled"),
                        "supports_chat": m.get("supports_chat"),
                        "free_tier": m.get("free_tier"),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let models_json = serde_json::to_string(&serde_json::json!({ "models": light_models }))
        .unwrap_or("{}".into())
        .replace('<', r"\u003c");

    let content = r#"
    <div class="chat-layout flex gap-6 h-[calc(100vh-10rem)]">

      <!-- Sidebar: settings -->
      <div class="w-72 shrink-0 flex flex-col gap-4">
        <div class="glass-card p-5 flex flex-col gap-4">
          <h2 class="font-bold text-sm text-slate-300 uppercase tracking-wider">Model</h2>
          <div>
            <label for="chatProvider" class="text-[10px] font-bold text-slate-500 uppercase tracking-wider block mb-1">Provider</label>
            <select id="chatProvider" class="w-full" onchange="onProviderChange()"><option value="">Auto (Router decides)</option></select>
          </div>
          <div class="chat-model-field relative">
            <label for="chatModelTrigger" class="text-[10px] font-bold text-slate-500 uppercase tracking-wider block mb-1">Model</label>
            <select id="chatModel" class="sr-only" tabindex="-1" aria-hidden="true" onchange="syncChatModelDisplay()"><option value="">Default</option></select>
            <div class="chat-select-control">
              <button type="button" id="chatModelTrigger" class="project-combobox chat-select-trigger w-full" role="combobox" aria-haspopup="listbox" aria-controls="chatModelDropdown" aria-expanded="false" onclick="toggleChatModelDropdown()">
                <span id="chatModelLabel" class="chat-select-label">Default</span>
              </button>
              <button type="button" id="chatModelClear" class="chat-select-clear hidden" aria-label="Clear model selection" onclick="clearChatModel(event)">&times;</button>
              <span class="chat-select-caret" aria-hidden="true">&#9662;</span>
            </div>
            <div id="chatModelDropdown" class="project-combobox-options chat-select-dropdown hidden">
              <div class="chat-select-search-wrap">
                <input id="chatModelSearch" type="text" class="chat-select-search" placeholder="Search models..." autocomplete="off" aria-label="Search models" oninput="filterChatModels()" onkeydown="handleChatModelKeydown(event)">
              </div>
              <div id="chatModelOptions" role="listbox" class="chat-select-list"></div>
            </div>
          </div>
        </div>

        <div class="glass-card p-5 flex flex-col gap-4">
          <h2 class="font-bold text-sm text-slate-300 uppercase tracking-wider">Parameters</h2>
          <div>
            <label for="temperature" class="text-[10px] font-bold text-slate-500 uppercase tracking-wider block mb-1">Temperature <span id="tempVal" class="text-white">0.7</span></label>
            <input type="range" id="temperature" min="0" max="2" step="0.05" value="0.7" class="w-full accent-[#D35400]" oninput="document.getElementById('tempVal').innerText=this.value">
          </div>
          <div>
            <label for="maxTokens" class="text-[10px] font-bold text-slate-500 uppercase tracking-wider block mb-1">Max Tokens</label>
            <input type="number" id="maxTokens" value="1024" min="1" max="32768" class="w-full">
          </div>
          <div>
            <label for="useStream" class="text-[10px] font-bold text-slate-500 uppercase tracking-wider block mb-1">Stream</label>
            <label class="flex items-center gap-2 cursor-pointer">
              <input type="checkbox" id="useStream" checked class="accent-[#D35400]">
              <span class="text-sm text-slate-400">Enable streaming</span>
            </label>
          </div>
        </div>

        <div class="glass-card p-5 flex flex-col gap-3">
          <h2 class="font-bold text-sm text-slate-300 uppercase tracking-wider">System Prompt</h2>
          <textarea id="systemPrompt" class="w-full h-28 text-xs resize-none" placeholder="You are a helpful assistant..."></textarea>
        </div>

        <div class="glass-card p-4">
          <div class="text-[10px] font-bold text-slate-500 uppercase tracking-wider mb-2">Last Response</div>
          <div id="tokenInfo" class="text-xs text-slate-400 space-y-1">
            <div class="flex justify-between"><span>Input tokens</span><span id="ti" class="text-white font-mono">—</span></div>
            <div class="flex justify-between"><span>Output tokens</span><span id="to" class="text-white font-mono">—</span></div>
            <div class="flex justify-between"><span>Provider used</span><span id="tp" class="text-cyan-400 font-mono text-[10px]">—</span></div>
            <div class="flex justify-between"><span>Model used</span><span id="tm" class="text-cyan-400 font-mono text-[10px]">—</span></div>
            <div class="flex justify-between"><span>Latency</span><span id="tl" class="text-white font-mono">—</span></div>
          </div>
        </div>
      </div>

      <!-- Main: conversation -->
      <div class="flex-1 flex flex-col glass-card overflow-hidden">
        <!-- Header toolbar -->
        <div class="px-6 py-3 border-b border-white/5 bg-white/[0.02] flex items-center justify-between shrink-0">
          <span class="text-sm font-bold text-slate-300">Conversation</span>
          <div class="flex gap-2">
            <button class="btn" style="background:#334155;" onclick="clearChat()"><i class="fas fa-trash-alt mr-1"></i>Clear</button>
          </div>
        </div>

        <!-- Messages -->
        <div id="chatMessages" class="flex-1 overflow-y-auto p-6 space-y-4">
          <div class="flex items-start gap-3" id="welcomeMsg">
            <div class="w-7 h-7 rounded-full bg-[#D35400]/20 flex items-center justify-center shrink-0 mt-0.5">
              AI
            </div>
            <div class="glass-card p-4 max-w-prose">
              <p class="text-sm text-slate-300">Select a model and send a test message. Messages are sent directly through <code class="text-cyan-400">/v1/chat/completions</code>.</p>
            </div>
          </div>
        </div>

        <!-- Input bar -->
        <div class="px-6 py-4 border-t border-white/5 bg-white/[0.02] shrink-0">
          <div class="flex gap-3 items-end">
            <textarea id="chatInput" rows="2" class="flex-1 resize-none text-sm" placeholder="Type a message… (Ctrl+Enter to send)" onkeydown="handleKey(event)"></textarea>
            <button id="sendBtn" class="btn h-12 px-6" onclick="sendMessage()">
              <i class="fas fa-paper-plane mr-1"></i>Send
            </button>
          </div>
          <div id="statusBar" class="mt-2 text-[10px] text-slate-500 min-h-[1rem]"></div>
        </div>
      </div>
    </div>"#.to_string();

    let scripts = format!(
        r#"<script>
    const modelsPayload = {};
    const allModels = modelsPayload.models || [];

    // Populate provider dropdown
    const providerSel = document.getElementById('chatProvider');
    const modelSel = document.getElementById('chatModel');
    const modelTrigger = document.getElementById('chatModelTrigger');
    const modelLabel = document.getElementById('chatModelLabel');
    const modelClear = document.getElementById('chatModelClear');
    const modelDropdown = document.getElementById('chatModelDropdown');
    const modelSearch = document.getElementById('chatModelSearch');
    const modelOptionsEl = document.getElementById('chatModelOptions');
    let chatModelOpen = false;
    let highlightedChatModelIndex = -1;
    let visibleChatModelOptions = [];

    const providers = [...new Set(allModels.map(m => m.provider_id).filter(Boolean))].sort();
    providers.forEach(p => {{
        const opt = document.createElement('option');
        opt.value = p; opt.text = p;
        providerSel.appendChild(opt);
    }});

    function escChatHtml(value) {{
        return String(value ?? '').replace(/[&<>"']/g, ch => ({{'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}}[ch]));
    }}

    function modelsForCurrentSelection() {{
        const prov = providerSel.value;
        return allModels
            .filter(m =>
                m.enabled !== false &&
                m.supports_chat !== false &&
                (!prov || m.provider_id === prov)
            )
            .sort((a, b) => (a.upstream_model_id || '').localeCompare(b.upstream_model_id || ''));
    }}

    function chatModelOptionList() {{
        const query = (modelSearch.value || '').trim().toLowerCase();
        const prov = providerSel.value;
        const filtered = modelsForCurrentSelection().filter(m => {{
            if (!query) return true;
            const id = (m.upstream_model_id || '').toLowerCase();
            const pub = (m.public_model_id || '').toLowerCase();
            const p = (m.provider_id || '').toLowerCase();
            return id.includes(query) || pub.includes(query) || p.includes(query);
        }});
        const list = [];
        if (!query) {{
            list.push({{ value: '', label: 'Default (first available)', provider: '' }});
        }}
        const seen = new Set();
        for (const m of filtered) {{
            const id = m.upstream_model_id || '';
            if (!id) continue;
            const dedupKey = prov ? id : `${{m.provider_id}}::${{id}}`;
            if (seen.has(dedupKey)) continue;
            seen.add(dedupKey);
            list.push({{ value: id, label: id, provider: prov ? '' : (m.provider_id || '') }});
        }}
        return list;
    }}

    function syncChatModelDisplay() {{
        const val = modelSel.value;
        modelLabel.textContent = val || 'Default';
        modelLabel.title = val || 'Default';
        modelClear.classList.toggle('hidden', !val);
        modelTrigger.classList.toggle('has-value', Boolean(val));
    }}

    function renderChatModelOptions() {{
        visibleChatModelOptions = chatModelOptionList();
        const current = modelSel.value;
        if (visibleChatModelOptions.length === 0) {{
            highlightedChatModelIndex = -1;
            modelOptionsEl.innerHTML = '<div class="chat-select-empty">No matching models</div>';
            return;
        }}
        if (highlightedChatModelIndex < 0 || highlightedChatModelIndex >= visibleChatModelOptions.length) {{
            const selectedIdx = visibleChatModelOptions.findIndex(o => o.value === current);
            highlightedChatModelIndex = selectedIdx >= 0 ? selectedIdx : 0;
        }}
        modelOptionsEl.innerHTML = visibleChatModelOptions.map((opt, idx) => {{
            const isSelected = opt.value === current;
            const isActive = idx === highlightedChatModelIndex;
            const providerBadge = opt.provider
                ? `<span class="chat-select-provider">${{escChatHtml(opt.provider)}}</span>`
                : '';
            return `<button type="button" class="project-combobox-option chat-select-option ${{isActive ? 'active' : ''}} ${{isSelected ? 'selected' : ''}}" role="option" aria-selected="${{isSelected}}" data-idx="${{idx}}" onmouseenter="highlightedChatModelIndex=${{idx}}" onclick="selectChatModel(${{idx}})"><span class="chat-select-option-name">${{escChatHtml(opt.label)}}</span>${{providerBadge}}</button>`;
        }}).join('');
        const activeBtn = modelOptionsEl.querySelector('.project-combobox-option.active');
        if (activeBtn) activeBtn.scrollIntoView({{ block: 'nearest' }});
    }}

    function openChatModelDropdown() {{
        chatModelOpen = true;
        modelSearch.value = '';
        highlightedChatModelIndex = -1;
        renderChatModelOptions();
        modelDropdown.classList.remove('hidden');
        modelTrigger.setAttribute('aria-expanded', 'true');
        requestAnimationFrame(() => modelSearch.focus());
    }}

    function closeChatModelDropdown() {{
        chatModelOpen = false;
        modelDropdown.classList.add('hidden');
        modelTrigger.setAttribute('aria-expanded', 'false');
    }}

    function toggleChatModelDropdown() {{
        if (chatModelOpen) closeChatModelDropdown();
        else openChatModelDropdown();
    }}

    function filterChatModels() {{
        highlightedChatModelIndex = 0;
        renderChatModelOptions();
    }}

    function selectChatModel(idx) {{
        const opt = visibleChatModelOptions[idx];
        if (!opt) return;
        if (opt.value && !Array.from(modelSel.options).some(o => o.value === opt.value)) {{
            const extra = document.createElement('option');
            extra.value = opt.value;
            extra.text = opt.value;
            modelSel.appendChild(extra);
        }}
        modelSel.value = opt.value;
        syncChatModelDisplay();
        closeChatModelDropdown();
        requestAnimationFrame(() => modelTrigger.focus());
    }}

    function clearChatModel(event) {{
        if (event) {{
            event.preventDefault();
            event.stopPropagation();
        }}
        modelSel.value = '';
        syncChatModelDisplay();
        if (chatModelOpen) renderChatModelOptions();
    }}

    function handleChatModelKeydown(event) {{
        if (event.key === 'ArrowDown') {{
            event.preventDefault();
            if (visibleChatModelOptions.length > 0) {{
                highlightedChatModelIndex = Math.min(visibleChatModelOptions.length - 1, highlightedChatModelIndex + 1);
                renderChatModelOptions();
            }}
        }} else if (event.key === 'ArrowUp') {{
            event.preventDefault();
            if (visibleChatModelOptions.length > 0) {{
                highlightedChatModelIndex = Math.max(0, highlightedChatModelIndex - 1);
                renderChatModelOptions();
            }}
        }} else if (event.key === 'Enter') {{
            if (highlightedChatModelIndex >= 0 && visibleChatModelOptions[highlightedChatModelIndex]) {{
                event.preventDefault();
                selectChatModel(highlightedChatModelIndex);
            }}
        }} else if (event.key === 'Escape') {{
            event.preventDefault();
            closeChatModelDropdown();
            modelTrigger.focus();
        }}
    }}

    document.addEventListener('click', (event) => {{
        const field = document.querySelector('.chat-model-field');
        if (chatModelOpen && field && !field.contains(event.target)) {{
            closeChatModelDropdown();
        }}
    }});

    function onProviderChange() {{
        const prev = modelSel.value;
        modelSel.innerHTML = '<option value="">Default</option>';
        const filtered = modelsForCurrentSelection();
        const seen = new Set();
        filtered.forEach(m => {{
            const id = m.upstream_model_id || '';
            if (!id || seen.has(id)) return;
            seen.add(id);
            const opt = document.createElement('option');
            opt.value = id; opt.text = id;
            modelSel.appendChild(opt);
        }});
        modelSel.value = seen.has(prev) ? prev : '';
        syncChatModelDisplay();
        if (chatModelOpen) renderChatModelOptions();
    }}

    function resolveSelectedModel() {{
        const explicit = modelSel.value;
        if (explicit) return explicit;
        const fallback = modelsForCurrentSelection()[0];
        return fallback?.upstream_model_id || fallback?.public_model_id || '';
    }}

    onProviderChange();

    let messages = []; // {{role, content}}
    let generating = false;

    function handleKey(e) {{
        if (e.ctrlKey && e.key === 'Enter') {{ e.preventDefault(); sendMessage(); }}
    }}

    function clearChat() {{
        messages = [];
        const el = document.getElementById('chatMessages');
        el.innerHTML = '';
        document.getElementById('welcomeMsg') && null;
        setStatus('');
    }}

    function setStatus(msg) {{
        document.getElementById('statusBar').innerText = msg;
    }}

    function appendBubble(role, content, id) {{
        const isUser = role === 'user';
        const container = document.getElementById('chatMessages');
        const wrap = document.createElement('div');
        wrap.className = `flex items-start gap-3 ${{isUser ? 'flex-row-reverse' : ''}}`;
        const avatar = document.createElement('div');
        avatar.className = `w-7 h-7 rounded-full flex items-center justify-center shrink-0 mt-0.5 ${{isUser ? 'bg-slate-700' : 'bg-[#D35400]/20'}}`;
        avatar.textContent = isUser ? 'You' : 'AI';
        const bubble = document.createElement('div');
        bubble.className = `glass-card p-4 max-w-prose text-sm ${{isUser ? 'bg-slate-800/60 text-white' : 'text-slate-200'}}`;
        if (id) bubble.id = id;
        bubble.style.whiteSpace = 'pre-wrap';
        bubble.innerText = content;
        wrap.appendChild(avatar);
        wrap.appendChild(bubble);
        container.appendChild(wrap);
        container.scrollTop = container.scrollHeight;
        return bubble;
    }}

    async function sendMessage() {{
        if (generating) return;
        const input = document.getElementById('chatInput');
        const userText = input.value.trim();
        if (!userText) return;

        const model = resolveSelectedModel();
        if (!model) {{
            setStatus('No enabled chat models are available for the current provider filter.');
            return;
        }}
        const systemPrompt = document.getElementById('systemPrompt').value.trim();
        const temperature = parseFloat(document.getElementById('temperature').value);
        const maxTokens = parseInt(document.getElementById('maxTokens').value, 10);
        const useStream = document.getElementById('useStream').checked;

        // Add to history and display
        messages.push({{ role: 'user', content: userText }});
        appendBubble('user', userText);
        input.value = '';

        const reqMessages = [
            ...(systemPrompt ? [{{ role: 'system', content: systemPrompt }}] : []),
            ...messages
        ];

        generating = true;
        document.getElementById('sendBtn').disabled = true;
        document.getElementById('sendBtn').innerHTML = '<i class="fas fa-spinner fa-spin mr-1"></i>Sending';
        setStatus('Sending request...');

        const t0 = Date.now();
        try {{
            const body = {{
                model,
                messages: reqMessages,
                temperature,
                max_tokens: maxTokens,
                stream: useStream
            }};

            if (useStream) {{
                const asstBubble = appendBubble('assistant', '', 'streaming-bubble');
                let fullText = '';
                let usageData = null;

                const resp = await fetch('/v1/chat/completions', {{
                    method: 'POST',
                    headers: {{ 'Content-Type': 'application/json' }},
                    body: JSON.stringify(body)
                }});

                if (!resp.ok) {{
                    const err = await resp.json().catch(() => ({{ message: resp.statusText }}));
                    asstBubble.innerText = `Error ${{resp.status}}: ${{err.error?.message || err.message || 'Unknown error'}}`;
                    asstBubble.style.color = '#ef4444';
                    messages.push({{ role: 'assistant', content: asstBubble.innerText }});
                    return;
                }}

                const reader = resp.body.getReader();
                const decoder = new TextDecoder();
                setStatus('Streaming...');

                while (true) {{
                    const {{ done, value }} = await reader.read();
                    if (done) break;
                    const chunk = decoder.decode(value, {{ stream: true }});
                    for (const line of chunk.split('\n')) {{
                        const trimmed = line.trim();
                        if (!trimmed.startsWith('data:')) continue;
                        const data = trimmed.slice(5).trim();
                        if (data === '[DONE]') break;
                        try {{
                            const parsed = JSON.parse(data);
                            const delta = parsed.choices?.[0]?.delta?.content || '';
                            fullText += delta;
                            asstBubble.innerText = fullText;
                            document.getElementById('chatMessages').scrollTop = document.getElementById('chatMessages').scrollHeight;
                            if (parsed.usage) usageData = parsed.usage;
                            if (parsed.model) document.getElementById('tm').innerText = parsed.model;
                            if (parsed.x_provider) document.getElementById('tp').innerText = parsed.x_provider;
                        }} catch {{}}
                    }}
                }}

                asstBubble.removeAttribute('id');
                messages.push({{ role: 'assistant', content: fullText }});
                if (usageData) {{
                    document.getElementById('ti').innerText = usageData.prompt_tokens ?? '—';
                    document.getElementById('to').innerText = usageData.completion_tokens ?? '—';
                }}

            }} else {{
                const resp = await fetch('/v1/chat/completions', {{
                    method: 'POST',
                    headers: {{ 'Content-Type': 'application/json' }},
                    body: JSON.stringify(body)
                }});
                const data = await resp.json();
                if (!resp.ok) {{
                    appendBubble('assistant', `Error ${{resp.status}}: ${{data.error?.message || 'Unknown error'}}`);
                    return;
                }}
                const text = data.choices?.[0]?.message?.content || '';
                appendBubble('assistant', text);
                messages.push({{ role: 'assistant', content: text }});
                if (data.usage) {{
                    document.getElementById('ti').innerText = data.usage.prompt_tokens ?? '—';
                    document.getElementById('to').innerText = data.usage.completion_tokens ?? '—';
                }}
                if (data.model) document.getElementById('tm').innerText = data.model;
            }}

            const latency = ((Date.now() - t0) / 1000).toFixed(2);
            document.getElementById('tl').innerText = latency + 's';
            setStatus(`Done in ${{latency}}s`);

        }} catch(err) {{
            appendBubble('assistant', 'Network error: ' + err.message);
            setStatus('Error: ' + err.message);
        }} finally {{
            generating = false;
            document.getElementById('sendBtn').disabled = false;
            document.getElementById('sendBtn').innerHTML = '<i class="fas fa-paper-plane mr-1"></i>Send';
        }}
    }}
    </script>"#,
        models_json
    );

    render_shell("Chat Tester", "chat", &content, &scripts, state)
}
