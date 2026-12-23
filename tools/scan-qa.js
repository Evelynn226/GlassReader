// QA executable only. Pass --scan-qa, --load-qa or --exit-qa and a local PDF.
(async () => {
  const results = { errors: [] };
  const until = async (test) => {
    for (let n = 0; n < 500; n++) {
      if (test()) return;
      await wait(30);
    }
    throw Error("页面或分块未就绪");
  };
  try {
    await until(() => window.qaMode && sessionReady);
    results.mode = window.qaMode;
    if (results.mode === "--load-qa") {
      results.busy = busy;
    } else {
      await until(() => !busy && is("pdf"));
      prefs.autoUpdate = false;
      prefs.dual = false;
      prefs.continuous = true;
      doc.index = Math.min(56, doc.count - 1);
      doc.zoom = 400;
      doc.pan = 0.5;
      doc.ratio = 0.26;
      await pdfPages();
      await until(() => all(".cell").length > 0);
      if (results.mode === "--scan-qa") {
        const loaded = () => wanted.size && all(".cell img").length === wanted.size;
        await until(loaded);
        await wait(300);
        await until(loaded);
        results.tiles = all(".cell img").map((img) => [
          img.naturalWidth,
          img.naturalHeight,
          img.offsetWidth * devicePixelRatio,
          img.offsetHeight * devicePixelRatio,
        ]);
        results.page = doc.index + 1;
        results.zoom = doc.zoom;
        results.path = all(".cell")[0].dataset.url;
        if (results.tiles.some(([w, h, dw, dh]) => w < dw - 3 || h < dh - 3))
          throw Error("高清块分辨率不足");
        post("shot", { name: "scan" });
        await wait(400);
      }
    }
    results.completed = true;
  } catch (error) {
    results.errors.push(String(error));
  }
  results.closeAt = Date.now();
  post("report", { data: results });
  leave(true);
})();
