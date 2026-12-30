// Los editores de verdad que usan las páginas, cada uno con el mismo texto.
import { EditorState } from 'prosemirror-state';
import { EditorView } from 'prosemirror-view';
import { schema } from 'prosemirror-schema-basic';
import { history, undo } from 'prosemirror-history';
import { keymap } from 'prosemirror-keymap';
import { $createParagraphNode, $createTextNode, $getRoot, createEditor as lexical } from 'lexical';
import { registerRichText } from '@lexical/rich-text';
import { createEmptyHistoryState, registerHistory } from '@lexical/history';
import Quill from 'quill';
import React from 'react';
import { createRoot } from 'react-dom/client';
import { createEditor as slate, Editor, Node } from 'slate';
import { Editable, Slate, withReact } from 'slate-react';
import { withHistory } from 'slate-history';
import { ClassicEditor, Essentials, Paragraph, Bold } from 'ckeditor5';
import tinymce from 'tinymce';
import 'tinymce/icons/default';
import 'tinymce/models/dom';
import 'tinymce/themes/silver';
import piel from 'tinymce/skins/ui/oxide/skin.css';

document.head.append(Object.assign(document.createElement('style'), { textContent: piel }));
const T = window.TEXTO;
const $ = (id) => document.getElementById(id);
/** Lo que cada editor cree que contiene, que es lo que se enviaría. */
window.modelo = {};

const pm = new EditorView($('prosemirror'), { state: EditorState.create({ doc: schema.node('doc', null, [schema.node('paragraph', null, [schema.text(T)])]), plugins: [history(), keymap({ 'Mod-z': undo })] }) });
window.modelo.prosemirror = () => pm.state.doc.textContent;

const lx = lexical({ namespace: 'a', onError: (e) => { throw e; } });
lx.setRootElement($('lexical'));
registerRichText(lx);
registerHistory(lx, createEmptyHistoryState(), 300);
lx.update(() => { $getRoot().clear().append($createParagraphNode().append($createTextNode(T))); });
window.modelo.lexical = () => lx.getEditorState().read(() => $getRoot().getTextContent());

const q = new Quill($('quill'), {});
q.setText(T);
window.modelo.quill = () => q.getText().trim();

const sl = withHistory(withReact(slate()));
createRoot($('slate')).render(React.createElement(Slate, { editor: sl, initialValue: [{ type: 'p', children: [{ text: T }] }] }, React.createElement(Editable, { id: 'slate-e' })));
window.modelo.slate = () => Node.string(sl);

function Controlado() {
  const [v, pon] = React.useState(T);
  window.modelo.react = () => v;
  return React.createElement('textarea', { id: 'react-e', rows: 3, value: v, onChange: (e) => { pon(e.target.value); } });
}
createRoot($('react')).render(React.createElement(Controlado));

window.listo = Promise.all([
  ClassicEditor.create($('ckeditor'), { licenseKey: 'GPL', plugins: [Essentials, Paragraph, Bold], toolbar: [], initialData: `<p>${T}</p>` }).then((e) => { window.ck = e; window.modelo.ckeditor = () => e.getData().replace(/<[^>]+>/g, ''); }),
  tinymce.init({ target: $('tinymce'), license_key: 'gpl', skin: false, content_css: false, menubar: false, toolbar: false, statusbar: false, height: 120 }).then(([e]) => { e.setContent(`<p>${T}</p>`); window.modelo.tinymce = () => e.getContent({ format: 'text' }).trim(); }),
]);
