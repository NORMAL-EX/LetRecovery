// 把同目录下的 Fluent SVG 渲染成 8 位覆盖率蒙版，打包为 nav_icons.a8，并输出索引（供 fluent_icons.rs 使用）。
// 用法：npm i @resvg/resvg-js && node render.mjs
import { Resvg } from '@resvg/resvg-js';
import fs from 'node:fs';
import path from 'node:path';
const dir = path.dirname(new URL(import.meta.url).pathname);
const icons = ['desktop', 'archive', 'arrow_download', 'toolbox', 'developer_board', 'info'];
const sizes = [16, 20, 24, 28, 32, 36, 40, 48];
const chunks = []; const index = []; let offset = 0;
for (const name of icons) {
  const designs = [16, 20, 24].filter((d) => fs.existsSync(path.join(dir, `ic_fluent_${name}_${d}_regular.svg`)));
  for (const size of sizes) {
    const exact = designs.filter((d) => size % d === 0).pop();
    const design = exact ?? designs.filter((d) => d <= size).pop() ?? designs[0];
    const svg = fs.readFileSync(path.join(dir, `ic_fluent_${name}_${design}_regular.svg`), 'utf8');
    const image = new Resvg(svg, { fitTo: { mode: 'width', value: size } }).render();
    const mask = Buffer.alloc(size * size);
    for (let i = 0; i < size * size; i++) mask[i] = image.pixels[i * 4 + 3];
    chunks.push(mask); index.push({ name, size, design, offset }); offset += mask.length;
  }
}
// 空状态图标（empty_state.rs）按 40 px × DPI 缩放画出，所以单独渲染更大的一组尺寸，
// 每个尺寸用不超过它的最大设计稿。它们排在导航图标之后，导航图标的偏移不变。
const largeIcons = ['clock', 'error_circle', 'box', 'hard_drive'];
const largeSizes = [32, 40, 48, 56, 64, 72, 80, 96];
for (const name of largeIcons) {
  const designs = [24, 48].filter((d) => fs.existsSync(path.join(dir, `ic_fluent_${name}_${d}_regular.svg`)));
  for (const size of largeSizes) {
    const design = designs.filter((d) => d <= size).pop() ?? designs[0];
    const svg = fs.readFileSync(path.join(dir, `ic_fluent_${name}_${design}_regular.svg`), 'utf8');
    const image = new Resvg(svg, { fitTo: { mode: 'width', value: size } }).render();
    const mask = Buffer.alloc(size * size);
    for (let i = 0; i < size * size; i++) mask[i] = image.pixels[i * 4 + 3];
    chunks.push(mask); index.push({ name, size, design, offset }); offset += mask.length;
  }
}
fs.writeFileSync(path.join(dir, 'nav_icons.a8'), Buffer.concat(chunks));
console.log(JSON.stringify(index));
