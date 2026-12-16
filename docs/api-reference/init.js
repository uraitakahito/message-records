// API の参照（OpenAPI）のページ（index.html・en/index.html）の Redoc を起こす。
// 描く OpenAPI は、#redoc-container の data-spec-url（同じ site の pagetray.openapi.json）。
// 字は端末の字（外から字を取らない。ページの Content-Security-Policy が止める）。
(function () {
  "use strict";
  var container = document.getElementById("redoc-container");
  var sans = 'system-ui, -apple-system, "Hiragino Sans", "Noto Sans JP", sans-serif';
  var mono = 'ui-monospace, SFMono-Regular, Menlo, Consolas, monospace';
  Redoc.init(
    container.getAttribute("data-spec-url"),
    {
      // 上の帯（sticky）の下に見出しが隠れないよう、帯の高さだけずらす。
      scrollYOffset: ".api-reference-bar",
      // OpenAPI に servers は無い（サーバーは各々の Mac の 127.0.0.1 で動く）。
      hideHostname: true,
      expandResponses: "200,201",
      jsonSampleExpandLevel: 3,
      theme: {
        typography: {
          fontFamily: sans,
          headings: { fontFamily: sans },
          code: { fontFamily: mono },
        },
      },
    },
    container,
    function (error) {
      if (error) console.error("Redoc が OpenAPI を描けなかった", error);
    },
  );
})();
