(() => {
  'use strict';

  const $ = (id) => document.getElementById(id);
  const todos = (seletor, raiz = document) => [...raiz.querySelectorAll(seletor)];
  const raiz = document.documentElement;
  const calmo = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const cabeDividir = matchMedia('(min-width: 1000px)');
  const estreito = matchMedia('(max-width: 860px)');
  const escapa = (s) => s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
  const rolaAte = (el) => el.scrollIntoView({ behavior: calmo ? 'auto' : 'smooth', block: 'start' });

  /* ===== versão publicada: vem do bloco no topo do index.html ===== */
  const publicada = JSON.parse($('versao').textContent);
  const link = (sistema) => publicada.pasta + publicada[sistema].arquivo;
  const PLATAFORMA = { mac: 'macos_arm64', windows: 'windows_x64', linux: 'linux_deb' };

  /* ===== medição: só depois do aceite ===== */
  const GA_ID = 'G-46MS6G0S4M';
  const CHAVE = 'codeterm_cookie_consent';
  let medindo = false;

  function leEscolha() {
    try {
      return localStorage.getItem(CHAVE);
    } catch {
      return null;
    }
  }

  function liga() {
    if (medindo) return;
    medindo = true;
    window.dataLayer = window.dataLayer || [];
    window.gtag = function () {
      window.dataLayer.push(arguments);
    };
    window.gtag('js', new Date());
    window.gtag('config', GA_ID, { anonymize_ip: true });
    const s = document.createElement('script');
    s.async = true;
    s.src = 'https://www.googletagmanager.com/gtag/js?id=' + GA_ID;
    document.head.append(s);
  }

  const evento = (nome, dados) => medindo && window.gtag('event', nome, dados);

  (function pergunta() {
    const escolha = leEscolha();
    if (escolha === 'accepted') return liga();
    if (escolha === 'rejected') return;
    const aviso = $('aviso');
    aviso.hidden = false;
    /* a página reserva a altura do aviso: ele nunca fica por cima do conteúdo */
    const mede = () => raiz.style.setProperty('--aviso', aviso.offsetHeight + 'px');
    const olho = new ResizeObserver(mede);
    olho.observe(aviso, { box: 'border-box' });
    mede();
    const responde = (valor) => {
      try {
        localStorage.setItem(CHAVE, valor);
      } catch {
        /* sem armazenamento, a pergunta volta na próxima visita */
      }
      olho.disconnect();
      aviso.hidden = true;
      raiz.style.removeProperty('--aviso');
      if (valor === 'accepted') liga();
    };
    $('aceitar').onclick = () => responde('accepted');
    $('recusar').onclick = () => responde('rejected');
  })();

  document.addEventListener('click', (e) => {
    const a = e.target.closest('a[data-download-platform], a[data-track-cta]');
    if (!a) return;
    const { downloadPlatform: plataforma, trackCta: cta } = a.dataset;
    if (plataforma) {
      evento('code_terminal_download', { platform: plataforma, version: publicada.versao, link_url: a.href });
      evento('file_download', {
        file_name: plataforma,
        file_extension: /\.(tar\.gz|\w+)$/.exec(a.href)[1],
        link_url: a.href,
      });
    } else {
      const nome = cta === 'header_contato' && estreito.matches ? 'mobile_contato' : cta;
      evento('cta_click', { cta: nome, destination: a.href });
    }
  });

  /* ===== botão principal no sistema de quem visita ===== */
  function descobreSistema() {
    const ua = navigator.userAgent;
    if (/Android|iPhone|iPad/.test(ua) || (/Mac/.test(ua) && navigator.maxTouchPoints > 1)) return null;
    if (/Windows/.test(ua)) return 'windows';
    return /Linux|X11/.test(ua) ? 'linux' : 'mac';
  }
  const meu = descobreSistema();
  const abreSistema = (s) => todos('#sis details').forEach((d) => (d.open = d.dataset.s === s));
  {
    const cta = $('cta');
    const texto = cta.firstElementChild;
    if (meu) {
      cta.href = link(meu);
      cta.dataset.downloadPlatform = PLATAFORMA[meu];
      const { nome } = publicada[meu];
      texto.textContent = 'Baixar para ' + (estreito.matches ? nome.split(' ')[0] : nome);
      abreSistema(meu);
    } else {
      cta.href = '#baixar';
      delete cta.dataset.downloadPlatform;
      texto.textContent = 'Ver os downloads';
    }
  }

  /* ===== arte: o símbolo em 3D desenhado com letras ===== */
  const tela = $('arte');
  const inicio = $('inicio');
  const pincel = tela.getContext('2d');
  const RAMPA = ' .:-=+*oxX%#@@';
  const pontos = [];
  let W, H, cw, ch, colunas, linhas, densidade;
  let topoArte = 262;
  let ondas = [];
  let letras = 'code';
  let angulo = -0.5;
  let ultimo = 0;
  let visivel = true;
  let pedido = 0;
  const mira = { x: 0, y: 0, ax: 0, ay: 0 };

  /* o traço do símbolo vira uma nuvem de pontos com profundidade e direção da face */
  (function malha() {
    const N = 150;
    const c = document.createElement('canvas');
    c.width = c.height = N;
    const x = c.getContext('2d', { willReadFrequently: true });
    x.scale(N / 100, N / 100);
    x.lineCap = x.lineJoin = 'round';
    x.strokeStyle = '#f00';
    x.lineWidth = 9.5;
    x.stroke(new Path2D('M82 32L50 14 18 32v36l32 18 32-18'));
    x.strokeStyle = '#0f0';
    x.lineWidth = 8.5;
    x.stroke(new Path2D('M38 36l16 14-16 14M63 63h15'));
    const d = x.getImageData(0, 0, N, N).data;
    const cor = (i, j) => {
      if (i < 0 || j < 0 || i >= N || j >= N) return 0;
      const o = (j * N + i) * 4;
      if (d[o + 3] <= 120) return 0;
      return d[o + 1] > 120 ? 2 : 1;
    };
    const vazio = (i, j) => (cor(i, j) ? 0 : 1);
    for (let j = 0; j < N; j++) {
      for (let i = 0; i < N; i++) {
        const v = cor(i, j);
        if (!v) continue;
        const X = (i - N / 2) / (N / 2);
        const Y = (j - N / 2) / (N / 2);
        const z = v === 2 ? 0.17 : 0.12;
        pontos.push([X, Y, z, 0, 0, 1, v], [X, Y, -z, 0, 0, -1, v]);
        const gx = vazio(i + 1, j) - vazio(i - 1, j);
        const gy = vazio(i, j + 1) - vazio(i, j - 1);
        if (!gx && !gy) continue;
        const L = Math.hypot(gx, gy);
        for (let q = -z; q <= z; q += 0.03) pontos.push([X, Y, q, gx / L, gy / L, 0, v]);
      }
    }
  })();

  /* o símbolo fica acima do texto só no celular e na tela dividida; no resto, ao lado */
  const acima = () => estreito.matches || (W < 861 && raiz.classList.contains('dividido'));

  function mede() {
    const r = tela.getBoundingClientRect();
    densidade = Math.min(2, devicePixelRatio || 1);
    W = r.width;
    H = r.height;
    tela.width = W * densidade;
    tela.height = H * densidade;
    cw = W < 560 ? 5 : 7.2;
    ch = W < 560 ? 8.6 : 12.4;
    colunas = Math.ceil(W / cw);
    linhas = Math.ceil(H / ch);
    topoArte = Math.min(W * 0.64, 262, parseFloat(getComputedStyle(tela.nextElementSibling).paddingTop) || 262);
  }

  function enquadra() {
    if (acima()) return { x: W * 0.5, y: topoArte * 0.52 + 4, s: Math.min(W * 0.355, 136, topoArte * 0.55) };
    const medio = W < 1000;
    return { x: W * (medio ? 0.8 : 0.77), y: H * 0.49, s: Math.min(W * (medio ? 0.23 : 0.262), H * 0.46) };
  }

  function projeta() {
    const total = colunas * linhas;
    const fundo = new Float32Array(total).fill(-9);
    const luz = new Float32Array(total);
    const id = new Uint8Array(total);
    /* celular baixo: o espaço fica para o texto e o botão */
    if (acima() && topoArte < 70) return { luz, id };
    const { x: cx, y: cy, s } = enquadra();
    const a = Math.sin(angulo) * 0.72 + mira.ax * 0.6;
    const b = -0.16 + mira.ay * 0.45;
    const ca = Math.cos(a), sa = Math.sin(a), cb = Math.cos(b), sb = Math.sin(b);
    for (const p of pontos) {
      const x = p[0] * ca + p[2] * sa;
      const z0 = -p[0] * sa + p[2] * ca;
      const y = p[1] * cb - z0 * sb;
      const z = p[1] * sb + z0 * cb;
      const k = 3.2 / (3.2 - z);
      const i = Math.trunc((cx + x * s * k) / cw);
      const j = Math.trunc((cy + y * s * k) / ch);
      if (i < 0 || j < 0 || i >= colunas || j >= linhas) continue;
      const o = j * colunas + i;
      if (z <= fundo[o]) continue;
      fundo[o] = z;
      const nx = p[3] * ca + p[5] * sa;
      const nz0 = -p[3] * sa + p[5] * ca;
      const ny = p[4] * cb - nz0 * sb;
      const nz = p[4] * sb + nz0 * cb;
      luz[o] = p[5]
        ? Math.max(0.5, nz * 1.02 - Math.abs(nx) * 0.12 - ny * 0.25)
        : Math.max(0.06, (nx * -0.5 - ny * 0.6) * 0.42 + 0.1);
      id[o] = p[6];
    }
    return { luz, id };
  }

  function forcaDaOnda(x, y) {
    let v = 0;
    for (const o of ondas) {
      const d = Math.abs(Math.hypot(x - o.x, y - o.y) - o.r);
      if (d < 34) v = Math.max(v, (1 - d / 34) * o.f);
    }
    return v;
  }

  function desenha() {
    const { luz, id } = projeta();
    const estilo = getComputedStyle(raiz);
    const tinta = estilo.getPropertyValue('--tx').trim();
    const acento = estilo.getPropertyValue('--ac').trim();
    const camadas = [[], [], []];
    for (let j = 0; j < linhas; j++) {
      for (let i = 0; i < colunas; i++) {
        const o = j * colunas + i;
        if (id[o]) {
          const l = luz[o];
          camadas[id[o]].push([i, j, RAMPA[Math.min(RAMPA.length - 1, 1 + Math.trunc(l * 12.4))], l]);
        } else if (ondas.length) {
          const v = forcaDaOnda(i * cw, j * ch);
          if (v > 0.12) camadas[0].push([i, j, letras[(i * 7 + j * 13) % letras.length], v]);
        }
      }
    }
    pincel.setTransform(densidade, 0, 0, densidade, 0, 0);
    pincel.clearRect(0, 0, W, H);
    pincel.font = `700 ${ch}px "Sometype Mono",monospace`;
    pincel.textBaseline = 'top';
    const pinta = (camada, cor, alfa) => {
      pincel.fillStyle = cor;
      for (const [i, j, letra, v] of camada) {
        pincel.globalAlpha = alfa(v);
        pincel.fillText(letra, i * cw, j * ch);
      }
    };
    pinta(camadas[0], acento, (v) => v * 0.55);
    pinta(camadas[1], tinta, (v) => (v < 0.45 ? 0.38 + v * 0.5 : 0.7 + Math.min(0.3, v * 0.3)));
    pinta(camadas[2], acento, (v) => (v < 0.45 ? 0.42 + v * 0.5 : 1));
    pincel.globalAlpha = 1;
    ondas.forEach((o) => {
      o.r += 15;
      o.f *= 0.972;
    });
    ondas = ondas.filter((o) => o.f > 0.1);
  }

  function quadro(t) {
    pedido = 0;
    if (t - ultimo >= 31) {
      const dt = Math.min(60, t - ultimo);
      ultimo = t;
      mira.ax += (mira.x - mira.ax) * 0.07;
      mira.ay += (mira.y - mira.ay) * 0.07;
      angulo += dt * 0.00042;
      desenha();
    }
    anima();
  }
  function anima() {
    if (!pedido && visivel && !document.hidden && !calmo) pedido = requestAnimationFrame(quadro);
  }
  function onda(x, y, texto) {
    if (calmo || !visivel) return;
    if (texto) letras = texto;
    ondas.push({ x, y, r: 0, f: 1 });
    if (ondas.length > 6) ondas.shift();
  }

  mede();
  desenha();
  document.fonts.load('700 12px "Sometype Mono"').then(() => {
    desenha();
    onda(acima() ? W / 2 : W * 0.765, H * 0.45, 'code>_');
  });
  anima();
  new IntersectionObserver((e) => {
    visivel = e[0].isIntersecting;
    anima();
  }).observe(tela);
  document.addEventListener('visibilitychange', anima);
  new ResizeObserver(() => {
    mede();
    desenha();
  }).observe(tela);
  const noCanvas = (e) => {
    const r = tela.getBoundingClientRect();
    return { x: e.clientX - r.left, y: e.clientY - r.top, r };
  };
  inicio.addEventListener('pointermove', (e) => {
    const { x, y, r } = noCanvas(e);
    mira.x = (x / r.width) * 2 - 1.4;
    mira.y = (y / r.height) * 2 - 1;
  });
  inicio.addEventListener('pointerdown', (e) => {
    const { x, y } = noCanvas(e);
    onda(x, y);
  });

  /* ===== títulos digitados quando entram na tela (o texto já está no HTML) ===== */
  if (!calmo) {
    const olho = new IntersectionObserver(
      (itens) =>
        itens.forEach(({ isIntersecting, target }) => {
          if (!isIntersecting) return;
          olho.unobserve(target);
          const n = target.textContent.length;
          target.animate([{ clipPath: 'inset(-20% 100% -20% 0)' }, { clipPath: 'inset(-20% 0 -20% 0)' }], {
            duration: n * 42,
            easing: `steps(${n})`,
          });
        }),
      { threshold: 0.6 }
    );
    todos('.dg').forEach((d) => olho.observe(d));
  }

  /* ===== demonstração dos painéis ===== */
  const CONTEUDO = [
    ['shell', '<b>~/api-pagamentos (main)</b>\n❯ cargo test --workspace\n<i>   Compiling api-pagamentos v1.2.0</i>\n<i>    Finished test profile</i>\n<b>ok</b> 142 tests passed in 1.8s\n❯ '],
    ['git', '<b>~/api-pagamentos (main)</b>\n❯ git status -sb\n## main\n<u> M</u> src/terminal/tabs.rs\n<u> M</u> src/api.rs\n<b>??</b> tests/projetos.rs\n❯ '],
    ['logs', '❯ docker compose logs -f worker\n<i>19:02:11</i> worker ready\n<i>19:02:11</i> 0 pending jobs\n<i>19:02:14</i> job recebido\n<i>19:02:15</i> job concluído'],
    ['claude-code', '<b>claude-code</b>\nLi src/terminal/tabs.rs.\nPosso separar o foco do painel\nem uma função própria.\n<u>Aguardando aprovação</u>'],
    ['infra', '<b>~/infra (main)</b>\n❯ docker compose ps --services\npostgres\nredis\nworker\n❯ '],
    ['site', '<b>~/site-institucional (main)</b>\n❯ npm run dev\n<i>pronto em http://localhost:3000</i>\n❯ '],
  ];
  let proximoId = 1;
  const painel = (k) => ({ k, id: proximoId++ });
  const ABAS = [
    { nome: 'api-pagamentos', arvore: { d: 'h', r: 0.55, a: painel(0), b: painel(1) } },
    { nome: 'site-institucional', arvore: painel(5) },
    { nome: 'infra', arvore: painel(4) },
  ];
  const area = $('arv');
  const jaVistos = new Set();
  let atual = 0;
  let foco = ABAS[0].arvore.a.id;
  let proximoConteudo = 2;

  const folhas = (n) => (n.d ? [...folhas(n.a), ...folhas(n.b)] : [n]);
  const plural = (n, um, varios) => `${n} ${n > 1 ? varios : um}`;

  function troca(n, id, f) {
    if (!n.d) return n.id === id ? f(n) : n;
    n.a = troca(n.a, id, f);
    n.b = troca(n.b, id, f);
    if (!n.a) return n.b;
    return n.b ? n : n.a;
  }

  function criaPainel(n) {
    const [nome, texto] = CONTEUDO[n.k];
    const novo = !jaVistos.has(n.id);
    jaVistos.add(n.id);
    const d = document.createElement('div');
    d.className = 'pn' + (n.id === foco ? ' foco' : '');
    d.dataset.id = n.id;
    if (!novo) d.style.animation = 'none';
    const linhasHtml = texto
      .split('\n')
      .map((l, i) => `<span class="l" style="--n:${i}${novo ? '' : ';animation:none'}">${l}</span>`)
      .join('');
    d.innerHTML = `<header><span>${nome}</span></header><pre tabindex="0" role="group" aria-label="Painel ${nome}">${linhasHtml}</pre>`;
    const escolhe = () => {
      if (foco === n.id) return;
      foco = n.id;
      todos('.pn', area).forEach((x) => x.classList.toggle('foco', x === d));
      atualizaBotoes();
    };
    d.onpointerdown = escolhe;
    d.lastElementChild.onfocus = escolhe;
    return d;
  }

  function monta(n) {
    if (!n.d) return criaPainel(n);
    const grupo = document.createElement('div');
    grupo.className = 'no ' + n.d;
    const divisor = document.createElement('div');
    divisor.className = 'div';
    const a = monta(n.a);
    const b = monta(n.b);
    a.style.flexGrow = n.r;
    b.style.flexGrow = 1 - n.r;
    grupo.append(a, divisor, b);
    return grupo;
  }

  /* só divide onde sobra espaço para ler: primeiro o painel em foco, senão o maior */
  function ondeCabe(direcao) {
    if (folhas(ABAS[atual].arvore).length > 5) return null;
    const minimo = { h: estreito.matches ? 96 : 150, v: estreito.matches ? 88 : 96 }[direcao];
    const cabem = todos('.pn', area)
      .map((el) => {
        const r = el.getBoundingClientRect();
        return { id: Number(el.dataset.id), lado: direcao === 'h' ? r.width : r.height, area: r.width * r.height };
      })
      .filter((x) => x.lado / 2 >= minimo)
      .sort((x, y) => y.area - x.area);
    const alvo = cabem.find((x) => x.id === foco) || cabem[0];
    return alvo ? alvo.id : null;
  }

  const botao = (acao) => document.querySelector(`[data-j=${acao}]`);
  function atualizaBotoes() {
    botao('h').setAttribute('aria-disabled', ondeCabe('h') === null);
    botao('v').setAttribute('aria-disabled', ondeCabe('v') === null);
    botao('x').setAttribute('aria-disabled', folhas(ABAS[atual].arvore).length < 2);
  }

  function mostraPaineis() {
    const { nome, arvore } = ABAS[atual];
    area.replaceChildren(monta(arvore));
    $('jn').textContent = nome;
    $('abp').textContent = plural(folhas(arvore).length, 'aberto', 'abertos');
    todos('#jt button').forEach((b, i) => {
      b.setAttribute('aria-pressed', i === atual);
      b.lastElementChild.textContent = plural(folhas(ABAS[i].arvore).length, 'painel', 'painéis');
    });
    atualizaBotoes();
  }

  function divide(direcao) {
    const alvo = ondeCabe(direcao);
    if (alvo === null) return;
    const novo = painel(proximoConteudo++ % CONTEUDO.length);
    ABAS[atual].arvore = troca(ABAS[atual].arvore, alvo, (n) => ({ d: direcao, r: 0.5, a: n, b: novo }));
    foco = novo.id;
    mostraPaineis();
  }

  const ACOES = {
    h: () => divide('h'),
    v: () => divide('v'),
    x: () => {
      const aba = ABAS[atual];
      if (folhas(aba.arvore).length < 2) return;
      aba.arvore = troca(aba.arvore, foco, () => null);
      foco = folhas(aba.arvore)[0].id;
      mostraPaineis();
    },
    letra: () => botao('letra').setAttribute('aria-pressed', $('jan').classList.toggle('letra')),
  };
  todos('[data-j]').forEach((b) => (b.onclick = ACOES[b.dataset.j]));
  todos('#jt button').forEach((b, i) => {
    b.onclick = () => {
      atual = i;
      foco = folhas(ABAS[i].arvore)[0].id;
      mostraPaineis();
    };
  });
  mostraPaineis();
  new ResizeObserver(atualizaBotoes).observe(area);

  /* demonstra sozinho uma vez */
  if (!calmo) {
    const olho = new IntersectionObserver(
      (e) => {
        if (!e[0].isIntersecting) return;
        olho.disconnect();
        setTimeout(() => {
          if (proximoConteudo !== 2 || atual !== 0 || !ABAS[0].arvore.d) return;
          foco = ABAS[0].arvore.b.id;
          divide('v');
        }, 900);
      },
      { threshold: 0.45 }
    );
    olho.observe($('jan'));
  }

  /* ===== demonstração da sessão persistente ===== */
  const palco = $('palco');
  const registro = $('logs');
  const pulso = $('puls');
  const FATOS = ['job recebido', 'job concluído', 'fila vazia', 'job recebido', 'imagem processada', 'job concluído'];
  let totalLinhas = 1;
  let novas = 0;
  let relogio = 19 * 3600 + 2 * 60 + 11;
  let palcoVisivel = false;
  const fechada = () => palco.classList.contains('fech');

  function novaLinha() {
    relogio += 3;
    totalLinhas++;
    const hora = [relogio / 3600, (relogio / 60) % 60, relogio % 60]
      .map((x) => String(Math.trunc(x)).padStart(2, '0'))
      .join(':');
    const s = document.createElement('span');
    s.innerHTML = `<i>${hora}</i> ${FATOS[totalLinhas % FATOS.length]}`;
    if (fechada()) {
      s.className = 'nv';
      novas++;
      $('vz').textContent = `A janela está fechada. O processo não: ${plural(novas, 'linha nova', 'linhas novas')}.`;
    }
    registro.append(s);
    while (registro.children.length > 40) registro.children[1].remove();
    $('cont').textContent = plural(totalLinhas, 'linha', 'linhas');
    pulso.classList.add('bate');
  }
  pulso.addEventListener('animationend', () => pulso.classList.remove('bate'));
  for (let i = 0; i < 5; i++) novaLinha();
  new IntersectionObserver((e) => (palcoVisivel = e[0].isIntersecting)).observe(palco);
  /* com movimento reduzido, as linhas só chegam enquanto a janela está fechada */
  setInterval(() => {
    if (palcoVisivel && !document.hidden && (!calmo || fechada())) novaLinha();
  }, 1100);
  $('fechar').onclick = () => {
    novas = 0;
    todos('.nv', registro).forEach((x) => (x.className = ''));
    $('vz').textContent = 'A janela está fechada. O processo não.';
    palco.classList.add('fech');
    $('abrir').focus({ preventScroll: true });
  };
  $('abrir').onclick = () => {
    palco.classList.remove('fech');
    $('fechar').focus({ preventScroll: true });
  };

  /* ===== demonstração dos agentes e do SSH ===== */
  const ICONES = {
    espera: '<path d="M3 3h20v20H3z" fill="var(--er)"/><path d="M13 7v8M13 18v3" stroke="#06281F" stroke-width="3.5"/>',
    ok: '<path d="M3 13l7 7L23 5" fill="none" stroke="currentColor" stroke-width="4"/>',
    livre: '<circle cx="13" cy="13" r="8" fill="none" stroke="currentColor" stroke-width="4"/>',
    nao: '<path d="M5 5l16 16M21 5L5 21" stroke="currentColor" stroke-width="4"/>',
  };
  const BUSCA_SSH = '<b>Conectar via SSH</b>\n\nHosts do seu ~/.ssh/config:';
  const claude = {
    estado: 'espera',
    detalhe: 'aguardando aprovação em feat/checkout',
    texto:
      '<b>claude-code</b> em feat/checkout\n\nO teste de frete falha quando o CEP vem com hífen.\n\n<u>- let cep = entrada;</u>\n<b>+ let cep = entrada.replace(\'-\', "");</b>\n\nPosso aplicar em src/checkout.rs?',
    botoes: [
      ['Sim, aplicar', () => responde(true)],
      ['Não', () => responde(false)],
    ],
  };
  const codex = {
    estado: 'ok',
    detalhe: 'testes concluídos sem falhas',
    texto: '<b>codex-cli</b>\n\nRodei os testes depois da mudança.\nNenhuma falha.\n\n❯ ',
  };
  const ssh = { estado: 'livre', detalhe: 'hosts do seu ~/.ssh/config', texto: BUSCA_SSH };
  ssh.hosts = ['homologacao', 'producao'].map((h) => [h, () => conecta(h)]);
  const AGENTES = [claude, codex, ssh];
  let agente = 0;

  function fazBotoes(classe, lista) {
    const d = document.createElement('div');
    d.className = classe;
    d.append(
      ...lista.map(([texto, acao], i) => {
        const b = document.createElement('button');
        b.type = 'button';
        b.className = i ? 'n' : 's';
        b.textContent = texto;
        b.onclick = acao;
        return b;
      })
    );
    return d;
  }

  function mostraAgentes() {
    todos('#agl button').forEach((b, i) => {
      const { estado, detalhe } = AGENTES[i];
      b.setAttribute('aria-pressed', i === agente);
      const icone = b.querySelector('svg');
      icone.setAttribute('class', 'st ' + estado);
      icone.innerHTML = ICONES[estado];
      b.querySelector('small').textContent = detalhe;
    });
    const { texto, botoes, hosts } = AGENTES[agente];
    const caixa = $('agp');
    caixa.innerHTML = `<pre tabindex="-1">${texto}</pre>`;
    if (hosts) caixa.append(fazBotoes('hs', hosts));
    if (botoes) caixa.append(fazBotoes('sn', botoes));
    const espera = claude.estado === 'espera';
    $('sino').hidden = !espera;
    $('aba').textContent = espera ? '1 espera por você' : 'ninguém esperando';
  }
  function mudaAgente(alvo, mudancas) {
    Object.assign(alvo, mudancas);
    mostraAgentes();
    $('agp').firstChild.focus({ preventScroll: true });
  }
  function responde(sim) {
    mudaAgente(claude, {
      estado: sim ? 'ok' : 'nao',
      detalhe: sim ? 'aplicado, testes passando' : 'recusado, nada foi mudado',
      texto:
        claude.texto +
        (sim ? '\n\n<b>❯ sim</b>\nAplicado. Teste de frete passando.' : '\n\n<u>❯ não</u>\nTudo bem. Nada foi mudado.'),
      botoes: null,
    });
  }
  function conecta(host) {
    const { hosts } = ssh;
    mudaAgente(ssh, {
      estado: 'ok',
      detalhe: `${host}, aberto em uma aba`,
      texto: `❯ ssh ${host}\n<b>conectado</b>\n\n${host} ❯ `,
      hosts: null,
      botoes: [
        ['Escolher outro host', () =>
          mudaAgente(ssh, { estado: 'livre', detalhe: 'hosts do seu ~/.ssh/config', texto: BUSCA_SSH, hosts, botoes: null })],
      ],
    });
  }
  todos('#agl button').forEach((b, i) => {
    b.onclick = () => {
      agente = i;
      mostraAgentes();
    };
  });
  mostraAgentes();

  /* ===== copiar comando ===== */
  todos('.cmd button').forEach((b) => {
    b.onclick = async () => {
      const codigo = b.previousElementSibling;
      try {
        await navigator.clipboard.writeText(codigo.textContent);
        b.textContent = 'Copiado';
      } catch {
        getSelection().selectAllChildren(codigo);
        b.textContent = 'Selecionado';
      }
      setTimeout(() => (b.textContent = 'Copiar'), 2000);
    };
  });

  /* ===== barra das abas ===== */
  const lateral = $('lat');
  const botaoAbas = $('mab');
  function gaveta(aberta) {
    lateral.classList.toggle('on', aberta);
    botaoAbas.setAttribute('aria-expanded', aberta);
    $('pagina').inert = $('rodape').inert = aberta;
  }
  botaoAbas.onclick = () => gaveta(!lateral.classList.contains('on'));
  lateral.addEventListener('click', (e) => {
    if (e.target.closest('a, .util button')) gaveta(false);
  });
  estreito.addEventListener('change', () => gaveta(false));

  /* a aba acesa acompanha a rolagem */
  const abas = todos('#abas a');
  const secoes = abas.map((a) => document.querySelector(a.hash));
  let marcando = 0;
  function acende() {
    marcando = 0;
    const linha = innerHeight * 0.4;
    const k = secoes.findLastIndex((s) => s.getBoundingClientRect().top < linha);
    abas.forEach((a, i) => (i === Math.max(0, k) ? a.setAttribute('aria-current', 'true') : a.removeAttribute('aria-current')));
  }
  addEventListener(
    'scroll',
    () => {
      if (!marcando) marcando = requestAnimationFrame(acende);
    },
    { passive: true }
  );
  acende();

  /* ===== prompt ===== */
  const campo = $('pi');
  const log = $('log');
  const sessao = $('ses');
  const historico = [];
  let posicao = 0;
  const AJUDA = [
    ['ajuda', 'mostra esta lista'],
    ['recursos', 'painéis, sessões e agentes'],
    ['dividir', 'divide esta página em duas; de novo, desfaz'],
    ['fechar', 'volta à página inteira'],
    ['tema', 'claro ou escuro'],
    ['baixar', 'ou: baixar mac, windows, linux'],
    ['agentes', 'quem está esperando resposta'],
    ['sobre', 'quem fez'],
    ['licença', 'os termos do código'],
    ['limpar', 'apaga esta sessão'],
  ];
  const ajudaAtual = () => AJUDA.filter(([nome]) => nome !== 'dividir' || cabeDividir.matches);
  const semAcento = (s) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '');
  const dividida = () => raiz.classList.contains('dividido');
  const atalho = (nome) => `<button type="button" class="lk" data-c="${nome}">${nome}</button>`;

  function mostraSessao(aberta) {
    /* o foco não pode ficar preso no painel que vai sumir */
    if (!aberta && sessao.contains(document.activeElement)) {
      if (estreito.matches) document.activeElement.blur();
      else campo.focus({ preventScroll: true });
    }
    sessao.classList.toggle('on', aberta);
  }
  function divideTela(sim) {
    raiz.classList.toggle('dividido', sim);
    todos('button[data-c=dividir]').forEach((b) => b.setAttribute('aria-pressed', sim));
  }
  /* botão "fechar", Esc e os comandos fechar e dividir (de novo) passam por aqui */
  function fechaTudo() {
    divideTela(false);
    mostraSessao(false);
  }

  function diz(pergunta, html) {
    const d = document.createElement('div');
    d.innerHTML = `<div class="q">${escapa(pergunta)}</div><div class="r">${html}</div>`;
    log.append(d);
    while (log.children.length > 30) log.firstChild.remove();
    mostraSessao(true);
    /* respostas longas começam pelo começo */
    log.scrollTop = d.offsetTop - log.offsetTop;
  }
  const vai = (pergunta, id, resposta) => {
    if (estreito.matches) mostraSessao(false);
    else diz(pergunta, resposta);
    rolaAte($(id));
  };

  function trocaTema(q, arg) {
    const claro = arg ? arg.startsWith('cl') : raiz.dataset.tema !== 'claro';
    raiz.dataset.tema = claro ? 'claro' : 'escuro';
    document.querySelector('meta[name=theme-color]').content = claro ? '#D8EBD3' : '#041C15';
    if (!pedido) desenha();
    if (sessao.classList.contains('on') || arg) diz(q, `Tema ${claro ? 'claro' : 'escuro'}.`);
  }

  const NOMES = [
    [/mac|apple/, 'mac'],
    [/win/, 'windows'],
    [/lin|deb|ubuntu/, 'linux'],
  ];
  function baixar(q, arg) {
    const s = arg ? (NOMES.find(([re]) => re.test(arg)) || [])[1] : meu || 'mac';
    if (!s) return diz(q, `<div class="err">Não há pacote para “${escapa(arg)}”. Tente mac, windows ou linux.</div>`);
    abreSistema(s);
    vai(
      q,
      'baixar',
      `<div class="cartao">Versão ${publicada.versao} para ${publicada[s].nome}.<br><a href="${link(s)}" data-download-platform="${PLATAFORMA[s]}">Baixar o arquivo</a></div>`
    );
  }

  const COMANDOS = {
    ajuda: (q) =>
      diz(q, `<table>${ajudaAtual().map(([nome, faz]) => `<tr><td>${atalho(nome)}</td><td>${faz}</td></tr>`).join('')}</table>`),
    baixar,
    recursos: (q) => vai(q, 'paineis', 'Painéis divididos, sessões que continuam no Linux e avisos de agentes. Abri a demonstração.'),
    sessoes: (q) => vai(q, 'sessoes', 'Feche a janela da demonstração e abra de novo.'),
    agentes: (q) =>
      vai(q, 'agentes', claude.estado === 'espera' ? 'O claude-code está parado, esperando a sua resposta.' : 'Ninguém está esperando por você.'),
    dividir: (q) => {
      if (dividida()) return fechaTudo();
      if (!cabeDividir.matches) return diz(q, 'Para dividir a página, abra em uma janela com 1000 px de largura ou mais.');
      divideTela(true);
      diz(q, `Página dividida. As respostas ficam neste painel e a página continua ao lado. Para juntar de novo: ${atalho('dividir')}, ${atalho('fechar')} ou a tecla Esc.`);
    },
    fechar: fechaTudo,
    tema: trocaTema,
    sobre: (q) => vai(q, 'sobre', 'Criado por Diogo Costa Santos e publicado pela Código Central.'),
    licenca: (q) => diz(q, 'GNU GPL v3 ou posterior. Você pode usar, estudar, mudar e redistribuir, mantendo a mesma licença.'),
    inicio: () => {
      if (!dividida()) mostraSessao(false);
      rolaAte(inicio);
    },
    github: (q) => diz(q, '<div class="cartao"><a href="https://github.com/codigocentral/code-terminal">codigocentral/code-terminal</a></div>'),
    limpar: () => {
      log.textContent = '';
      if (!dividida()) mostraSessao(false);
    },
    sudo: (q) => diz(q, '<div class="err">Aqui você já manda. Pode tirar o sudo.</div>'),
    git: (q) => diz(q, `Esse roda no aplicativo. Aqui eu só respondo pelos comandos da página: ${atalho('ajuda')}.`),
  };
  const APELIDOS = {
    help: 'ajuda', '?': 'ajuda', ls: 'ajuda', download: 'baixar', instalar: 'baixar', paineis: 'recursos',
    persistir: 'sessoes', ssh: 'agentes', split: 'dividir', exit: 'fechar', sair: 'fechar', theme: 'tema',
    whoami: 'sobre', license: 'licenca', cd: 'inicio', clear: 'limpar', cargo: 'git', docker: 'git', npm: 'git',
  };

  function roda(texto) {
    const q = texto.trim();
    if (!q) return;
    historico.push(q);
    posicao = historico.length;
    onda(W * 0.3, H, q);
    const [c, arg] = semAcento(q.toLowerCase()).split(/\s+/);
    const nome = Object.hasOwn(APELIDOS, c) ? APELIDOS[c] : c;
    if (Object.hasOwn(COMANDOS, nome)) return COMANDOS[nome](q, arg);
    const perto = ajudaAtual().find(([n]) => semAcento(n).startsWith(c.slice(0, 3)));
    const dica = perto ? `Você quis dizer ${atalho(perto[0])}?` : `Escreva ${atalho('ajuda')} para ver a lista.`;
    diz(q, `<div class="err">Não conheço “${escapa(q)}”.</div><div class="r">${dica}</div>`);
  }

  $('pf').addEventListener('submit', (e) => {
    e.preventDefault();
    const { value } = campo;
    campo.value = '';
    roda(value);
  });
  campo.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowUp' || e.key === 'ArrowDown') {
      if (!historico.length) return;
      e.preventDefault();
      posicao = Math.max(0, Math.min(historico.length, posicao + (e.key === 'ArrowUp' ? -1 : 1)));
      campo.value = historico[posicao] || '';
    } else if (e.key === 'Tab' && !e.shiftKey && campo.value) {
      const achado = ajudaAtual().find(([n]) => semAcento(n).startsWith(semAcento(campo.value.toLowerCase())));
      if (achado && achado[0] !== campo.value) {
        e.preventDefault();
        campo.value = achado[0];
      }
    } else if (e.key.length === 1) {
      onda(Math.random() * W, H, e.key);
    }
  });
  document.addEventListener('click', (e) => {
    const b = e.target.closest('[data-c]');
    if (b) roda(b.dataset.c);
  });
  $('sx').onclick = fechaTudo;
  cabeDividir.addEventListener('change', () => {
    if (!cabeDividir.matches && dividida()) fechaTudo();
  });

  addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      if (lateral.classList.contains('on')) {
        gaveta(false);
        botaoAbas.focus();
      } else fechaTudo();
      return;
    }
    /* começar a digitar em qualquer lugar da página leva ao prompt */
    if (e.metaKey || e.ctrlKey || e.altKey || !/^[a-z/]$/i.test(e.key)) return;
    if (e.target.closest('input, button, a, pre, summary, .log')) return;
    if (e.key === '/') e.preventDefault();
    campo.focus();
  });

  /* sugestões que se digitam sozinhas no prompt vazio */
  if (!calmo) {
    const sugestoes = ['escreva ajuda', 'dividir', 'tema claro', 'baixar linux', 'sobre'];
    const espera = (ms) => new Promise((ok) => setTimeout(ok, ms));
    const falso = $('fan');
    (async () => {
      let i = 0;
      for (;;) {
        await espera(2600);
        if (document.hidden || campo.value) continue;
        const lista = sugestoes.filter((s) => s !== 'dividir' || cabeDividir.matches);
        i = (i + 1) % lista.length;
        while (falso.textContent) {
          falso.textContent = falso.textContent.slice(0, -1);
          await espera(22);
        }
        for (const letra of lista[i]) {
          falso.textContent += letra;
          await espera(58);
        }
      }
    })();
  }
})();
