import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import http from "node:http";
import path from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const APP_PORT = Number(process.env.TEST_PORT ?? 4310);
const API_PORT = Number(process.env.TEST_API_PORT ?? 8080);
const BASE_URL = `http://127.0.0.1:${APP_PORT}`;

const tag = { id: "t1", name: "Build", slug: "build" };

function postSummary(i) {
  return {
    id: `p${i}`,
    title: `Mock story ${i}`,
    slug: `mock-story-${i}`,
    excerpt: `Excerpt for story ${i}`,
    cover_image: null,
    og_image: null,
    tag,
    read_time_minutes: 3,
    status: "published",
    canonical_url: null,
    meta_robots: null,
    published_at: "2026-01-01T00:00:00Z",
    created_at: "2026-01-01T00:00:00Z",
    locale: "en",
    locale_fallback: false,
  };
}

const posts = [postSummary(1), postSummary(2), postSummary(3)];

function postDetail(i) {
  return {
    ...postSummary(i),
    content: `# Mock story ${i}\n\nThis is the smoke-test article body.`,
    seo_title: null,
    seo_description: null,
    structured_data: null,
    content_blocks: [],
    content_blocks_locale: "en",
    content_blocks_fallback: false,
    audio: null,
  };
}

function pageBody(page = 1, perPage = 20) {
  const start = (page - 1) * perPage;
  return {
    posts: posts.slice(start, start + perPage),
    total: posts.length,
    page,
    per_page: perPage,
    total_pages: Math.max(1, Math.ceil(posts.length / perPage)),
  };
}

function startMockApi() {
  const server = http.createServer((req, res) => {
    const url = new URL(req.url ?? "/", `http://127.0.0.1:${API_PORT}`);
    res.setHeader("Content-Type", "application/json");
    let body = null;

    if (url.pathname === "/news/home") {
      body = {
        slots: [1, 2, 3, 4, 5, 6].map((slot) => ({
          slot,
          post: posts[slot - 1] ?? null,
          pinned: slot === 1,
        })),
        total_with_cover: posts.length,
      };
    } else if (url.pathname === "/news/tags") {
      body = [tag];
    } else if (url.pathname === "/news/posts") {
      body = pageBody(
        Number(url.searchParams.get("page") ?? 1),
        Number(url.searchParams.get("per_page") ?? 20)
      );
    } else if (url.pathname.startsWith("/news/tags/") && url.pathname.endsWith("/posts")) {
      body = pageBody(
        Number(url.searchParams.get("page") ?? 1),
        Number(url.searchParams.get("per_page") ?? 20)
      );
    } else if (url.pathname.startsWith("/news/posts/") && url.pathname.endsWith("/blocks")) {
      body = {
        post_id: "p1",
        locale: "en",
        locale_fallback: false,
        blocks: [],
      };
    } else if (url.pathname.startsWith("/news/posts/")) {
      const slug = decodeURIComponent(url.pathname.slice("/news/posts/".length));
      const index = Number(slug.replace("mock-story-", ""));
      body = Number.isInteger(index) && index > 0 ? postDetail(index) : null;
    }

    if (body === null) {
      res.statusCode = 404;
      res.end(JSON.stringify({ error: "not found" }));
      return;
    }
    res.end(JSON.stringify(body));
  });

  return new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(API_PORT, "127.0.0.1", () => resolve(server));
  });
}

function startNextServer() {
  const child = spawn(
    process.execPath,
    [
      path.join(ROOT, "node_modules/next/dist/bin/next"),
      "start",
      "-p",
      String(APP_PORT),
    ],
    {
      cwd: ROOT,
      env: {
        ...process.env,
        NODE_ENV: "production",
        NEXT_TELEMETRY_DISABLED: "1",
        NEXT_PUBLIC_API_URL: `http://127.0.0.1:${API_PORT}`,
      },
      stdio: ["ignore", "pipe", "pipe"],
    }
  );
  let output = "";
  child.stdout.on("data", (chunk) => (output += chunk));
  child.stderr.on("data", (chunk) => (output += chunk));
  return { child, getOutput: () => output };
}

