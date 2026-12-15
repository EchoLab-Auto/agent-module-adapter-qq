"""Offline integration check: python smoke.py /path/to/panel/web/dist (requires Playwright Chromium)."""
from pathlib import Path
from urllib.parse import urlparse
import re
import sys
from playwright.sync_api import sync_playwright

panel = Path(sys.argv[1]).resolve()
entry = Path(__file__).parent.resolve() / 'dist/index.js'
markup = re.search(r'<script type="importmap">.*?</script>', (panel / 'index.html').read_text(), re.S)[0]


def intercept(route):
    path = urlparse(route.request.url).path
    if path == '/':
        return route.fulfill(body='<!doctype html>' + markup + '<main></main>', content_type='text/html')
    if path == '/ext.js':
        # Capture the extension declaration without exposing registry internals in the SDK.
        js = entry.read_text().replace('"@echo-agent/panel"', '"/capture.js"')
        return route.fulfill(body=js, content_type='text/javascript')
    if path == '/capture.js':
        return route.fulfill(body="""
          export * from '@echo-agent/panel';
          import { registerPanelExtension as register } from '@echo-agent/panel';
          export function registerPanelExtension(ext) { register(ext); window.declaration = ext; }
        """, content_type='text/javascript')
    if '/assets/' in path:
        file = (panel / 'assets' / path.split('/assets/', 1)[1]).resolve()
        if file.is_relative_to(panel) and file.is_file():
            return route.fulfill(path=file, content_type='text/javascript')
    route.abort()


with sync_playwright() as pw:
    browser = pw.chromium.launch()
    page = browser.new_page()
    page.route('**/*', intercept)
    page.goto('http://localhost/')
    page.evaluate('''async () => {
      const sdk = await import('@echo-agent/panel'), vue = await import('vue');
      const s = sdk.state, ctx = {teamId:'alix', sessionId:'s', core:'n'}, id = 'echo-agent.instance.qq';
      const actions = () => sdk.panelEntryActions(ctx).filter(x => x.extensionId === id);
      const row = (name, persona, platform='qq') => ({name, platform, persona, running:true, connected:true,
        ui:{version:1, panels:[{id:'login', title:'登录', nodes:[{type:'text', label:'账号', bind:'self_id'}]}]}});
      Object.assign(s, {activeRegion:'n', activeTeamId:'alix', teams:[{id:'alix', core:'n', available_modules:[]}],
        modules:[{id,kind:'instance'}], instances:[row('foreign','b'), row('other','alix','demo'), row('first','alix'), row('second','alix')]});
      const check = (ok, label) => { if (!ok) throw new Error(label); };
      check(!actions().length, 'unloaded');
      await import('/ext.js');
      check(actions().length === 1 && actions()[0].action.label === 'QQ', 'inject');
      const component = window.declaration.overlays.find(x => x.id === actions()[0].action.id).component;
      const app = vue.createApp(component, ctx);
      app.mount('main'); await vue.nextTick();
      const text = document.body.innerText;
      check(text.includes('登录') && !text.includes('foreign') && !text.includes('other') && text.includes('second'), 'ui: '+text);
      document.querySelectorAll('nav button')[1].click(); await vue.nextTick();
      check(document.querySelector('strong').innerText === 'second', 'switch');
      s.teams[0].available_modules = ['else']; check(!actions().length,'gating');
      s.teams[0].available_modules = []; s.modules = []; check(!actions().length, 'unmount');
      app.unmount();
    }''')
    browser.close()
    print('Production SDK + QQ overlay + schema + switching + permissions + removal OK')
