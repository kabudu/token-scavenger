// Optional real-browser exercise driven by the Rust binary fixture.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const { TEST_BASE, TEST_KEY, TEST_ADMIN, TEST_CHROMIUM } = process.env;

async function run() {
    const browser = await chromium.launch({ executablePath: TEST_CHROMIUM });
    const page = await browser.newPage();
    page.setDefaultTimeout(12000);
    const capture = async name => {
        if (process.env.TEST_SCREENSHOTS) await page.screenshot({path:process.env.TEST_SCREENSHOTS+'/'+name+'.png'});
    };
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.route('**/*', route => route.request().url().startsWith(TEST_BASE + '/') ?
        route.continue() : route.abort());
    const click = name => page.getByRole('button', { name, exact:true }).click();
    const visible = text => page.getByText(text, {exact:false}).first().waitFor();
    async function chat(item, tokens) {
        const response = await page.request.post(TEST_BASE+'/v1/chat/completions', {
            headers:{Authorization:'Bearer '+TEST_KEY},
            data:{model:'stock-live',temperature:0,response_format:{type:'json_object'},messages:[
                {role:'system', content:'Extract item <img src=x onerror=alert(1)>'},
                {role:'user', content:'Stock\nItem: '+item}
            ]}
        });
        assert.equal(response.status(),200);
        const body = await response.json();
        assert.equal(body.usage.total_tokens,tokens);
        assert.equal(JSON.parse(body.choices[0].message.content).item,item);
    }
    try {
        await page.goto(TEST_BASE+'/ui/login');
        await capture('login-wide');
        await page.setViewportSize({width:390,height:844});
        await capture('login-small');
        await page.setViewportSize({width:1440,height:900});
        await page.locator('#api-key').fill('wrong-test-key');
        await click('Unlock Admin UI');
        await visible('Invalid API key');
        await page.locator('#api-key').fill(TEST_ADMIN);
        await click('Unlock Admin UI');
        await page.getByRole('link',{name:'Extraction',exact:true}).click();
        await visible('No sessions in progress');
        await page.waitForFunction(() => !document.querySelector('#start-learning').disabled);
        await capture('start');
        await click('Toggle sidebar');
        assert.equal(await page.locator('#admin-sidebar').isVisible(),false);
        await click('Toggle sidebar');
        await page.selectOption('#scope','browser');
        await page.selectOption('#group','stock-live');
        await click('Start learning');
        await visible('Training inputs · 0 / 3');
        await click('Cancel session');
        await visible('No sessions in progress');
        await page.selectOption('#scope','browser');
        await page.selectOption('#group','stock-live');
        await click('Start learning');
        await visible('Training inputs · 0 / 3');
        for (const value of ['chair','lamp','desk','book']) await chat(value,12);
        await visible('Model agreements · 1 / 5');
        await capture('monitor');
        assert.equal(await page.getByRole('button',{name:'Approve recipe'}).count(),0);
        await page.reload();
        await visible('Model agreements · 1 / 5');
        for (const value of ['pen','cup','bed','phone']) await chat(value,12);
        await click('Review recipe');
        await visible('Capture item (text)');
        assert.equal(await page.locator('#instruction img').count(),0);
        assert.match(await page.locator('#instruction').textContent(),/<img/);
        await page.waitForFunction(() => !document.querySelector('#approve').disabled);
        await capture('review');
        await page.setViewportSize({width:820,height:800});
        await click('Open navigation');
        await page.keyboard.press('Escape');
        assert.equal(await page.locator('#sidebar-toggle').getAttribute('aria-expanded'),'false');
        await capture('tablet');
        await page.setViewportSize({width:390,height:844});
        assert(await page.locator('#recipes').evaluate(el => el.scrollWidth <= el.clientWidth + 1));
        await page.locator('#approve').scrollIntoViewIfNeeded();
        await capture('mobile');
        await chat('shelf',12);
        await click('Approve recipe');
        await visible('Active ·');
        await page.reload();
        await visible('Active ·');
        await chat('mirror',0);
        await capture('active');
        await exerciseAdmin(page, capture);
        await exerciseControls(page, capture);
        await page.goto(TEST_BASE+"/ui/extraction");
        await page.route('**/admin/extraction/learning',route => route.fulfill({status:403,body:'{}'}));
        await page.reload();
        await visible('Sign in as an administrator');
        assert.equal(await page.locator('#start-learning').isDisabled(),true);
        await capture('error');
        assert.deepEqual(errors,[]);
    } catch (error) {
        console.error(page.url(),await page.locator('#recipe-error').allTextContents(),errors);
        throw error;
    } finally { await browser.close(); }
}
run().catch(error => {console.error(error);process.exitCode=1;});

