const fs = require("fs");
const icon =
  "data:image/webp;base64," +
  fs.readFileSync(__dirname + "/../assets/xxii-144.webp").toString("base64");
const js = require("esbuild").buildSync({
  entryPoints: ["main.js"],
  bundle: true,
  write: false,
  minify: true,
  charset: "utf8",
  legalComments: "none",
  target: "chrome110",
}).outputFiles[0].text;
const html =
  '<!doctype html><html lang="en"><meta charset=utf-8><meta name="viewport" content="width=device-width, initial-scale=1"><title>XXII ARGB Studio</title><meta http-equiv="Content-Security-Policy" content="default-src \'none\'; style-src \'unsafe-inline\'; script-src \'wasm-unsafe-eval\' \'unsafe-inline\'; media-src blob:; img-src blob: data:; connect-src \'none\'"><style>' +
  require("esbuild").transformSync(fs.readFileSync("style.css","utf8"), {loader:"css",minify:true}).code.replace("xxii-144.png", icon) +
  "</style><body><script>" +
  js.replace(/<\/script/gi, "<\\/script") +
  "</script></body></html>";
if (html.length > 990000) throw Error("WebView2 inline limit");
fs.writeFileSync("index.html", html);
require("./headless.cjs");
