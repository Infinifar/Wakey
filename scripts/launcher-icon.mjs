// Run from the repository root with Node and Inkscape. No runtime icon dependencies.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const check = process.argv.includes("--check");
function asset(file, value) {
    if (!check) writeFileSync(file, value);
    else if (readFileSync(file, "utf8") !== value) throw Error("Stale icon: " + file);
}

// Ten circular scallops. Adjacent petals meet at 86.5% of the outer radius.
function flower(radius) {
    const n = 10, valley = 0.865, angle = Math.PI / n;
    const r = radius * (1 - (1 - valley ** 2) / (2 * (1 - valley * Math.cos(angle))));
    const arc = r.toFixed(3);
    const points = Array.from({ length: n + 1 }, (_, i) => {
        const a = 2 * angle * i - Math.PI / 2;
        return [Math.cos(a), Math.sin(a)].map(v => (54 + radius * valley * v).toFixed(3)).join(",");
    });
    return "M" + points.join("A" + arc + "," + arc + " 0 0 1 ") + "Z";
}

const outer = flower(36), inner = flower(29.2);
const eye = "M38.65,43.45a5,5 0,1 0,10 0a5,5 0,1 0,-10 0Z";
const strokes = [
    [4.25, "M65.65,37.4L58.55,42.9L66.35,45.85"],
    [6.45, "M40.65,57.6C41.2,65.6 47.9,71.85 55,70.9C63.1,70.25 68.55,63.6 67.9,55.85"],
    [5.75, "M53,50.45L54.65,59.1"],
];
const blue = ["#84A7FF", "#BDD1FF", "#092461", "#075CFF"];
const svg = "deploy/openwrt/wakey/files/wakey.svg";
asset(svg, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="18 18 72 72">
  <path fill="${blue[0]}" d="${outer}"/>
  <path fill="${blue[1]}" d="${inner}"/>
  <path fill="${blue[2]}" d="${eye}"/>
  <g fill="none" stroke-linecap="round" stroke-linejoin="round">
${strokes.map(([w, d], i) => `    <path stroke="${blue[i === 2 ? 3 : 2]}" stroke-width="${w}" d="${d}"/>`).join("\n")}
  </g>
</svg>
`);

// Keep the entire silhouette inside Android's 66 dp safe zone. The themed
// monochrome layer needs a transparent ring cutout so the face remains visible.
function vector(name, [rim, face, ink, stem]) {
    const path = (color, data) => `        <path android:fillColor="${color}" android:fillType="evenOdd" android:pathData="${data}" />`;
    const contours = face ? [path(rim, outer), path(face, inner)] : [path(rim, outer + inner)];
    asset("apps/android/app/src/main/res/drawable/" + name + ".xml", `<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="108dp" android:height="108dp"
    android:viewportWidth="108" android:viewportHeight="108">
    <group android:pivotX="54" android:pivotY="54" android:scaleX="0.916667" android:scaleY="0.916667">
${[...contours, path(ink, eye)].join("\n")}
${strokes.map(([w,d], i) => `        <path android:strokeColor="${i === 2 ? stem : ink}" android:strokeWidth="${w}"
            android:strokeLineCap="round" android:strokeLineJoin="round"
            android:pathData="${d}" />`).join("\n")}
    </group>
</vector>
`);
}
vector("ic_mascot", blue);
vector("ic_mascot_dynamic", ["@color/icon_rim", "@color/icon_surface", "@color/icon_ink", "@color/icon_ink"]);
vector("ic_mono", ["#000000", null, "#000000", "#000000"]);
if (!check) execFileSync("inkscape", [svg, "--export-width=512", "--export-height=512", "--export-background-opacity=0", "--export-filename=docs/images/launcher.png"]);
