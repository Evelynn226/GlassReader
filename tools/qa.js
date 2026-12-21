(async () => {
  const results = { errors: [] };
  const saveReport = () => post("report", { data: results });
  const shot = async (name) => {
    await wait(300);
    post("shot", { name });
    await wait(280);
  };
  window.addEventListener("error", (e) => {
    results.errors.push(e.message);
    saveReport();
  });
  window.addEventListener("unhandledrejection", (e) => {
    results.errors.push(String(e.reason));
    saveReport();
  });
  try {
    await wait(1700);
    results.glass = await ask("status");
    results.covers = all(".cover img").length;
    results.size = [innerWidth, innerHeight];
    saveReport();
    await shot("shelf");
    await openDoc(samples[0]);
    await shot("book");
    results.chapter = epub.innerText.slice(0, 60);
    prefs.cols = 3;
    prefs.size = 26;
    typography();
    layoutText();
    results.columns = getComputedStyle(epub).columnCount;
    await drawer();
    await shot("prefs");
    await drawer();
    results.spreads = [];
    epub.innerHTML = epub.innerHTML.repeat(15) + '<p id="lastLine">结尾</p>';
    for (let cols of [1, 2, 3]) {
      prefs.cols = cols;
      doc.ratio = 0;
      layoutText();
      const last = doc.last;
      showSpread(0, false);
      $("next").click();
      await wait(540);
      const advanced = {
        spread: doc.spread,
        left: epub.scrollLeft,
        firstLine: epub.firstElementChild.getBoundingClientRect().left,
      };
      for (let k = 0; k < 4; k++) turn(1);
      await wait(550);
      results.spreads.push({ cols, advanced, rapid: epub.scrollLeft, spread: doc.spread });
      turn(-1);
      if (doc.spread !== 4 || Math.abs(epub.scrollLeft - 4 * advanced.left) > 4)
        throw new Error("EPUB 回翻位置错误");
      showSpread(last, false);
      let box = $("lastLine").getBoundingClientRect(),
        area = epub.getBoundingClientRect();
      results.spreads.push({
        cols,
        last,
        endVisible: box.left >= area.left - 1 && box.right <= area.right + 1,
        offset: epub.scrollLeft,
        expected: (epub.clientWidth + 64) * last,
      });
    }
    prefs.cols = 2;
    prefs.size = 19;
    typography();
    await chapter(1);
    results.second = epub.innerText.slice(0, 30);
    await openDoc(samples[1]);
    $("dual").click();
    await wait(900);
    results.pdf = all("#spread img").map((im) => im.naturalWidth);
    $("ocr").click();
    $("ocrPage").value = "1";
    await $("scan").onclick();
    results.ocr = $("output").value;
    await shot("pdf");
    zoom(30);
    await wait(500);
    let frameTimes = [];
    for (let n = 0; n < 46; n++) {
      if (n % 12 === 0) zoom(n % 24 === 0 ? 10 : -10);
      frameTimes.push(await frame());
    }
    results.animationFps = Math.round(45000 / (frameTimes[45] - frameTimes[0]));
    const start = performance.now();
    const old = $("spread");
    turn(1);
    while ($("spread") === old && performance.now() - start < 3000) await frame();
    results.flipMs = Math.round(performance.now() - start);
    await wait(800);
    results.page = doc.index;
    results.zoom = doc.zoom;
    $("continuous").click();
    await wait(450);
    pdf.scrollTop = rollStep * 0.68;
    await wait(360);
    results.continuous = {
      row: doc.index,
      rows: all(".sheetRow").length,
      images: all(".pageSlot img").map((i) => i.naturalWidth),
    };
    await shot("continuous");
    $("dual").click();
    await wait(500);
    pdf.scrollTop = rollStep * 1.7;
    await wait(400);
    results.singleScroll = {
      index: doc.index,
      top: pdf.scrollTop,
      step: rollStep,
      images: all(".pageSlot img").length,
    };
    $("continuous").click();
    await wait(500);
    results.singleBack = all("#spread img").map((i) => i.naturalWidth);
    saveReport();
    await openDoc(samples[3]);
    await shot("editor");
    const oldMd = editor.value;
    let dir = doc.path.slice(0, doc.path.lastIndexOf("\\") + 1);
    const path = dir + "测试 图.png";
    editor.value = [
      "![一](测试%20图.png)",
      "![二](<" + path + ">)",
      "![三](<file:///" + path.replaceAll("\\", "/") + ">)",
      '<img src="./测试 图.png">',
      "![五](../other.png)",
      "![六](" + path + ")",
      "![七](测试 图.png)",
    ].join("\n\n");
    preview();
    for (const im of all("#preview img")) im.loading = "eager";
    await wait(700);
    results.images = all("#preview img").map((i) => [
      i.naturalWidth,
      i.getAttribute("src")?.split("/").pop(),
    ]);
    await shot("images");
    editor.value = [
      '<p align="center"><img src="测试 图.png" alt="" width="84"></p>',
      '<img src="测试 图.png" height="46">',
      '<img src="测试 图.png" width="48" height="32">',
      '<img src="测试 图.png" width="50%">',
      '<img src="测试 图.png" style="width:64px;position:fixed" onerror="alert(1)">',
      '<img src="测试 图.png" width="9000">',
    ].join("\n\n");
    preview();
    const sized = all("#preview img");
    for (const im of sized) im.loading = "eager";
    await Promise.all(sized.map((im) => im.decode()));
    await frame();
    results.dimensions = sized.map((im) => [im.width, im.height]);
    const [logo, tall, both, half, styled, wide] = sized;
    const center = (el) => el.getBoundingClientRect().left + el.getBoundingClientRect().width / 2;
    const parent = half.parentElement;
    const style = getComputedStyle(parent);
    const inner = parent.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    results.centerOffset = Math.abs(center(logo) - center(logo.parentElement));
    await shot("dimensions");
    if (logo.width !== 84 || logo.height !== 84 ||
        results.centerOffset > 1 ||
        tall.height !== 46 || tall.width !== 46 || both.width !== 48 || both.height !== 32 ||
        Math.abs(half.width * 2 - inner) > 2 ||
        styled.width !== 64 || styled.style.position || styled.hasAttribute("onerror") ||
        wide.width > previewBox.clientWidth)
      throw new Error("Markdown 图片尺寸、居中或样式过滤错误");
    editor.value = oldMd;
    saveReport();
    editor.value += '\n\n## 检验 Markdown **排版**\n<img src="bad" onerror="alert(1)">';
    editor.oninput();
    await shot("md");
    results.markdown = [
      previewBox.querySelector("h2:last-of-type")?.textContent,
      previewBox.querySelectorAll("[onerror]").length,
    ];
    await save();
    await leave(false);
    await openDoc(samples[3]);
    results.saved = editor.value.includes("检验 Markdown");
    prefs.dark = false;
    await look();
    await shot("light");
    await leave(false);
    results.glassEnd = await ask("status");
    receive({ event: "drop", paths: ["no.txt", samples[2]] });
    await wait(750);
    results.drop = doc?.title;
    if (results.images.length !== 7 || results.images.some((r) => r[0] !== 512))
      throw new Error("MD 图片未全部加载");
    if (
      results.spreads.some((e) =>
        e.advanced
          ? e.advanced.left <= 0 || e.rapid < 4 * e.advanced.left || e.spread !== 5
          : !e.endVisible,
      )
    )
      throw new Error("EPUB 页面未移动");
    if (
      results.continuous.images.length !== 4 ||
      results.singleScroll.index !== 2 ||
      results.singleBack.length !== 1
    )
      throw new Error("PDF 连续视图异常");
    if (
      !results.saved ||
      results.drop !== "夜空漫游" ||
      document.querySelector("footer").innerText.includes("rf-glass")
    )
      throw new Error("保存、拖放或页脚检查失败");
    results.completed = true;
  } catch (e) {
    results.errors.push(e.stack || String(e));
  }
  saveReport();
  await wait(400);
  leave(true);
})();
