// Runs in VS Code's extension host with a fresh profile and the packaged VSIX.
const assert = require('node:assert/strict');
const vscode = require('vscode');

exports.run = async function () {
  const root = vscode.workspace.workspaceFolders[0].uri;
  const extension = vscode.extensions.getExtension('raven.raven-vscode');
  await extension.activate();
  const results = [];
  for (const [file, token, signature] of [
    ['src/Main.rvn', 'CreateBuilder', /WebApplicationBuilder/],
    ['src/QuoteHandlers.rvn', 'IsShippingPriceUnit', /MassUnit/],
    ['src/QuoteHandlers.rvn', 'Kilograms', /MassUnit/],
  ]) {
    const uri = vscode.Uri.joinPath(root, file);
    const doc = await vscode.workspace.openTextDocument(uri);
    await vscode.window.showTextDocument(doc);
    const offset = doc.getText().indexOf(token);
    assert.ok(offset >= 0, token);
    const deadline = Date.now() + 90000;
    let text;
    do {
      const hovers = await vscode.commands.executeCommand('vscode.executeHoverProvider',
        uri, doc.positionAt(offset + 1));
      text = (hovers ?? []).flatMap(h => h.contents.map(c => c.value ?? c)).join('\n');
      if (text.includes(token) && signature.test(text)) break;
      await new Promise(resolve => setTimeout(resolve, 300));
    } while (Date.now() < deadline);
    assert.ok(text.includes(token) && signature.test(text), `${file} ${token}: ${text}`);
    results.push({ file, token, hover: text });
  }
  require('node:fs').writeFileSync(process.env.NEOCLR_HOVER_RECEIPT, JSON.stringify(results, null, 2));
};