async function waitForServer(url, getOutput = () => "", timeoutMs = 45_000) {
  const deadline = Date.now() + timeoutMs;
  let lastError;
  while (Date.now() < deadline) {
    try {
      const res = await fetch(url);
      if (res.ok) return;
      lastError = new Error(`HTTP ${res.status}`);
    } catch (error) {
      lastError = error;
    }
    await new Promise((resolve) => setTimeout(resolve, 300));
  }
  throw new Error(
    `Server did not become ready at ${url}: ${lastError}\n${getOutput()}`
  );
}

async function get(pathname) {
  const res = await fetch(`${BASE_URL}${pathname}`, { redirect: "follow" });
  return { res, html: await res.text() };
}

let apiServer;
let nextProcess;

before(async () => {
  apiServer = await startMockApi();
  const started = startNextServer();
  nextProcess = started.child;
  await waitForServer(`${BASE_URL}/api/health`, started.getOutput);
});

after(async () => {
  if (nextProcess && !nextProcess.killed) {
    nextProcess.kill("SIGTERM");
  }
  if (apiServer) {
    await new Promise((resolve) => apiServer.close(resolve));
  }
});

test("health endpoint reports ok without caching", async () => {
  const res = await fetch(`${BASE_URL}/api/health`);
  assert.equal(res.status, 200);
  assert.match(res.headers.get("cache-control") ?? "", /no-store/);
  const body = await res.json();
  assert.equal(body.status, "ok");
  assert.equal(typeof body.uptime, "number");
});

test("security headers and powered-by removal are applied", async () => {
  const { res } = await get("/");
  assert.equal(res.headers.get("x-content-type-options"), "nosniff");
  assert.equal(res.headers.get("x-frame-options"), "DENY");
  assert.equal(res.headers.get("referrer-policy"), "strict-origin-when-cross-origin");
  assert.match(res.headers.get("strict-transport-security") ?? "", /max-age=/);
  assert.match(
    res.headers.get("content-security-policy") ?? "",
    /frame-ancestors 'none'/
  );
  assert.equal(res.headers.get("x-powered-by"), null);
});

test("localized routes render their language", async () => {
  const english = await get("/");
  assert.equal(english.res.status, 200);
  assert.match(english.html, /<html[^>]*lang="en"/);
  assert.match(english.html, /<title>Home \\ Nexxupp<\/title>/);

  const japanese = await get("/ja");
  assert.equal(japanese.res.status, 200);
  assert.match(japanese.html, /<html[^>]*lang="ja"/);
  assert.match(japanese.html, /<title>ホーム \\ Nexxupp<\/title>/);

  const chinese = await get("/zh-CN");
  assert.equal(chinese.res.status, 200);
  assert.match(chinese.html, /<html[^>]*lang="zh-CN"/);
  assert.match(chinese.html, /<title>首页 \\ Nexxupp<\/title>/);

  const portuguese = await get("/pt-BR");
  assert.equal(portuguese.res.status, 200);
  assert.match(portuguese.html, /<html[^>]*lang="pt-BR"/);
  assert.match(portuguese.html, /<title>Início \\ Nexxupp<\/title>/);
  assert.match(portuguese.html, /Atualizações do produto/);

  const german = await get("/de");
  assert.equal(german.res.status, 200);
  assert.match(german.html, /<html[^>]*lang="de"/);
  assert.match(german.html, /<title>Startseite \\ Nexxupp<\/title>/);
  assert.match(german.html, /Produkt-Updates/);

  const french = await get("/fr");
  assert.equal(french.res.status, 200);
  assert.match(french.html, /<html[^>]*lang="fr"/);
  assert.match(french.html, /<title>Accueil \\ Nexxupp<\/title>/);
  assert.match(french.html, /Mises à jour produit/);

  const spanish = await get("/es");
  assert.equal(spanish.res.status, 200);
  assert.match(spanish.html, /<html[^>]*lang="es"/);
  assert.match(spanish.html, /<title>Inicio \\ Nexxupp<\/title>/);
  assert.match(spanish.html, /Actualizaciones del producto/);
});

