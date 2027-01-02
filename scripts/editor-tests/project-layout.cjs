// Exercise the packaged Raven extension through VS Code's public editor commands.
const fs = require('node:fs');
const path = require('node:path');
const vscode = require('vscode');

exports.run = async function () {
  const root = vscode.workspace.workspaceFolders[0].uri;
  const extension = vscode.extensions.getExtension('raven.raven-vscode');
  await extension.activate();
  const probes = path.basename(root.fsPath) === 'parcel-count' ? [
    ['src/Main.rvn', 'Required', /Required.*int/is],
    ['test/CartonTests.rvn', 'Required', /Required.*int/is],
    ['test/CartonTests.rvn', 'Equal', /Equal/],
    ['benchmark/CartonBenchmarks.rvn', 'Required', /Required.*int/is],
    ['benchmark/CartonBenchmarks.rvn', 'Benchmark', /Benchmark/],
  ] : [
    ['Quote/src/Main.rvn', 'Capacity', /Capacity.*int/is],
    ['Packing/src/Packing.rvn', 'Capacity', /Capacity.*int/is],
  ];
  const taskName = path.basename(root.fsPath) === 'parcel-count' ? 'Neo: Test' : 'Neo: Build solution';
  const tasks = await vscode.tasks.fetchTasks();
  const task = tasks.find(t => t.name === taskName);
  if (!task) throw new Error('Missing workspace task: ' + taskName);
  const completed = new Promise((resolve, reject) => {
    const timeout = setTimeout(() => { listener.dispose(); reject(new Error('Task timed out: ' + taskName)); }, 180000);
    const listener = vscode.tasks.onDidEndTaskProcess(event => {
      if (event.execution.task.name !== taskName) return;
      clearTimeout(timeout);
      listener.dispose();
      if (event.exitCode === 0) resolve();
      else reject(new Error(taskName + ' returned ' + event.exitCode));
    });
  });
  await vscode.tasks.executeTask(task);
  await completed;
  const results = [];
  for (const [file, token, signature] of probes) {
    const uri = vscode.Uri.joinPath(root, file);
    const doc = await vscode.workspace.openTextDocument(uri);
    await vscode.window.showTextDocument(doc);
    const offset = token === 'Benchmark' ? doc.getText().indexOf('[Benchmark]') + 1 : doc.getText().indexOf(token);
    if (offset < 0) throw new Error('Missing fixture token: ' + token);
    const position = doc.positionAt(offset + 1);
    const expected = token === 'Required' ? '/src/ParcelCount.rvn' :
      token === 'Capacity' ? '/Packing/src/Packing.rvn' : null;
    const dependency = file === 'Quote/src/Main.rvn';
    const targetMatches = uri => uri.endsWith(expected) || (dependency && uri.startsWith('raven-metadata:'));
    const deadline = Date.now() + 45000;
    let hover = '';
    let definitions = [];
    do {
      const hovers = await vscode.commands.executeCommand('vscode.executeHoverProvider', uri, position);
      hover = (hovers ?? []).flatMap(h => h.contents.map(c => c.value ?? c)).join('\n');
      const locations = await vscode.commands.executeCommand('vscode.executeDefinitionProvider', uri, position);
      definitions = (locations ?? []).map(l => (l.targetUri ?? l.uri).toString());
      if (signature.test(hover) && (!expected || definitions.some(targetMatches))) break;
      await new Promise(resolve => setTimeout(resolve, 400));
    } while (Date.now() < deadline);
    if (dependency && definitions.some(d => d.startsWith('raven-metadata:'))) {
      const declaration = await vscode.workspace.openTextDocument(vscode.Uri.parse(definitions.find(d => d.startsWith('raven-metadata:'))));
      if (!declaration.getText().includes('Capacity')) throw new Error('Definition did not open the library member');
    }
    const errors = vscode.languages.getDiagnostics(uri)
      .filter(d => d.severity === vscode.DiagnosticSeverity.Error).map(d => d.message);
    results.push({file, token, language: doc.languageId, hover, definitions, errors,
      resolved: signature.test(hover) && (!expected || definitions.some(targetMatches))});

  }
  fs.writeFileSync(process.env.NEOCLR_HOVER_RECEIPT, JSON.stringify({
    vscode: vscode.version, extension: extension.packageJSON.version, task: taskName, results
  }, null, 2));
  if (results.some(r => !r.resolved || r.errors.length)) {
    throw new Error('Editor resolution failed: ' + JSON.stringify(results.filter(r => !r.resolved || r.errors.length)));
  }
};
