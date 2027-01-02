// Runs in VS Code's extension host with a fresh profile and the packaged VSIX.
const assert = require('node:assert/strict');
const vscode = require('vscode');
const { realpathSync } = require('node:fs');

exports.run = async function () {
  const root = vscode.workspace.workspaceFolders[0].uri;
  const extension = vscode.extensions.getExtension('raven.raven-vscode');
  await extension.activate();
  const results = [];
  const main = 'src/Main.rvn';
  const registration = 'AddSingleton<QuoteViews>';
  const benchmark = 'benchmark/CountryMenuBenchmarks.rvn';
  const tomlOnly = process.env.NEOCLR_TOML_EDITOR_PROBE === '1';
  const test = 'test/GreetingTests.rvn';
  const probes = tomlOnly ? [
    { file: test, token: 'Message', signature: /Message.*string/is,
      source: 'src/Greeting.rvn', declaration: /func Message\(/ },
    { file: test, marker: '[Test]', token: 'Test', signature: /TestAttribute/,
      metadata: 'TestAttribute.txt' },
    { file: test, token: 'Equal', signature: /Equal/ },
    { file: main, token: 'WriteLine', signature: /WriteLine/ },
    { file: main, token: 'Message', signature: /Message.*string/is,
      source: 'src/Greeting.rvn', declaration: /func Message\(/ },
  ] : [
    { file: main, token: 'CreateBuilder', signature: /WebApplicationBuilder/ },
    { file: 'src/QuoteHandlers.rvn', token: 'IsShippingPriceUnit', signature: /MassUnit/ },
    { file: 'src/QuoteHandlers.rvn', token: 'Kilograms', signature: /MassUnit/ },
    { file: main, marker: registration, token: 'QuoteViews', signature: /class QuoteViews/,
      source: 'src/QuoteViews.rvn', declaration: /\bclass QuoteViews\b/ },
    { file: main, marker: registration, token: 'AddSingleton', signature: /func AddSingleton/,
      metadata: 'ServiceCollectionExtensions.txt' },
    { file: benchmark, marker: '[Benchmark]', token: 'Benchmark', signature: /BenchmarkAttribute/,
      metadata: 'BenchmarkAttribute.txt' },
    { file: benchmark, marker: '[Category', token: 'Category', signature: /CategoryAttribute/,
      metadata: 'CategoryAttribute.txt' },
    { file: benchmark, token: 'CountryMenuTemplate', signature: /class CountryMenuTemplate/,
      source: 'src/CountryMenu.rvn', declaration: /\bclass CountryMenuTemplate\b/ },
  ];
  for (const { file, token, marker = token, signature, source, declaration, metadata } of probes) {
    const uri = vscode.Uri.joinPath(root, file);
    const doc = await vscode.workspace.openTextDocument(uri);
    await vscode.window.showTextDocument(doc);
    const offset = doc.getText().indexOf(marker);
    assert.ok(offset >= 0 && marker.includes(token), marker);
    const position = doc.positionAt(offset + marker.indexOf(token) + 1);
    const deadline = Date.now() + 90000;
    let text, target;
    let destinations = [];
    do {
      const hovers = await vscode.commands.executeCommand('vscode.executeHoverProvider', uri, position);
      text = (hovers ?? []).flatMap(h => h.contents.map(c => c.value ?? c)).join('\n');
      if (text.includes(token) && signature.test(text)) {
        if (!source && !metadata) break;
        const links = await vscode.commands.executeCommand('vscode.executeDefinitionProvider', uri, position);
        destinations = (links ?? []).map(link => (link.targetUri ?? link.uri).toString());
        for (const link of links ?? []) {
          const dest = link.targetUri ?? link.uri;
          if (source && dest.scheme === 'file' &&
              realpathSync.native(dest.fsPath) === realpathSync.native(vscode.Uri.joinPath(root, source).fsPath)) {
            const line = (link.targetSelectionRange ?? link.range ?? link.targetRange).start.line;
            const targetDoc = await vscode.workspace.openTextDocument(dest);
            if (declaration.test(targetDoc.lineAt(line).text)) target = { source, line: line + 1, uri: dest.toString() };
          } else if (metadata && dest.scheme === 'raven-metadata' && dest.path.endsWith('/' + metadata)) {
            target = { metadata };
          }
        }
        if (target) break;
      }
      await new Promise(resolve => setTimeout(resolve, 300));
    } while (Date.now() < deadline);
    assert.ok(text.includes(token) && signature.test(text), `${file} ${token}: ${text}`);
    if (source || metadata) assert.ok(target, `${token}: missing definition in ${source ?? metadata}. Returned ${JSON.stringify(destinations)}`);
    results.push({ file, token, hover: text, target });
  }
  for (const file of tomlOnly ? [test, main] : [benchmark]) {
    const errors = vscode.languages.getDiagnostics(vscode.Uri.joinPath(root, file))
      .filter(d => d.severity === vscode.DiagnosticSeverity.Error).map(d => d.message);
    assert.deepEqual(errors, [], file);
  }
  require('node:fs').writeFileSync(process.env.NEOCLR_HOVER_RECEIPT, JSON.stringify(results, null, 2));
};
