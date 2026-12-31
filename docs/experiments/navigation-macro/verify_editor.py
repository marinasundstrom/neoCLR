"""Exercise the same stdio LSP server used by VS Code, with bounded request waits."""
import json
import os
from pathlib import Path
import queue
import subprocess
import sys
import threading
import time

project = Path(__file__).resolve().parents[3] / 'samples/web/html'
server = Path(os.environ['NeoClrBundleRoot']).resolve() / 'sdk/tools/language-server/Raven.LanguageServer.dll'
messages = queue.Queue()
process = subprocess.Popen(['dotnet', server], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=sys.stderr, cwd=project)

def read():
    try:
        while True:
            headers = {}
            while (line := process.stdout.readline()) not in (b'\r\n', b'\n'):
                if not line:
                    raise EOFError('Language server ended its output stream')
                key, value = line.decode().split(':', 1)
                headers[key.lower()] = value.strip()
            messages.put(json.loads(process.stdout.read(int(headers['content-length']))))
    except Exception as error:
        messages.put(error)

threading.Thread(target=read, daemon=True).start()
sequence = 0
transcript = []
def send(method, params, request=False):
    global sequence
    message = {'jsonrpc': '2.0', 'method': method, 'params': params}
    if request:
        sequence += 1
        message['id'] = sequence
    data = json.dumps(message).encode()
    process.stdin.write(f'Content-Length: {len(data)}\r\n\r\n'.encode()+data)
    process.stdin.flush()
    transcript.append(message)
    return sequence

def receive(identifier):
    import time
    deadline = time.monotonic()+150
    while True:
        item = messages.get(timeout=max(0.01, deadline-time.monotonic()))
        if isinstance(item, Exception):
            raise item
        transcript.append(item)
        if item.get('id') == identifier and ('result' in item or 'error' in item):
            if 'error' in item:
                raise AssertionError(item['error'])
            return item['result']
        if time.monotonic() >= deadline:
            raise TimeoutError('Language-server response timed out')

