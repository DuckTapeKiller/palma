import { createElement as h, useState, createRoot } from '@wordpress/element';
import { BlockCanvas, BlockEditorProvider, BlockTools } from '@wordpress/block-editor';
import { createBlock, serialize } from '@wordpress/blocks';
import { registerCoreBlocks } from '@wordpress/block-library';
import '@wordpress/format-library';
import css from '@wordpress/block-editor/build-style/content.css';

registerCoreBlocks();
const T = 'Hola, Ana, manana ire a la estacion con mi hermano.';
function Editor() {
  const [b, pon] = useState(() => [createBlock('core/heading', { content: 'Un arbol <strong>gran</strong>de', level: 2 }), createBlock('core/paragraph', { content: T }), createBlock('core/list', {}, [createBlock('core/list-item', { content: 'Una cancion' })])]);
  window.modelo = () => serialize(b);
  return h(BlockEditorProvider, { value: b, onInput: pon, onChange: pon, settings: { hasFixedToolbar: true } }, h(BlockCanvas, { height: '420px', styles: [{ css }, { css: 'body{font:17px/1.6 Georgia;margin:20px}' }] }));
}
createRoot(document.getElementById('e')).render(h(Editor));
