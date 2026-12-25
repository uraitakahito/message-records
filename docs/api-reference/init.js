// 「API」のページ（index.html・en/index.html）の Redoc を起こす。
// 描く OpenAPI は、#redoc-container の data-spec-url（同じ site の message-records.openapi.json）。
// その頭の説明（info.description）に、data-guide-url の Markdown（手で書いた決まり。docs/api-guide/ から
// ci/docs-build.sh が日本語と英語で作る guide.md）を入れる。Redoc は、その中の見出し（# と ##）を左の欄に並べる。
// 字は端末の字（外から字を取らない。ページの Content-Security-Policy が止める）。
(function () {
  "use strict";
  var container = document.getElementById("redoc-container");
  var sans = 'system-ui, -apple-system, "Hiragino Sans", "Noto Sans JP", sans-serif';
  var mono = 'ui-monospace, SFMono-Regular, Menlo, Consolas, monospace';

  function load(url, read) {
    return fetch(url).then(function (response) {
      if (!response.ok) throw new Error(url + ": " + response.status);
      return read(response);
    });
  }

  Promise.all([
    load(container.getAttribute("data-spec-url"), function (r) { return r.json(); }),
    load(container.getAttribute("data-guide-url"), function (r) { return r.text(); }),
  ])
    .then(function (loaded) {
      var spec = loaded[0];
      spec.info.description = loaded[1];
      Redoc.init(
        spec,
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
    })
    .catch(function (error) {
      console.error("「API」のページを読めなかった", error);
    });
})();