try:
    initialized = receive(send('initialize', {'processId': None, 'rootUri': project.as_uri(), 'capabilities': {'textDocument':{'hover':{'contentFormat':['markdown']},'codeAction':{'dynamicRegistration':False,'codeActionLiteralSupport':{'codeActionKind':{'valueSet':['refactor.rewrite','quickfix']}}}}},
        'workspaceFolders': [{'uri': project.as_uri(), 'name': 'neoCLR demo'}]}, True))
    send('initialized', {})
    uri = (project / 'Main.rvn').as_uri()
    text=(project/'Main.rvn').read_text()
    send('textDocument/didOpen',{'textDocument':{'uri':uri,'languageId':'raven','version':1,'text':text}})
    sibling = project / 'PostList.rvn'
    send('textDocument/didOpen', {'textDocument': {
        'uri': sibling.as_uri(), 'languageId': 'raven', 'version': 1, 'text': sibling.read_text()
    }})
    lines=text.splitlines()
    line=next(i for i,s in enumerate(lines) if 'template! {' in s)
    col=lines[line].index('template!')
    def position(needle, after):
        num=next(i for i,s in enumerate(lines) if needle in s)
        return {'line':num,'character':lines[num].index(needle)+after}
    doc={'uri':uri}
    def request(method,params):
        return receive(send(method,dict(textDocument=doc,**params),True))
    # VS Code asks for file-wide hints while compiler diagnostics are still pending.
    scope = {'start': {'line': 0, 'character': 0},
             'end': {'line': len(lines)-1, 'character': len(lines[-1])}}
    request('textDocument/documentSymbol', {})
    request('textDocument/inlayHint', {'range': scope})
    request('textDocument/semanticTokens/full', {})
    macro_hover = request('textDocument/hover', {'position': position('template! {', 2)})
    assert 'template!' in macro_hover['contents']['value'], macro_hover

    def wait_for_semantic_diagnostics(version, missing=None):
        deadline = time.monotonic() + 90
        while time.monotonic() < deadline:
            for notification in transcript:
                if notification.get('method') != 'textDocument/publishDiagnostics':
                    continue
                batch = notification['params']
                if batch['uri'] != uri or batch.get('version') != version:
                    continue
                diagnostics = batch['diagnostics']
                # This known warning identifies the analyzer pass after syntax and binding.
                if not any(d.get('code') == 'RAV9037' for d in diagnostics):
                    continue
                errors = [d for d in diagnostics if d.get('severity') == 1]
                if missing and not errors:
                    continue
                if missing:
                    assert all(missing in d['message'] for d in errors), errors
                else:
                    assert not errors, errors
                return
            item = messages.get(timeout=max(0.01, deadline-time.monotonic()))
            if isinstance(item, Exception):
                raise item
            transcript.append(item)
        raise TimeoutError('No semantic diagnostics for version ' + str(version))

    action=request('textDocument/codeAction',{'range':{'start':{'line':line,'character':col},'end':{'line':line,'character':col+4}},'context':{'diagnostics':[],'only':['refactor.rewrite']}})
    assert "html.StartElement" in str(action), action
    for needle,delta in [('<ul>',2),('href={',2),('{post.Title}',len('{post.'))]:
        r=request('textDocument/completion',{'position':position(needle,delta),'context':{'triggerKind':1}})
        labels=[i['label'] for i in (r if isinstance(r,list) else r['items'])]
        assert {'<ul>':'ul','href={':'href','{post.Title}':'Title'}[needle] in labels, labels
    proj=request('raven/macroEmbeddedLanguageProjection',{'position':position('<li><a',2)})
    assert proj['languageId'] == 'html', proj

    legend = initialized['capabilities']['semanticTokensProvider']['legend']['tokenTypes']
    tag = position('<ul>', 1)
    data = request('textDocument/semanticTokens/full', {})['data']
    row = column = 0
    for offset in range(0, len(data), 5):
        row_delta, column_delta, length, kind, _ = data[offset:offset + 5]
        row += row_delta
        column = column_delta if row_delta else column + column_delta
        if row == tag['line'] and column <= tag['character'] < column + length:
            assert legend[kind] == 'keyword', legend[kind]
            break
    else:
        raise AssertionError('Missing semantic highlighting on the HTML tag')

    at = position('posts.Add(', 0)
    for version in (1, 2, 3):
        if version > 1:
            end = dict(at, character=at['character'] + (version == 3))
            space = ' ' if version == 2 else ''
            send('textDocument/didChange', {
                'textDocument': {'uri': uri, 'version': version},
                'contentChanges': [{'range': {'start': at, 'end': end}, 'text': space}]
            })
            line = lines[at['line']]
            lines[at['line']] = line[:at['character']] + space + line[end['character']:]
        for token, offset, expected in [('posts.Add(', 2, 'ArrayList<PostLink>'),
                                        ('{post.Title}', 8, 'Title: string'),
                                        ('for post in posts', 5, 'post: PostLink')]:
            hover = request('textDocument/hover', {'position': position(token, offset)})
            assert expected in hover['contents']['value'], hover
        hints = request('textDocument/inlayHint', {
            'range': {'start': position('<ul>', 0), 'end': position('</ul>', 5)}
        })
        assert [hint['label'] for hint in hints].count(': PostLink') == 1, hints
        wait_for_semantic_diagnostics(version)

    for version, before, after in [(4, 'posts', 'unknownPostList'), (5, 'unknownPostList', 'posts')]:
        start = position(before + '.Add(', 0)
        end = dict(start, character=start['character'] + len(before))
        send('textDocument/didChange', {
            'textDocument': {'uri': uri, 'version': version},
            'contentChanges': [{'range': {'start': start, 'end': end}, 'text': after}]
        })
        lines[start['line']] = lines[start['line']].replace(before + '.Add(', after + '.Add(', 1)
        wait_for_semantic_diagnostics(version, 'unknownPostList' if version == 4 else None)
    print('Field Notes macro expansion, editor bindings and incremental edits passed.')
finally:
    process.terminate()
    process.wait()