test("hero pages render localized copy", async () => {
  const cases = [
    ["/zh-CN/news", /<title>新闻 \\ Nexxupp<\/title>/, /最新新闻与产品动态/],
    ["/zh-CN/cortex/companion", /拥有持久记忆与受控进化能力的智能助手/],
    ["/zh-CN/careers", /<title>招聘 \\ Nexxupp<\/title>/, /打造有意义的 AI/],
    ["/zh-CN/careers/jobs", /<title>职位 \\ Nexxupp<\/title>/, /在 Nexxupp 的职业发展/],
    ["/zh-CN/api", /使用持久学习系统/, /终端/],
    ["/zh-CN/company", /<title>公司简介 \\ Nexxupp<\/title>/],
    ["/zh-CN/contact", /<title>联系我们 \\ Nexxupp<\/title>/],
    ["/pt-BR/news", /<title>Notícias \\ Nexxupp<\/title>/, /Últimas notícias e atualizações/],
    [
      "/pt-BR/cortex/companion",
      /Um assistente inteligente com memória persistente e evolução governada/,
    ],
    ["/pt-BR/careers", /<title>Carreiras \\ Nexxupp<\/title>/, /IA que faz a diferença/],
    ["/pt-BR/careers/jobs", /<title>Vagas \\ Nexxupp<\/title>/, /Carreiras na Nexxupp/],
    ["/pt-BR/api", /Construa com o/, /Idioma do SDK/],
    ["/pt-BR/company", /<title>Empresa \\ Nexxupp<\/title>/],
    ["/pt-BR/contact", /<title>Contato \\ Nexxupp<\/title>/],
    ["/de/news", /<title>Neuigkeiten \\ Nexxupp<\/title>/, /Neueste Nachrichten und Produkt-Updates/],
    [
      "/de/cortex/companion",
      /Ein intelligenter Assistent mit dauerhaftem Gedächtnis und kontrollierter Weiterentwicklung/,
    ],
    ["/de/careers", /<title>Karriere \\ Nexxupp<\/title>/, /sinnvolle KI baust/],
    ["/de/careers/jobs", /<title>Jobs \\ Nexxupp<\/title>/, /Karriere bei Nexxupp/],
    ["/de/api", /Baue mit/, /SDK-Sprache/],
    ["/de/company", /<title>Unternehmen \\ Nexxupp<\/title>/],
    ["/de/contact", /<title>Kontakt \\ Nexxupp<\/title>/],
    ["/fr/news", /<title>Actualités \\ Nexxupp<\/title>/, /Dernières actualités et mises à jour produit/],
    [
      "/fr/cortex/companion",
      /Un assistant intelligent doté d’une mémoire persistante et d’une évolution encadrée/,
    ],
    ["/fr/careers", /<title>Carrières \\ Nexxupp<\/title>/, /une IA qui compte/],
    ["/fr/careers/jobs", /<title>Offres d’emploi \\ Nexxupp<\/title>/, /Carrières chez Nexxupp/],
    ["/fr/api", /Construisez avec/, /Langue du SDK/],
    ["/fr/company", /<title>Entreprise \\ Nexxupp<\/title>/],
    ["/fr/contact", /<title>Contact \\ Nexxupp<\/title>/],
    ["/es/news", /<title>Noticias \\ Nexxupp<\/title>/, /Últimas noticias y actualizaciones de producto/],
    [
      "/es/cortex/companion",
      /Un asistente inteligente con memoria persistente y evolución controlada/,
    ],
    ["/es/careers", /<title>Carreras \\ Nexxupp<\/title>/, /IA que importa/],
    ["/es/careers/jobs", /<title>Empleos \\ Nexxupp<\/title>/, /Carreras en Nexxupp/],
    ["/es/api", /Construye con/, /Idioma del SDK/],
    ["/es/company", /<title>Empresa \\ Nexxupp<\/title>/],
    ["/es/contact", /<title>Contacto \\ Nexxupp<\/title>/],
  ];

  for (const [pathname, ...patterns] of cases) {
    const { res, html } = await get(pathname);
    assert.equal(res.status, 200, `${pathname} should return 200`);
    for (const pattern of patterns) {
      assert.match(html, pattern, `${pathname} should match ${pattern}`);
    }
  }
});

