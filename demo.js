(() => {
  'use strict';

  const samples = {
    all: {
      title: 'Все чаты', subtitle: '3 площадки · пример ленты', mark: 'ALL', markClass: 'demo-all',
      rows: [
        ['М', 'Мария', 'Привет! Слышно хорошо 👋', 'YouTube'],
        ['К', 'kitten_tv', 'Классная тема оформления!', 'Twitch'],
        ['А', 'Алексей', 'Уже подключил VK, всё в одном окне', 'VK Live'],
        ['С', 'streamer', 'Спасибо, рад видеть всех здесь 💜', 'YouTube']
      ]
    },
    youtube: {
      title: 'YouTube · пример канала', subtitle: 'вымышленная лента', mark: 'YT', markClass: 'youtube',
      rows: [
        ['М', 'Мария', 'Привет! Слышно хорошо 👋', 'YouTube'],
        ['Д', 'den_stream', 'Отправил вопрос в чат', 'YouTube'],
        ['С', 'streamer', 'Спасибо, рад видеть всех здесь 💜', 'YouTube'],
        ['Н', 'Ника', 'Удачного эфира!', 'YouTube']
      ]
    },
    twitch: {
      title: 'Twitch · пример канала', subtitle: 'вымышленная лента', mark: 'T', markClass: 'twitch',
      rows: [
        ['К', 'kitten_tv', 'Классная тема оформления!', 'Twitch'],
        ['В', 'varya_live', 'Какой сегодня план?', 'Twitch'],
        ['С', 'streamer', 'Сейчас покажу новую функцию', 'Twitch'],
        ['П', 'pixelfox', 'Ждём 👀', 'Twitch']
      ]
    },
    vk: {
      title: 'VK Video Live · пример', subtitle: 'вымышленная лента', mark: 'VK', markClass: 'vk',
      rows: [
        ['А', 'Алексей', 'Уже подключил VK, всё в одном окне', 'VK Live'],
        ['Л', 'luna', 'Добрый вечер! ✨', 'VK Live'],
        ['С', 'streamer', 'Всем привет!', 'VK Live'],
        ['Р', 'roma', 'Удобно видеть все чаты вместе', 'VK Live']
      ]
    }
  };

  const controls = [...document.querySelectorAll('[data-demo-platform]')];
  const title = document.querySelector('#demoChannelTitle');
  const subtitle = document.querySelector('#demoChannelSubtitle');
  const mark = document.querySelector('#demoChannelMark');
  const feeds = [
    {element: document.querySelector('#demoMessages'), mini: false},
    {element: document.querySelector('#demoMessagesMirror'), mini: true}
  ].filter(feed => feed.element);

  if (!controls.length || !feeds.length) return;

  function makeMessage(rowData, mini) {
    const [initial, name, text, platform] = rowData;
    const row = document.createElement('div');
    row.className = mini ? 'mini-row' : 'demo-message';

    const avatar = document.createElement('span');
    avatar.className = mini ? 'mini-avatar' : 'demo-avatar';
    avatar.textContent = initial;

    const content = document.createElement('div');
    content.className = mini ? 'mini-text' : 'demo-message-content';

    const author = document.createElement('b');
    author.textContent = name;
    const message = document.createTextNode(` ${text}`);
    const source = document.createElement('small');
    source.className = mini ? 'mini-source' : 'demo-source';
    source.textContent = platform;

    content.append(author, message, source);
    row.append(avatar, content);
    return row;
  }

  function render(key) {
    const item = samples[key] || samples.all;

    controls.forEach(control => {
      const selected = control.dataset.demoPlatform === key;
      if (control.hasAttribute('aria-pressed')) {
        control.setAttribute('aria-pressed', String(selected));
      }
      control.classList.toggle('active', selected);
    });

    if (title) title.textContent = item.title;
    if (subtitle) subtitle.textContent = item.subtitle;
    if (mark) {
      mark.textContent = item.mark;
      mark.className = `demo-channel-mark ${item.markClass}`;
    }

    feeds.forEach(({element, mini}) => {
      element.replaceChildren(...item.rows.map(row => makeMessage(row, mini)));
    });
  }

  controls.forEach(control => {
    const activate = () => render(control.dataset.demoPlatform);
    control.addEventListener('click', activate);
    control.addEventListener('mouseenter', activate);
    control.addEventListener('focus', activate);
  });

  render('all');
})();
