const assert = require('node:assert/strict');
const path = require('node:path');
const vscode = require('vscode');

async function waitFor(description, check) {
    for (let attempt = 0; attempt < 60; attempt++) {
        const value = await check();
        if (value) return value;
        await new Promise(resolve => setTimeout(resolve, 750));
    }
    throw new Error('Timed out waiting for ' + description);
}

function tokenTypeAt(tokens, legend, position) {
    let line = 0;
    let column = 0;
    for (let index = 0; index < tokens.data.length; index += 5) {
        const [deltaLine, deltaColumn, length, type] = tokens.data.slice(index, index + 4);
        line += deltaLine;
        column = deltaLine === 0 ? column + deltaColumn : deltaColumn;
        if (line === position.line && column === position.character && length === 6) {
            return legend.tokenTypes[type];
        }
    }
}

exports.run = async () => {
    await vscode.extensions.getExtension('raven.raven-vscode').activate();
    const folder = vscode.workspace.workspaceFolders[0].uri.fsPath;
    const doc = await vscode.workspace.openTextDocument(path.join(folder, 'Main.rvn'));
    await vscode.window.showTextDocument(doc);
    const original = doc.getText();
    const select = original.indexOf('SELECT');
    assert(select >= 0);

    async function replace(start, end, text) {
        const edit = new vscode.WorkspaceEdit();
        edit.replace(doc.uri, new vscode.Range(doc.positionAt(start), doc.positionAt(end)), text);
        assert(await vscode.workspace.applyEdit(edit));
    }

    async function expectCompletion(offset, label) {
        await waitFor(label + ' completion', async () => {
            const result = await vscode.commands.executeCommand(
                'vscode.executeCompletionItemProvider', doc.uri, doc.positionAt(offset));
            return result?.items.some(item => (item.label.label ?? item.label) === label);
        });
    }

    try {
        const legend = await waitFor('semantic token legend', () =>
            vscode.commands.executeCommand('vscode.provideDocumentSemanticTokensLegend', doc.uri));
        await waitFor('SELECT keyword highlighting', async () => {
            const tokens = await vscode.commands.executeCommand('vscode.provideDocumentSemanticTokens', doc.uri);
            return tokens && tokenTypeAt(tokens, legend, doc.positionAt(select)) === 'keyword';
        });

        await replace(select + 3, select + 6, '');
        await expectCompletion(select + 3, 'SELECT');
        await replace(0, doc.getText().length, original);

        const name = original.indexOf('person.name}', select) + 'person.'.length;
        await replace(name, name + 4, '');
        await expectCompletion(name, 'name');
        await replace(0, doc.getText().length, original);

        const alias = original.indexOf('AS id', select);
        await replace(alias, alias + 2, 'xx');
        await waitFor('SQL clause diagnostic at the edit', () =>
            vscode.languages.getDiagnostics(doc.uri).some(diagnostic =>
                diagnostic.message.includes('Expected AS') && doc.offsetAt(diagnostic.range.start) === alias));
        console.log('PostgreSQL keyword, SQL completion, Raven member completion and clause diagnostic passed.');
    } finally {
        if (doc.getText() !== original) await replace(0, doc.getText().length, original);
    }
};
