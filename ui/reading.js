// The live chapter is always at its final column. Never animate scrollLeft.
let turnAnimation;
function stopTurn() {
  turnAnimation?.cancel();
  turnAnimation = null;
}
function animateTurn(d) {
  stopTurn();
  if (!d || !motion() || prefs.turnEffect === "none") return;
  const effects = {
    slide: { translate: d * 32 + "px 0", opacity: 0.62 },
    lift: { translate: "0 " + d * 22 + "px", opacity: 0.55 },
    fade: { opacity: 0 },
    page: {
      transformOrigin: d > 0 ? "left center" : "right center",
      transform: "perspective(1500px) rotateY(" + d * -9 + "deg)",
      opacity: 0.44,
    },
  };
  const start = effects[prefs.turnEffect] || effects.slide;
  turnAnimation = epub.animate(
    [
      start,
      {
        opacity: 1,
        transform: "none",
        translate: "0 0",
        transformOrigin: start.transformOrigin || "center",
      },
    ],
    { duration: prefs.turnEffect === "page" ? 260 : 185, easing: "cubic-bezier(.2,.7,.2,1)" },
  );
}

// Pan the scroll container, not a virtualized sheet which may disappear mid-drag.
let pan;
function stopPan() {
  if (!pan) return;
  const id = pan.id;
  pan = null;
  pdf.classList.remove("panning");
  if (pdf.hasPointerCapture(id)) pdf.releasePointerCapture(id);
}
pdf.onpointerdown = (e) => {
  if (
    !is("pdf") ||
    e.button ||
    !e.isPrimary ||
    e.pointerType !== "mouse" ||
    busy ||
    doc.ocr ||
    doc.tool ||
    cancelMarkDrag ||
    e.target.closest("[data-uid],.mark,.reflowText,button,input,a")
  )
    return;
  const r = pdf.getBoundingClientRect();
  if (e.clientX >= r.left + pdf.clientWidth || e.clientY >= r.top + pdf.clientHeight) return;
  e.preventDefault();
  stopPan();
  pdf.setPointerCapture(e.pointerId);
  pan = {
    id: e.pointerId,
    x: e.clientX,
    y: e.clientY,
    left: pdf.scrollLeft,
    top: pdf.scrollTop,
    book: doc,
  };
};
pdf.onpointermove = (e) => {
  if (!pan || pan.id !== e.pointerId) return;
  if (!(e.buttons & 1) || pan.book !== doc || doc.ocr || doc.tool) return stopPan();
  const dx = pan.x - e.clientX,
    dy = pan.y - e.clientY;
  if (!pan.moved && Math.hypot(dx, dy) < 3) return;
  pan.moved = true;
  pdf.classList.add("panning");
  pdf.scrollTo({ left: pan.left + dx, top: pan.top + dy, behavior: "instant" });
};
pdf.onpointerup = (e) => {
  if (!pan || pan.id !== e.pointerId) return;
  const dy = pan.y - e.clientY;
  const flip =
    pan.moved &&
    !prefs.continuous &&
    Math.abs(dy) > Math.max(55, Math.abs(pan.x - e.clientX)) &&
    (dy > 0 ? pan.top + pdf.clientHeight >= pdf.scrollHeight - 2 : pan.top <= 2);
  stopPan();
  if (flip && is("pdf") && !doc.tool && !doc.ocr) turn(Math.sign(dy));
};
pdf.onlostpointercapture = pdf.onpointercancel = (e) => {
  if (pan?.id === e.pointerId) stopPan();
};
window.addEventListener("blur", stopPan);

