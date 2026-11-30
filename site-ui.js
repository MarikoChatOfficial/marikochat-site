(() => {
  'use strict';

  const sceneLayers = [...document.querySelectorAll('[data-scene-video]')];
  const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const saveData = Boolean(navigator.connection && navigator.connection.saveData);

  if (sceneLayers.length && !reduceMotion && !saveData) {
    const fadeMs = 1700;
    const fadeLeadSeconds = fadeMs / 1000 + 0.25;
    let activeIndex = Math.max(0, sceneLayers.findIndex(video => video.classList.contains('is-active')));
    let transitioning = false;
    let sceneFailed = false;

    sceneLayers.forEach(video => {
      video.muted = true;
      video.playsInline = true;
      video.loop = false;
      video.addEventListener('timeupdate', checkLoopPoint);
      video.addEventListener('ended', () => startCrossfade(true));
      video.addEventListener('error', () => {
        if (video === sceneLayers[activeIndex]) showStaticBackdrop();
      });
    });

    function showStaticBackdrop() {
      sceneFailed = true;
      sceneLayers.forEach(video => {
        video.pause();
        video.classList.remove('is-active');
      });
    }

    function checkLoopPoint() {
      if (sceneFailed || transitioning || this !== sceneLayers[activeIndex]) return;
      if (!Number.isFinite(this.duration) || this.duration < 5) return;
      if (this.currentTime >= this.duration - fadeLeadSeconds) startCrossfade(false);
    }

    function startCrossfade(force) {
      if (sceneFailed || transitioning || sceneLayers.length < 2) return;
      const outgoing = sceneLayers[activeIndex];
      const nextIndex = (activeIndex + 1) % sceneLayers.length;
      const incoming = sceneLayers[nextIndex];
      if (!force && (!Number.isFinite(outgoing.duration) || outgoing.duration - outgoing.currentTime > fadeLeadSeconds + 0.15)) return;

      transitioning = true;
      incoming.pause();
      incoming.classList.remove('is-active');
      try { incoming.currentTime = 0; } catch (_) { /* metadata may still be loading */ }

      const playIncoming = () => {
        incoming.removeEventListener('canplay', playIncoming);
        incoming.play().then(() => {
          requestAnimationFrame(() => incoming.classList.add('is-active'));
          window.setTimeout(() => {
            outgoing.pause();
            outgoing.classList.remove('is-active');
            try { outgoing.currentTime = 0; } catch (_) { /* some browsers lock a just-started stream */ }
            activeIndex = nextIndex;
            transitioning = false;
          }, fadeMs + 120);
        }).catch(() => {
          transitioning = false;
          outgoing.loop = true;
          outgoing.play().catch(() => showStaticBackdrop());
        });
      };

      if (incoming.readyState >= HTMLMediaElement.HAVE_CURRENT_DATA) {
        playIncoming();
      } else {
        incoming.addEventListener('canplay', playIncoming, {once: true});
        incoming.load();
        window.setTimeout(() => {
          if (transitioning && incoming.readyState < HTMLMediaElement.HAVE_CURRENT_DATA) {
            incoming.removeEventListener('canplay', playIncoming);
            transitioning = false;
            outgoing.loop = true;
            outgoing.play().catch(() => showStaticBackdrop());
          }
        }, 5000);
      }
    }

    const firstLayer = sceneLayers[activeIndex];
    firstLayer.classList.add('is-active');
    firstLayer.play().catch(() => {
      firstLayer.classList.remove('is-active');
      showStaticBackdrop();
    });

    document.addEventListener('visibilitychange', () => {
      if (!document.hidden && !sceneFailed) sceneLayers[activeIndex].play().catch(() => {});
    });
  } else {
    sceneLayers.forEach(video => {
      video.pause();
      video.classList.remove('is-active');
    });
  }

  const railLinks = [...document.querySelectorAll('.rail-link[data-rail-target]')];
  const railTargets = railLinks
    .map(link => document.getElementById(link.dataset.railTarget))
    .filter(Boolean);

  function setCurrentRail(id) {
    railLinks.forEach(link => {
      const current = link.dataset.railTarget === id;
      link.classList.toggle('is-current', current);
      if (current) link.setAttribute('aria-current', 'location');
      else link.removeAttribute('aria-current');
    });
  }

  if ('IntersectionObserver' in window && railTargets.length) {
    const observer = new IntersectionObserver(entries => {
      const visible = entries.filter(entry => entry.isIntersecting)
        .sort((a, b) => b.intersectionRatio - a.intersectionRatio)[0];
      if (visible) setCurrentRail(visible.target.id);
    }, {rootMargin: '-34% 0px -53% 0px', threshold: [0, 0.12, 0.3, 0.55]});
    railTargets.forEach(target => observer.observe(target));
  }

  document.querySelectorAll('[data-copy-target]').forEach(button => {
    button.addEventListener('click', async () => {
      const target = document.getElementById(button.dataset.copyTarget);
      if (!target) return;
      const text = target.textContent.trim();
      const original = button.dataset.copyLabel || button.textContent;
      try {
        if (navigator.clipboard && window.isSecureContext) {
          await navigator.clipboard.writeText(text);
        } else {
          const temp = document.createElement('textarea');
          temp.value = text;
          temp.setAttribute('readonly', '');
          temp.style.position = 'fixed';
          temp.style.opacity = '0';
          document.body.append(temp);
          temp.select();
          const copied = document.execCommand('copy');
          temp.remove();
          if (!copied) throw new Error('copy failed');
        }
        button.textContent = button.dataset.copyDone || 'Copied';
      } catch (_) {
        button.textContent = button.dataset.copyFailed || 'Copy failed';
      }
      window.setTimeout(() => { button.textContent = original; }, 1600);
    });
  });
})();