test("news article renders localized chrome and content from the API", async () => {
  const { res, html } = await get("/zh-CN/news/mock-story-1");
  assert.equal(res.status, 200);
  assert.match(html, /Mock story 1/);
  assert.match(html, /3 分钟阅读/);
  assert.match(html, /相关文章/);

  const english = await get("/news/mock-story-1");
  assert.equal(english.res.status, 200);
  assert.match(english.html, /3 min read/);
  assert.match(english.html, /More in Build/);

  const portuguese = await get("/pt-BR/news/mock-story-1");
  assert.equal(portuguese.res.status, 200);
  assert.match(portuguese.html, /Mock story 1/);
  assert.match(portuguese.html, /3 min de leitura/);
  assert.match(portuguese.html, /Mais em Construção/);

  const german = await get("/de/news/mock-story-1");
  assert.equal(german.res.status, 200);
  assert.match(german.html, /Mock story 1/);
  assert.match(german.html, /3 Min\. Lesezeit/);
  assert.match(german.html, /Mehr aus Entwicklung/);

  const french = await get("/fr/news/mock-story-1");
  assert.equal(french.res.status, 200);
  assert.match(french.html, /Mock story 1/);
  assert.match(french.html, /3 min de lecture/);
  assert.match(french.html, /Plus dans Développement/);

  const spanish = await get("/es/news/mock-story-1");
  assert.equal(spanish.res.status, 200);
  assert.match(spanish.html, /Mock story 1/);
  assert.match(spanish.html, /3 min de lectura/);
  assert.match(spanish.html, /Más de Desarrollo/);
});

test("localized 404 page renders in Portuguese", async () => {
  const { res, html } = await get("/pt-BR/does-not-exist");
  assert.equal(res.status, 404);
  assert.match(html, /<html[^>]*lang="pt-BR"/);
  assert.match(html, /Esta página não existe/);
  assert.match(html, /Voltar/);
});

test("localized 404 page renders in German", async () => {
  const { res, html } = await get("/de/does-not-exist");
  assert.equal(res.status, 404);
  assert.match(html, /<html[^>]*lang="de"/);
  assert.match(html, /Diese Seite existiert nicht/);
  assert.match(html, /Zurück/);
});

test("localized 404 page renders in French", async () => {
  const { res, html } = await get("/fr/does-not-exist");
  assert.equal(res.status, 404);
  assert.match(html, /<html[^>]*lang="fr"/);
  assert.match(html, /Cette page n’existe pas/);
  assert.match(html, /Retour/);
});

test("contact endpoint enforces origin, validation and honeypot handling", async () => {
  const endpoint = `${BASE_URL}/api/contact`;
  const jsonHeaders = {
    "Content-Type": "application/json",
    Origin: BASE_URL,
  };
  const valid = {
    name: "Ada",
    email: "ada@example.com",
    subject: "Hello",
    message: "Test message",
  };

  const getRes = await fetch(endpoint);
  assert.equal(getRes.status, 405);
  assert.match(getRes.headers.get("cache-control") ?? "", /no-store/);

  const noOrigin = await fetch(endpoint, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(valid),
  });
  assert.equal(noOrigin.status, 403);

  const crossOrigin = await fetch(endpoint, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      Origin: "https://evil.example",
    },
    body: JSON.stringify(valid),
  });
  assert.equal(crossOrigin.status, 403);

  const invalidJson = await fetch(endpoint, {
    method: "POST",
    headers: jsonHeaders,
    body: "{bad json",
  });
  assert.equal(invalidJson.status, 400);

  const invalidFields = await fetch(endpoint, {
    method: "POST",
    headers: jsonHeaders,
    body: JSON.stringify({ ...valid, email: "not-an-email" }),
  });
  assert.equal(invalidFields.status, 400);

  const honeypot = await fetch(endpoint, {
    method: "POST",
    headers: jsonHeaders,
    body: JSON.stringify({ ...valid, _gotcha: "spam-bot" }),
  });
  assert.equal(honeypot.status, 200);
  assert.deepEqual(await honeypot.json(), { ok: true });
});

test("localized 404 page renders in Spanish", async () => {
  const { res, html } = await get("/es/does-not-exist");
  assert.equal(res.status, 404);
  assert.match(html, /<html[^>]*lang="es"/);
  assert.match(html, /Esta página no existe/);
  assert.match(html, /Volver/);
});