// Treat all Markdown URLs as untrusted. Local fragments stay inside the preview.
let hoveredLink, linkTimer;
const cards = new Map();
const linkCard = $("linkCard");
function prepareMarkdown(fragment) {
  const ids = new Set(),
    suffix = new Map();
  for (const h of fragment.querySelectorAll("h1,h2,h3,h4,h5,h6")) {
    const slug = h.textContent
      .trim()
      .toLowerCase()
      .replace(/[^\p{L}\p{N}\p{M}_\s-]/gu, "")
      .replace(/\s/g, "-");
    let name = slug;
    let i = suffix.get(slug) || 0;
    while (ids.has(name)) name = slug + "-" + ++i;
    suffix.set(slug, i);
    ids.add(name);
    h.dataset.section = name;
  }
  for (const a of fragment.querySelectorAll("a[href]")) {
    const raw = a.getAttribute("href").trim();
    a.removeAttribute("href");
    const label = a.title;
    a.removeAttribute("title");
    if (label) a.dataset.label = label;
    if (raw.startsWith("#")) {
      try {
        a.dataset.anchor = decodeURIComponent(raw.slice(1)).toLowerCase();
      } catch {
        continue;
      }
      a.href = "#";
      continue;
    }
    try {
      const u = new URL(raw.startsWith("//") ? "https:" + raw : raw);
      if (
        !["https:", "http:"].includes(u.protocol) ||
        u.username ||
        u.password ||
        u.href.length > 8192
      )
        continue;
      a.href = u.href;
      a.rel = "noopener noreferrer";
    } catch {
      /* Unsupported local or malformed link. */
    }
  }
}
function sectionFor(a) {
  return [...previewBox.querySelectorAll("[data-section]")].find(
    (h) => h.dataset.section === a.dataset.anchor,
  );
}
function hideLinkCard() {
  clearTimeout(linkTimer);
  hoveredLink?.removeAttribute("aria-describedby");
  hoveredLink = null;
  linkCard.hidden = true;
}
function showLinkCard(a, title, desc) {
  if (hoveredLink !== a || !is("md") || !previewBox.contains(a)) return;
  const local = a.hasAttribute("data-anchor");
  $("linkHost").textContent = local ? "本文章节" : new URL(a.href).host;
  $("linkTitle").textContent = title || a.dataset.label || a.textContent.trim() || a.href;
  $("linkDesc").textContent = desc || "";
  $("linkDesc").hidden = !desc;
  $("linkAddress").textContent = local ? "#" + a.dataset.anchor : a.href;
  a.setAttribute("aria-describedby", "linkCard");
  linkCard.hidden = false;
  const r = a.getBoundingClientRect(),
    w = linkCard.offsetWidth,
    h = linkCard.offsetHeight;
  linkCard.style.left = clamp(r.left, 10, innerWidth - w - 10) + "px";
  linkCard.style.top =
    clamp(r.bottom + h + 12 < innerHeight ? r.bottom + 8 : r.top - h - 8, 8, innerHeight - h - 8) +
    "px";
}
function queueCard(a) {
  if (!a || a === hoveredLink || !is("md")) return;
  hideLinkCard();
  hoveredLink = a;
  linkTimer = setTimeout(async () => {
    if (a.hasAttribute("data-anchor")) {
      const h = sectionFor(a);
      showLinkCard(a, h?.textContent, h?.nextElementSibling?.textContent.slice(0, 220));
      return;
    }
    const url = a.href;
    showLinkCard(a);
    if (!prefs.linkPreview) return;
    if (!cards.has(url)) {
      if (cards.size >= 48) cards.delete(cards.keys().next().value);
      cards.set(
        url,
        ask("previewLink", { url }).catch(() => {
          cards.delete(url);
          return null;
        }),
      );
    }
    const info = await cards.get(url);
    if (info && prefs.linkPreview) showLinkCard(a, info.title, info.description);
  }, 420);
}
for (const event of ["mouseover", "focusin"])
  previewBox.addEventListener(event, (e) => {
    if (event !== "focusin" || e.target.matches(":focus-visible"))
      queueCard(e.target.closest("a[href]"));
  });
for (const event of ["mouseout", "focusout"])
  previewBox.addEventListener(event, (e) => {
    if (hoveredLink && !hoveredLink.contains(e.relatedTarget)) hideLinkCard();
  });
previewBox.addEventListener("click", (e) => {
  const a = e.target.closest("a[href]");
  if (!a) return;
  e.preventDefault();
  hideLinkCard();
  if (a.hasAttribute("data-anchor")) {
    const h = sectionFor(a);
    if (h) h.scrollIntoView({ block: "start" });
    else if (!a.dataset.anchor) previewBox.scrollTop = 0;
    else toast("未找到该章节");
  } else if (e.isTrusted) ask("openLink", { url: a.href }).catch((err) => toast(err.message));
});
previewBox.addEventListener("scroll", hideLinkCard, { passive: true });
window.addEventListener("resize", hideLinkCard);
window.addEventListener("blur", hideLinkCard);
document.addEventListener("pointerdown", hideLinkCard, true);
