// L68KN for VS Code. Plain JavaScript, no build step, no dependencies.
'use strict';
const vscode = require('vscode');
const cp = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');
const LIB = require('./library.json');

const WORDS = ('bool byte sbyte word sword long fixed string const asset chipset if then else elseif end while do for ' +
  'repeat until break return function class struct extends include interrupt frame asm and or not true false self super').split(' ');
let output, diagnostics;
const cfg = (k) => vscode.workspace.getConfiguration('l68kn').get(k);

function compiler() {
  if (cfg('compilerPath')) return cfg('compilerPath');
  const exe = process.platform === 'win32' ? 'l68knc.exe' : 'l68knc';
  for (const f of vscode.workspace.workspaceFolders || []) {
    for (const d of ['compiler/target/release', 'dist']) {
      const p = path.join(f.uri.fsPath, d, exe);
      if (fs.existsSync(p)) return p;
    }
  }
  return exe;
}

/** Run the compiler; its error goes to the Problems panel. Resolves to true if there was none. */
function compile(doc, args) {
  return new Promise((done) => {
    cp.execFile(compiler(), args, { cwd: path.dirname(doc.fileName) }, (e, out, err) => {
      diagnostics.clear();
      if (out) output.append(out);
      if (!e) return done(true);
      const m = /^(.*):(\d+):(\d+): error: (.*)/m.exec(err);
      if (m) {
        const line = m[2] - 1, col = m[3] - 1;
        const file = path.resolve(path.dirname(doc.fileName), m[1]);
        const d = new vscode.Diagnostic(new vscode.Range(line, col, line, col + 1), m[4], vscode.DiagnosticSeverity.Error);
        const open = vscode.workspace.textDocuments.find((t) => path.relative(t.fileName, file) === '');
        const word = open && line < open.lineCount && open.getWordRangeAtPosition(new vscode.Position(line, col));
        if (word) d.range = word;
        diagnostics.set(vscode.Uri.file(file), [d]);
      } else {
        const text = e.code === 'ENOENT' ? 'l68knc was not found; set l68kn.compilerPath.' : err || e.message;
        output.appendLine(text);
        vscode.window.showErrorMessage('L68KN: ' + text.split('\n')[0]);
      }
      done(false);
    });
  });
}

async function source() {
  const ed = vscode.window.activeTextEditor;
  if (!ed || ed.document.languageId !== 'l68kn') return null;
  return (await ed.document.save()) ? ed.document : ed.document.isDirty ? null : ed.document;
}

async function build() {
  const doc = await source();
  if (doc && (await compile(doc, [doc.fileName]))) vscode.window.setStatusBarMessage('L68KN: built', 4000);
}

async function run(aga) {
  const doc = await source();
  if (!doc) return;
  const rom = cfg(aga ? 'kickstartAGA' : 'kickstartOCS');
  if (!rom) {
    const setting = aga ? 'l68kn.kickstartAGA' : 'l68kn.kickstartOCS';
    if (await vscode.window.showErrorMessage(`L68KN: set ${setting} to a Kickstart ROM file.`, 'Settings')) {
      vscode.commands.executeCommand('workbench.action.openSettings', setting);
    }
    return;
  }
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'l68kn-'));
  const name = path.basename(doc.fileName, '.l68kn').replace(/[^\w-]/g, '_').slice(0, 30);
  const adf = path.join(dir, name + '.adf');
  if (!(await compile(doc, [doc.fileName, '-o', path.join(dir, name), '--adf', adf]))) return;
  const conf = {
    use_gui: 'no', kickstart_rom_file: rom, floppy0: adf, nr_floppies: 1, floppy_speed: 800,
    cpu_model: aga ? 68020 : 68000, cpu_24bit_addressing: true, cpu_speed: 'real', cycle_exact: !aga,
    chipset: aga ? 'aga' : 'ocs', chipmem_size: aga ? 4 : 1, bogomem_size: aga ? 0 : 2, ntsc: false,
    gfx_width_windowed: 720, gfx_height_windowed: 568, gfx_resolution: 'hires', gfx_linemode: 'double',
    joyport0: 'mouse', joyport1: 'kbd2', sound_output: 'exact',
  };
  const file = path.join(dir, name + '.uae');
  fs.writeFileSync(file, Object.entries(conf).map(([k, v]) => `${k}=${v}\n`).join(''));
  const p = cp.spawn(cfg('emulatorPath'), ['-f', file], { detached: true, stdio: 'ignore' });
  p.on('error', (e) => vscode.window.showErrorMessage(`L68KN: cannot start the emulator (${e.message}); set l68kn.emulatorPath.`));
  p.unref();
}

function activate(ctx) {
  output = vscode.window.createOutputChannel('L68KN');
  diagnostics = vscode.languages.createDiagnosticCollection('l68kn');
  const check = (doc) => {
    if (doc.languageId === 'l68kn' && doc.uri.scheme === 'file' && cfg('checkOnSave')) compile(doc, ['--check', doc.fileName]);
  };
  const md = (n) => new vscode.MarkdownString().appendCodeblock(LIB.functions[n][0], 'l68kn').appendMarkdown(LIB.functions[n][1]);
  ctx.subscriptions.push(
    output, diagnostics,
    vscode.commands.registerCommand('l68kn.build', build),
    vscode.commands.registerCommand('l68kn.runAGA', () => run(true)),
    vscode.commands.registerCommand('l68kn.runOCS', () => run(false)),
    vscode.workspace.onDidSaveTextDocument(check),
    vscode.workspace.onDidOpenTextDocument(check),
    vscode.languages.registerHoverProvider('l68kn', {
      provideHover(doc, pos) {
        const r = doc.getWordRangeAtPosition(pos);
        const w = r && doc.getText(r);
        return w && Object.hasOwn(LIB.functions, w) ? new vscode.Hover(md(w), r) : null;
      },
    }),
    vscode.languages.registerCompletionItemProvider('l68kn', {
      provideCompletionItems(doc) {
        const K = vscode.CompletionItemKind;
        const items = Object.keys(LIB.functions).map((n) => {
          const i = new vscode.CompletionItem(n, K.Function);
          i.detail = LIB.functions[n][0];
          i.documentation = md(n);
          return i;
        });
        const seen = new Set([...Object.keys(LIB.functions), ...Object.keys(LIB.constants), ...WORDS]);
        for (const n of Object.keys(LIB.constants)) items.push(new vscode.CompletionItem(n, K.Constant));
        for (const n of WORDS) items.push(new vscode.CompletionItem(n, K.Keyword));
        for (const [n] of doc.getText().replace(/--.*/g, '').matchAll(/\b[A-Za-z_]\w{2,}\b/g)) {
          if (!seen.has(n)) items.push(new vscode.CompletionItem(n, K.Variable));
          seen.add(n);
        }
        return items;
      },
    }),
    vscode.languages.registerDocumentSymbolProvider('l68kn', {
      provideDocumentSymbols(doc) {
        const out = [];
        for (let n = 0; n < doc.lineCount; n++) {
          const l = doc.lineAt(n);
          const m = /^\s*(function|class|struct)\s+(\w+)/.exec(l.text);
          if (!m) continue;
          const kind = { function: vscode.SymbolKind.Function, class: vscode.SymbolKind.Class, struct: vscode.SymbolKind.Struct }[m[1]];
          out.push(new vscode.DocumentSymbol(m[2], '', kind, l.range, l.range));
        }
        return out;
      },
    }),
  );
  vscode.workspace.textDocuments.forEach(check);
}
module.exports = { activate, deactivate() {} };