async function exerciseAdmin(page, capture) {
    const pages = ['dashboard','providers','models','routing','extraction','usage','projects','chat','observability','health','logs','config','audit'];
    for (const name of pages) {
        await page.setViewportSize({width:1440,height:900});
        await page.goto(TEST_BASE+'/ui'+(name==='dashboard'?'':'/'+name));
        await page.locator('a[aria-current=page]').waitFor({state:'attached'});
        await page.waitForLoadState('load');
        await page.evaluate(() => new Promise(resolve => requestAnimationFrame(()=>requestAnimationFrame(resolve))));
        await capture(name+'-wide');
        await page.setViewportSize({width:390,height:844});
        await capture(name+'-small');
        const overflow = await page.locator('main').evaluate(el=>el.scrollWidth-el.clientWidth);
        assert(overflow<=1,name+' overflows by '+overflow+' pixels');
    }
    await page.goto(TEST_BASE+'/ui/extraction');
}

async function exerciseControls(page, capture) {
    const go = name => page.goto(TEST_BASE+'/ui'+(name ? '/'+name : ''));
    const click = name => page.getByRole('button',{name,exact:true}).first().click();
    const wait = selector => page.locator(selector).first().waitFor();
    const response = async (path,action) => {
        const [result] = await Promise.all([page.waitForResponse(r=>r.url().includes(path)),action()]);
        assert(result.ok(),path+' returned '+result.status());
    };
    await page.setViewportSize(process.env.TEST_MOBILE ? {width:390,height:844} : {width:1280,height:880});
    await go('');
    await response('analytics/metrics?period=7d',()=>click('7D'));
    await page.locator('#pricing-info-icon').click();
    await wait('#pricing-info-tooltip');
    await go('routing');
    await page.fill('#plan-model','stock-live');
    await response('route-plan?',()=>click('Explain'));
    await page.fill('#preview-message','Summarise my shopping list');
    await response('route-plan/preview',()=>click('Preview'));
    await go('logs');
    await click('Pause');
    await page.fill('#log-filter','unmatched-event-xyz');
    await wait('#logs:has-text("No matching")');
    await click('Resume');
    await go('audit');
    await page.fill('#audit-search','unmatched-event-xyz');
    await wait('#audit-empty');
    await page.fill('#audit-search','');
    await wait('tbody tr');
    await go('observability');
    await page.selectOption('#observability-period','7d');
    await response('/admin/request-traces/',()=>click('Open'));
    await wait('#trace-drawer.open');
    await page.locator('#trace-drawer').evaluate(el=>Promise.all(el.getAnimations().map(a=>a.finished)));
    await capture('trace');
    await page.keyboard.press('Escape');
    await page.waitForSelector('#trace-drawer.open',{state:'hidden'});
    await Promise.all([page.waitForEvent('download'),click('Export Bundle')]);
    await go('usage');
    await page.fill('#pricing-search','missing-model-xyz');
    await wait('#pricing-empty');
    await page.fill('#pricing-search','');
    await go('projects');
    await page.fill('#project-name','QA project');
    await page.fill('#project-model-search','stock-live');
    await page.locator('#project-model-options button').first().click();
    await response('/admin/projects',()=>click('Create Project'));
    const row=page.locator('tbody tr').filter({hasText:'QA project'}).first();
    await row.waitFor();
    await row.getByText('Usage',{exact:true}).click();
    await wait('#project-usage-panel');
    await page.locator('#project-usage-panel').scrollIntoViewIfNeeded();
    await capture('usage-panel');
    for (const id of ['csv','diagnostics']) {
        const url=await page.locator('#project-usage-'+id).getAttribute('href');
        const result=await page.request.get(TEST_BASE+url);
        assert(result.ok());
    }
    await page.locator('#project-usage-panel button').first().click();
    page.once('dialog',dialog=>dialog.accept('demo'));
    await row.getByText('Issue key').click();
    await wait('#issued-project-key');
    await page.locator('#project-key-copy-btn').click();
    await page.locator('#global-modal-actions button').first().click();
    await go('chat');
    await page.selectOption('#chatProvider','groq');
    await page.selectOption('#chatModel','openai/gpt-oss-20b');
    for (const stream of [false,true]) {
        await page.locator('#useStream').setChecked(stream);
        await page.fill('#chatInput','Quick test');
        await response('/v1/chat/completions',()=>click('Send'));
        await wait('#sendBtn:enabled');
        await click('Clear');
    }
    await go('models');
    await click('Next');
    await wait('#pageInfo:has-text("Page 2")');
    await click('Previous');
    await page.fill('#modelSearch','gpt-oss');
    await page.locator('#modelSearch').press('End');
    await page.selectOption('#providerFilter','groq');
    await wait('#modelsTableBody input');
    const priority=page.locator('#modelsTableBody input').first();
    await priority.fill('51');
    await response('/admin/config',()=>priority.press('Tab'));
    await page.waitForFunction(()=>document.querySelector('#modelsTableBody input')?.value==='51');
    for (const action of ['Disable','Enable']) {
        await response('/admin/config',()=>page.locator('#modelsTableBody button').filter({hasText:action}).first().click());
    }
    await go('config');
    await page.fill('#model-group-name','qa-group');
    await page.fill('#target-search','gpt-oss-20b');
    await page.locator('#target-dropdown > div').first().click();
    await click('Save Group');
    await wait('#global-modal-title:has-text("Success")');
    await page.locator('#global-modal-actions button').first().click();
    const saved=page.locator('#model-group-list-body tr').filter({hasText:'qa-group'});
    await saved.getByText('Edit').click();
    await page.locator('#cancel-edit-btn').click();
    await saved.getByText('Delete').click();
    await response('/admin/model-groups/qa-group',()=>click('Confirm'));
    await page.locator('summary').first().click();
    await page.fill('#raw-config','{');
    await click('Deploy Configuration');
    await wait('#global-modal:not(.hidden)');
    await go('providers');
    await page.locator('summary').first().click();
    await click('Add Provider');
    await wait('#global-modal:not(.hidden)');
    await page.locator('#global-modal-actions button').first().click();
    await response('/test',()=>click('Test'));
    await page.locator('#global-modal-actions button').first().click();
    const reloadWith = async (path,action) => {
        await Promise.all([page.waitForEvent('load'),response(path,action)]);
    };
    await reloadWith('/admin/providers/discovery/refresh',()=>click('Refresh Discovery'));
    for (const action of ['Disable','Enable']) await reloadWith('/admin/config',()=>click(action));
    await page.locator('summary').first().click();
    await page.selectOption('#new-provider-id','openrouter');
    await page.fill('#new-provider-key','fixture-only');
    await page.fill('#new-provider-base-url',process.env.TEST_UPSTREAM+'/v1');
    await reloadWith('/admin/config',()=>click('Add Provider'));
    await wait('td:has-text("openrouter")');
    await go('config');
    await page.locator('summary').first().click();
    await page.fill('#raw-config',JSON.stringify({routing:{free_first:true}}));
    await reloadWith('/admin/config',()=>click('Deploy Configuration'));
    await reloadWith('/admin/config/rollback',()=>click('Rollback'));
    await go('usage');
    await reloadWith('/admin/pricing/refresh',()=>click('Refresh Pricing'));
    await page.route('**/admin/update/check',route=>route.fulfill({json:{
        enabled:true,update_available:true,latest_version:'test',asset_name:'fixture'
    }}));
    await page.route('**/admin/update/apply',route=>route.fulfill({status:503,json:{error:'simulated failure'}}));
    await go('health');
    await click('Apply');
    await click('Cancel');
    await page.locator('#global-modal').waitFor({state:'hidden'});
    await click('Apply');
    await click('Confirm');
    await wait('#global-modal-title:has-text("Update failed")');
    await page.unroute('**/admin/update/check');
}
