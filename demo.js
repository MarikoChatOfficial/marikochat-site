(() => {
  'use strict';

  const platforms = {
    youtube: {label: 'YouTube', logo: 'brand-assets/youtube-play.png'},
    twitch: {label: 'Twitch', logo: 'brand-assets/twitch-glitch-white.svg'},
    vk: {label: 'VK Video Live', logo: 'brand-assets/vk-video-live-icon.png'}
  };

  const samples = {
    all: {
      title: 'Все чаты', subtitle: '3 площадки · примеры сообщений',
      rows: [
        {initial: 'М', name: 'Мира', text: 'Привет! Видно, что чат собран в одной ленте 👋', source: 'youtube'},
        {initial: 'К', name: 'kitten_tv', text: 'Фильтр помогает быстро найти нужный канал.', source: 'twitch'},
        {initial: 'А', name: 'Алексей', text: 'А у сообщения можно проверить источник?', source: 'vk'},
        {initial: 'Н', name: 'Nika', text: 'Да, рядом с каждым примером есть значок площадки ✨', source: 'youtube'}
      ]
    },
    youtube: {
      title: 'YouTube', subtitle: 'пример сообщений · канал YouTube',
      rows: [
        {initial: 'М', name: 'Мира', text: 'Привет! Видно, что чат собран в одной ленте 👋', source: 'youtube'},
        {initial: 'Н', name: 'Nika', text: 'Да, рядом с каждым примером есть значок площадки ✨', source: 'youtube'}
      ]
    },
    twitch: {
      title: 'Twitch', subtitle: 'пример сообщений · канал Twitch',
      rows: [
        {initial: 'К', name: 'kitten_tv', text: 'Фильтр помогает быстро найти нужный канал.', source: 'twitch'},
        {initial: 'Р', name: 'pixelfox', text: 'Удобно видеть источник рядом с сообщением 👀', source: 'twitch'}
      ]
    },
    vk: {
      title: 'VK Video Live', subtitle: 'пример сообщений · канал VK Video Live',
      rows: [
        {initial: 'А', name: 'Алексей', text: 'А у сообщения можно проверить источник?', source: 'vk'},
        {initial: 'Л', name: 'luna', text: 'В демо — да. Реальные действия зависят от интеграции.', source: 'vk'}
      ]
    }
  };

  const controls = [...document.querySelectorAll('[data-demo-platform]')];
  const title = document.querySelector('#demoChannelTitle');
  const subtitle = document.querySelector('#demoChannelSubtitle');
  const channelMark = document.querySelector('#demoChannelMark');
  const feed = document.querySelector('#demoMessages');

  if (!controls.length || !feed) return;

  function makeLogo(source, className) {
    const img = document.createElement('img');
    img.src = platforms[source].logo;
    img.alt = '';
    img.className = className || '';
    img.loading = 'lazy';
    img.decoding = 'async';
    return img;
  }

  function renderChannelMark(key) {
    if (!channelMark) return;
    channelMark.replaceChildren();
    if (key === 'all') {
      channelMark.classList.add('channel-mark-all');
      ['youtube', 'twitch', 'vk'].forEach(source => channelMark.append(makeLogo(source)));
    } else {
      channelMark.classList.remove('channel-mark-all');
      channelMark.append(makeLogo(key));
    }
  }

  function makeMessage(rowData, index) {
    const row = document.createElement('article');
    row.className = 'demo-message';
    row.setAttribute('role', 'listitem');
    row.style.animationDelay = `${Math.min(index, 4) * 70}ms`;

    const avatar = document.createElement('span');
    avatar.className = 'demo-avatar';
    avatar.textContent = rowData.initial;
    avatar.setAttribute('aria-hidden', 'true');

    const content = document.createElement('div');
    content.className = 'demo-message-content';

    const author = document.createElement('b');
    author.textContent = rowData.name;
    const message = document.createElement('span');
    message.className = 'message-text';
    message.textContent = ` ${rowData.text}`;

    const source = document.createElement('span');
    source.className = 'message-source';
    source.append(makeLogo(rowData.source));
    source.append(document.createTextNode(platforms[rowData.source].label));

    content.append(author, message, source);
    row.append(avatar, content);
    return row;
  }

  function render(key) {
    const selected = samples[key] ? key : 'all';
    const item = samples[selected];

    controls.forEach(control => {
      const isSelected = control.dataset.demoPlatform === selected;
      control.classList.toggle('is-selected', isSelected);
      control.setAttribute('aria-pressed', String(isSelected));
    });

    if (title) title.textContent = item.title;
    if (subtitle) subtitle.textContent = item.subtitle;
    renderChannelMark(selected);
    feed.replaceChildren(...item.rows.map(makeMessage));
  }

  controls.forEach(control => {
    control.addEventListener('click', () => render(control.dataset.demoPlatform));
  });

  render('all');
})();
