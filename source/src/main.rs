use leptos::*;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::{closure::Closure, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Document, Event, HtmlVideoElement};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lang {
    Ru,
    En,
}

impl Lang {
    fn t(self, ru: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::Ru => ru,
            Self::En => en,
        }
    }

    fn code(self) -> &'static str {
        match self {
            Self::Ru => "ru",
            Self::En => "en",
        }
    }

    fn other(self) -> Self {
        match self {
            Self::Ru => Self::En,
            Self::En => Self::Ru,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Platform {
    Youtube,
    Twitch,
    Vk,
}

impl Platform {
    fn icon(self) -> &'static str {
        match self {
            Self::Youtube => "youtube-play.png",
            Self::Twitch => "twitch-glitch-white.svg",
            Self::Vk => "vk-video-live-icon.png",
        }
    }

    fn wordmark(self) -> &'static str {
        match self {
            Self::Youtube => "youtube-wordmark-white.png",
            Self::Twitch => "twitch-wordmark-flat-white.svg",
            Self::Vk => "vk-video-live-icon.png",
        }
    }

    fn css(self) -> &'static str {
        match self {
            Self::Youtube => "platform-youtube",
            Self::Twitch => "platform-twitch",
            Self::Vk => "platform-vk",
        }
    }

    fn index(self) -> &'static str {
        match self {
            Self::Youtube => "01",
            Self::Twitch => "02",
            Self::Vk => "03",
        }
    }

    fn description(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Youtube, Lang::Ru) => "Чат прямой трансляции. Наличие сообщений и действия зависят от настроек эфира и разрешений аккаунта.",
            (Self::Youtube, Lang::En) => "Live-stream chat. Available messages and actions depend on stream settings and account permissions.",
            (Self::Twitch, Lang::Ru) => "Чат канала. Отправка сообщений и модерация зависят от роли, разрешений и ответа площадки.",
            (Self::Twitch, Lang::En) => "Channel chat. Messaging and moderation depend on the account role, permissions, and platform response.",
            (Self::Vk, Lang::Ru) => "Чат VK Video Live. Доступные действия ограничены авторизацией, API и настройками канала.",
            (Self::Vk, Lang::En) => "VK Video Live chat. Available actions depend on authorization, the API, and channel settings.",
        }
    }

    fn check(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Youtube, Lang::Ru) => "Проверьте вход и доступ к чату на своём тестовом эфире. Вход через Google сам по себе не гарантирует доступность каждой операции.",
            (Self::Youtube, Lang::En) => "Test sign-in and chat access on your own stream. Google sign-in alone does not guarantee every action is available.",
            (Self::Twitch, Lang::Ru) => "Сверьте результат в самом Twitch. Кнопка в интерфейсе не гарантирует, что действие доступно аккаунту.",
            (Self::Twitch, Lang::En) => "Verify the result on Twitch itself. A button in the interface does not guarantee the action is available to your account.",
            (Self::Vk, Lang::Ru) => "Если площадка не подтвердила результат, не считайте действие выполненным. При необходимости проверьте его на VK Video Live.",
            (Self::Vk, Lang::En) => "If the platform did not confirm a result, do not assume the action succeeded. Verify it on VK Video Live if needed.",
        }
    }
}

fn current_page() -> (Lang, bool) {
    let search = web_sys::window()
        .and_then(|window| window.location().search().ok())
        .unwrap_or_default();
    let lang = if search.contains("lang=en") {
        Lang::En
    } else {
        Lang::Ru
    };
    (lang, search.contains("page=privacy"))
}

fn set_document_language(lang: Lang, privacy: bool) {
    if let Some(document) = web_sys::window().and_then(|window| window.document()) {
        let title = if privacy {
            lang.t("Конфиденциальность — MarikoChat", "Privacy — MarikoChat")
        } else {
            lang.t(
                "MarikoChat — чаты эфира в одном окне",
                "MarikoChat — live chats in one window",
            )
        };
        document.set_title(title);
        if let Some(root) = document.document_element() {
            let _ = root.set_attribute("lang", lang.code());
        }
    }
}

fn attempt_background_play(video: HtmlVideoElement) {
    match video.play() {
        Ok(promise) => {
            let tracked_video = video.clone();
            spawn_local(async move {
                if JsFuture::from(promise).await.is_err() {
                    if tracked_video.paused() {
                        let _ = tracked_video.class_list().add_1("is-failed");
                    }
                } else {
                    let _ = tracked_video.class_list().remove_1("is-failed");
                }
            });
        }
        Err(_) => {
            let _ = video.class_list().add_1("is-failed");
        }
    }
}

fn install_background_video() {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let Some(video) = document
        .get_element_by_id("scene-video")
        .and_then(|element| element.dyn_into::<HtmlVideoElement>().ok())
    else {
        return;
    };

    video.set_muted(true);
    video.set_loop(true);

    let failed_video = video.clone();
    let on_error = Closure::<dyn FnMut(Event)>::new(move |_| {
        let _ = failed_video.class_list().add_1("is-failed");
    });
    let _ = video.add_event_listener_with_callback("error", on_error.as_ref().unchecked_ref());
    on_error.forget();

    let recovered_video = video.clone();
    let on_playing = Closure::<dyn FnMut(Event)>::new(move |_| {
        let _ = recovered_video.class_list().remove_1("is-failed");
    });
    let _ = video.add_event_listener_with_callback("playing", on_playing.as_ref().unchecked_ref());
    on_playing.forget();

    attempt_background_play(video.clone());

    let gesture_video = video.clone();
    let gesture_used = Rc::new(Cell::new(false));
    let gesture_used_once = gesture_used.clone();
    let on_pointer = Closure::<dyn FnMut(Event)>::new(move |_| {
        if !gesture_used_once.replace(true) {
            attempt_background_play(gesture_video.clone());
        }
    });
    let _ = document
        .add_event_listener_with_callback("pointerdown", on_pointer.as_ref().unchecked_ref());
    on_pointer.forget();

    let visibility_video = video.clone();
    let visibility_document = document.clone();
    let on_visibility = Closure::<dyn FnMut(Event)>::new(move |_| {
        if !visibility_document.hidden() && visibility_video.paused() {
            attempt_background_play(visibility_video.clone());
        }
    });
    let _ = document.add_event_listener_with_callback(
        "visibilitychange",
        on_visibility.as_ref().unchecked_ref(),
    );
    on_visibility.forget();
}

fn sync_rail_to_scroll(
    document: &Document,
    viewport_height: f64,
    set_current: WriteSignal<&'static str>,
) {
    let threshold = viewport_height * 0.38;
    let sections = ["top", "platforms", "how", "access", "download"];
    let mut active = "top";

    for section_id in sections {
        let Some(section) = document.get_element_by_id(section_id) else {
            continue;
        };
        let bounds = section.get_bounding_client_rect();
        if bounds.top() <= threshold {
            active = section_id;
            if bounds.bottom() > threshold {
                break;
            }
        } else {
            break;
        }
    }

    set_current.set(active);

    // Keep the floating page dock clear of the app screenshot and feature preview.
    if let Some(rail) = document.get_element_by_id("quick-rail") {
        let rail_top = viewport_height - 72.0;
        let overlaps_preview = ["workspace", "interactives-preview"].iter().any(|id| {
            document.get_element_by_id(id).is_some_and(|preview| {
                let bounds = preview.get_bounding_client_rect();
                bounds.top() < viewport_height && bounds.bottom() > rail_top
            })
        });
        if overlaps_preview {
            let _ = rail.class_list().add_1("is-over-demo");
        } else {
            let _ = rail.class_list().remove_1("is-over-demo");
        }
    }
}

fn install_rail_tracker(set_current: WriteSignal<&'static str>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let viewport_height = window
        .inner_height()
        .ok()
        .and_then(|height| height.as_f64())
        .unwrap_or(720.0);
    sync_rail_to_scroll(&document, viewport_height, set_current);

    let callback_window = window.clone();
    let callback_document = document.clone();
    let on_scroll = Closure::<dyn FnMut(Event)>::new(move |_| {
        let height = callback_window
            .inner_height()
            .ok()
            .and_then(|value| value.as_f64())
            .unwrap_or(720.0);
        sync_rail_to_scroll(&callback_document, height, set_current);
    });
    let callback = on_scroll.as_ref().unchecked_ref();
    let _ = window.add_event_listener_with_callback("scroll", callback);
    let _ = window.add_event_listener_with_callback("resize", callback);
    on_scroll.forget();
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let (lang, privacy) = current_page();
    set_document_language(lang, privacy);
    create_effect(move |_| install_background_video());
    let content = if privacy {
        view! { <PrivacyPage lang=lang/> }.into_view()
    } else {
        view! { <HomePage lang=lang/> }.into_view()
    };

    view! {
        <div class="rust-site-root">
            <div class="scene-media" aria-hidden="true">
                <video id="scene-video" class="scene-video is-active" autoplay loop muted playsinline preload="auto">
                    <source src="auth-animation130.mp4" type="video/mp4"/>
                </video>
            </div>
            <div class="scene-shade" aria-hidden="true"></div>
            {content}
        </div>
    }
}

#[component]
fn SiteHeader(lang: Lang) -> impl IntoView {
    let other = lang.other();
    view! {
        <header class="site-header">
            <nav class="nav wrap" aria-label=lang.t("Главная навигация", "Main navigation")>
                <a class="brand" href="#top" aria-label="MarikoChat — наверх">
                    <img src="logo.png" alt="" width="40" height="40"/>
                    <span class="brand-word">"MarikoChat"</span>
                    <span class="brand-caption">{lang.t("ЧАТЫ ЭФИРОВ", "LIVE CHATS")}</span>
                </a>
                <div class="navlinks">
                    <a href="#platforms">{lang.t("Площадки", "Platforms")}</a>
                    <a href="#how">{lang.t("Как работает", "How it works")}</a>
                    <a href="#access">{lang.t("Пробный доступ", "Trial")}</a>
                    <span class="lang-switch">
                        <a href={format!("?lang={}", other.code())} lang=other.code()>{other.code().to_uppercase()}</a>
                        <span aria-hidden="true">"/"</span>
                        <a href={format!("?lang={}", lang.code())} aria-current="page" lang=lang.code()>{lang.code().to_uppercase()}</a>
                    </span>
                    <a class="btn btn-primary btn-small" href="#download">
                        {lang.t("Скачать 1.9.132", "Download 1.9.132")} <span aria-hidden="true">"↗"</span>
                    </a>
                </div>
            </nav>
        </header>
    }
}

#[component]
fn QuickNav(lang: Lang) -> impl IntoView {
    let (current, set_current) = create_signal("top");
    create_effect(move |_| install_rail_tracker(set_current));

    view! {
        <aside class="quick-rail" id="quick-rail" aria-label=lang.t("Переходы по странице", "Page navigation")>
            <a class=move || if current.get() == "top" { "rail-link is-current" } else { "rail-link" }
                href="#top" data-rail-target="top" aria-current=move || if current.get() == "top" { Some("location") } else { None }
                aria-label=lang.t("В начало", "Top") title=lang.t("В начало", "Top")>
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="m3.5 10.6 8.5-7 8.5 7v9.1a1.8 1.8 0 0 1-1.8 1.8H5.3a1.8 1.8 0 0 1-1.8-1.8z"/><path d="M9 21.5v-7h6v7"/></svg>
                <span class="rail-label">{lang.t("В начало", "Top")}</span>
            </a>
            <a class=move || if current.get() == "platforms" { "rail-link is-current" } else { "rail-link" }
                href="#platforms" data-rail-target="platforms" aria-current=move || if current.get() == "platforms" { Some("location") } else { None }
                aria-label=lang.t("Площадки", "Platforms") title=lang.t("Площадки", "Platforms")>
                <svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3.5" y="3.5" width="7" height="7" rx="2"/><rect x="13.5" y="3.5" width="7" height="7" rx="2"/><rect x="3.5" y="13.5" width="7" height="7" rx="2"/><rect x="13.5" y="13.5" width="7" height="7" rx="2"/></svg>
                <span class="rail-label">{lang.t("Площадки", "Platforms")}</span>
            </a>
            <a class=move || if current.get() == "how" { "rail-link is-current" } else { "rail-link" }
                href="#how" data-rail-target="how" aria-current=move || if current.get() == "how" { Some("location") } else { None }
                aria-label=lang.t("Как работает", "How it works") title=lang.t("Как работает", "How it works")>
                <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="5" cy="6" r="2.3"/><circle cx="19" cy="6" r="2.3"/><circle cx="12" cy="18" r="2.3"/><path d="M7.3 6h9.4M6.4 8l4.2 7.8m7-7.8-4.2 7.8"/></svg>
                <span class="rail-label">{lang.t("Как работает", "How it works")}</span>
            </a>
            <a class=move || if current.get() == "access" { "rail-link is-current" } else { "rail-link" }
                href="#access" data-rail-target="access" aria-current=move || if current.get() == "access" { Some("location") } else { None }
                aria-label=lang.t("Пробный доступ", "Trial") title=lang.t("Пробный доступ", "Trial")>
                <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="8.7"/><path d="M12 7v5l3.4 2"/></svg>
                <span class="rail-label">{lang.t("Пробный доступ", "Trial")}</span>
            </a>
            <a class=move || if current.get() == "download" { "rail-link is-current" } else { "rail-link" }
                href="#download" data-rail-target="download" aria-current=move || if current.get() == "download" { Some("location") } else { None }
                aria-label=lang.t("Загрузка", "Download") title=lang.t("Загрузка", "Download")>
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3.5v11m0 0 4.2-4.2M12 14.5l-4.2-4.2"/><path d="M4.5 16.5v3a1 1 0 0 0 1 1h13a1 1 0 0 0 1-1v-3"/></svg>
                <span class="rail-label">{lang.t("Загрузка", "Download")}</span>
            </a>
        </aside>
    }
}

#[component]
fn AppDemoWindow(lang: Lang) -> impl IntoView {
    view! {
        <section class="app-demo" id="workspace" aria-labelledby="app-demo-heading">
            <div class="app-demo-heading">
                <span class="kicker">{lang.t("РАБОЧИЙ ЭКРАН", "MAIN WORKSPACE")}</span>
                <h2 id="app-demo-heading">{lang.t("Общий чат MarikoChat", "MarikoChat unified chat")}</h2>
                <p>{lang.t(
                    "Скриншот исходного интерфейса приложения.",
                    "Screenshot of the app's actual interface."
                )}</p>
            </div>
            <figure class="demo-window" aria-label=lang.t("Скриншот рабочего окна приложения", "Screenshot of the app workspace")>
                <img class="demo-overview-shot" src="chat-overview-preview.png" width="1356" height="855"
                    alt=lang.t(
                        "Настоящее окно MarikoChat с каналами, фильтрами и общей лентой сообщений",
                        "The MarikoChat window with channels, filters, and a unified message feed"
                    )/>
            </figure>
            <p class="app-demo-disclaimer">
                <span class="demo-disclaimer-dot" aria-hidden="true"></span>
                {lang.t(
                    "Данные на скриншоте демонстрационные; подключения к площадкам нет.",
                    "Screenshot data is illustrative; no platforms are connected."
                )}
            </p>
        </section>
    }
}

#[component]
fn InteractiveShowcase(lang: Lang) -> impl IntoView {
    view! {
        <div class="interactive-showcase" id="interactives-preview" aria-label=lang.t("Примеры интерактивных инструментов", "Interactive tools preview")>
            <div class="interactive-window">
                <header class="interactive-windowbar">
                    <div class="interactive-window-brand">
                        <img src="logo.png" alt="" width="24" height="24"/>
                        <b>"MarikoChat"</b>
                        <span class="interactive-window-divider">"/"</span>
                        <span>{lang.t("Интерактив", "Interactives")}</span>
                    </div>
                    <span class="interactive-window-label">{lang.t("СТАТИЧНЫЙ ПРИМЕР", "STATIC PREVIEW")}</span>
                </header>
                <div class="interactive-window-body">
                    <aside class="interactive-demo-nav" aria-label=lang.t("Меню интерактивов", "Interactives menu")>
                        <div class="interactive-demo-nav-title">
                            <ToolIcon kind="group"/>
                            <span>{lang.t("Интерактив", "Interactives")}</span>
                        </div>
                        <div class="interactive-demo-menu">
                            <div class="interactive-demo-menu-item"><ToolIcon kind="counter"/><span>{lang.t("Счётчики и таймеры", "Counters and timers")}</span></div>
                            <div class="interactive-demo-menu-item"><ToolIcon kind="coin"/><span>{lang.t("Монетка", "Coin toss")}</span></div>
                            <div class="interactive-demo-menu-item"><ToolIcon kind="auction"/><span>{lang.t("Аукцион", "Auction")}</span></div>
                            <div class="interactive-demo-menu-item"><ToolIcon kind="giveaway"/><span>{lang.t("Розыгрыш", "Giveaway")}</span></div>
                            <div class="interactive-demo-menu-item"><ToolIcon kind="poll"/><span>{lang.t("Голосование", "Poll")}</span></div>
                            <div class="interactive-demo-menu-item"><ToolIcon kind="guess"/><span>{lang.t("Угадай слово", "Guess the word")}</span></div>
                            <div class="interactive-demo-menu-item"><ToolIcon kind="orders"/><span>{lang.t("Заказы по баллам", "Point orders")}</span></div>
                            <div class="interactive-demo-menu-item"><ToolIcon kind="music"/><span>{lang.t("Заявки на музыку", "Music requests")}</span></div>
                        </div>
                    </aside>

                    <div class="interactive-demo-content">
                        <div class="interactive-demo-heading">
                            <div>
                                <span class="interactive-demo-eyebrow">{lang.t("ВОСЕМЬ РАЗНЫХ СЦЕНАРИЕВ", "EIGHT DIFFERENT TOOLS")}</span>
                                <h3>{lang.t("Что делает каждый пункт меню", "What each menu item does")}</h3>
                            </div>
                            <span class="interactive-sample-badge">{lang.t("Пример данных", "Sample data")}</span>
                        </div>

                        <div class="interactive-tool-grid">
                            <article class="interactive-tool-example">
                                <div class="interactive-tool-title"><ToolIcon kind="counter"/><h4>{lang.t("Счётчики и таймеры", "Counters and timers")}</h4></div>
                                <div class="counter-example-values">
                                    <div><span>{lang.t("Попытки · счётчик", "Attempts · counter")}</span><b>"07"</b></div>
                                    <div><span>{lang.t("Игровое время · таймер", "Game time · timer")}</span><b>"18:42"</b></div>
                                    <div><span>{lang.t("Раунд · счётчик", "Round · counter")}</span><b>"02 / 05"</b></div>
                                </div>
                                <div class="counter-example-actions" aria-hidden="true">
                                    <span>{lang.t("− / +", "− / +")}</span>
                                    <span>{lang.t("Старт / пауза", "Start / pause")}</span>
                                    <span>{lang.t("виджет OBS", "OBS widget")}</span>
                                </div>
                                <p class="interactive-tool-note">{lang.t("Ручные значения · подписи можно менять", "Manual values · labels are editable")}</p>
                            </article>

                            <article class="interactive-tool-example">
                                <div class="interactive-tool-title"><ToolIcon kind="coin"/><h4>{lang.t("Монетка", "Coin toss")}</h4></div>
                                <div class="coin-example-line">
                                    <span class="coin-example-token" aria-hidden="true"><span class="coin-example-rim"><img src="coin-eagle-emblem.png" alt=""/></span></span>
                                    <div class="coin-example-result"><b>{lang.t("Орёл", "Heads")}</b><span>{lang.t("Результат броска", "Toss result")}</span></div>
                                    <div class="coin-example-history"><span>{lang.t("Последние броски", "Recent tosses")}</span><b>{lang.t("Орёл · Решка · Орёл", "Heads · Tails · Heads")}</b></div>
                                </div>
                            </article>

                            <article class="interactive-tool-example">
                                <div class="interactive-tool-title"><ToolIcon kind="auction"/><h4>{lang.t("Аукцион", "Auction")}</h4></div>
                                <div class="auction-example-modes" aria-hidden="true">
                                    <span>{lang.t("Аукцион с молотка", "Hammer auction")}</span>
                                    <span>{lang.t("Колесо удачи", "Prize wheel")}</span>
                                </div>
                                <div class="auction-example-line">
                                    <div><span>{lang.t("Лот · приём ставок 00:28", "Lot · bidding 00:28 left")}</span><b>{lang.t("Значок эфира", "Stream badge")}</b></div>
                                    <div class="auction-example-bid"><span>{lang.t("Сумма ставок", "Total stake")}</span><b>"240"</b></div>
                                </div>
                                <p class="interactive-tool-note">{lang.t("Молоток — максимум · колесо — случайный выбор с учётом ставок", "Hammer — highest total · wheel — weighted random draw")}</p>
                            </article>

                            <article class="interactive-tool-example">
                                <div class="interactive-tool-title"><ToolIcon kind="giveaway"/><h4>{lang.t("Розыгрыш", "Giveaway")}</h4></div>
                                <div class="giveaway-example-keyword"><span>{lang.t("Кодовое слово", "Entry keyword")}</span><b>"!участвую"</b></div>
                                <div class="giveaway-example-line">
                                    <div class="giveaway-example-prize"><span>{lang.t("Приз · 1-е место", "Prize · 1st place")}</span><b>{lang.t("Набор стикеров", "Sticker pack")}</b></div>
                                    <div><span>{lang.t("Участников", "Entrants")}</span><b>"24"</b></div>
                                    <div><span>{lang.t("Призов", "Prizes")}</span><b>"03"</b></div>
                                </div>
                                <p class="interactive-tool-note">{lang.t("Повторные сообщения не повышают шанс", "Repeated messages do not increase the odds")}</p>
                            </article>

                            <article class="interactive-tool-example">
                                <div class="interactive-tool-title"><ToolIcon kind="poll"/><h4>{lang.t("Голосование", "Poll")}</h4></div>
                                <div class="poll-example-question">{lang.t("Обычное голосование · без баллов", "Standard poll · no points")}</div>
                                <div class="poll-example-prompt">{lang.t("Что запускаем дальше?", "What should start next?")}</div>
                                <div class="poll-example-row"><span>{lang.t("Босс", "Boss")}</span><span class="poll-example-track"><i style="width: 56%"></i></span><b>"14 · 56%"</b></div>
                                <div class="poll-example-row"><span>{lang.t("Исследование", "Explore")}</span><span class="poll-example-track"><i style="width: 28%"></i></span><b>"07 · 28%"</b></div>
                                <div class="poll-example-row"><span>{lang.t("Мини-игра", "Mini-game")}</span><span class="poll-example-track"><i style="width: 16%"></i></span><b>"04 · 16%"</b></div>
                                <p class="interactive-tool-note">{lang.t("Номер или точный ответ · один голос на аккаунт площадки", "Option number or exact answer · one vote per platform account")}</p>
                            </article>

                            <article class="interactive-tool-example">
                                <div class="interactive-tool-title"><ToolIcon kind="guess"/><h4>{lang.t("Угадай слово", "Guess the word")}</h4></div>
                                <div class="guess-example-secret"><span>{lang.t("Слово загадано", "Secret word")}</span><b>{lang.t("Скрыто до конца раунда", "Hidden until the round ends")}</b></div>
                                <div class="guess-example-list">
                                    <div><span>{lang.t("Лампа · Astra", "Lamp · Astra")}</span><span class="guess-example-track"><i style="width: 67%"></i></span><b>"67%"</b></div>
                                    <div><span>{lang.t("Фонарь · Katya", "Lantern · Katya")}</span><span class="guess-example-track"><i style="width: 52%"></i></span><b>"52%"</b></div>
                                    <div><span>{lang.t("Свеча · Марко", "Candle · Mark")}</span><span class="guess-example-track"><i style="width: 38%"></i></span><b>"38%"</b></div>
                                </div>
                                <p class="interactive-tool-note">{lang.t("Слово и варианты отправляются RusVectōrēs для оценки", "The secret word and guesses are sent to RusVectōrēs for scoring")}</p>
                            </article>

                            <article class="interactive-tool-example">
                                <div class="interactive-tool-title"><ToolIcon kind="orders"/><h4>{lang.t("Заказы по баллам", "Point orders")}</h4></div>
                                <div class="order-example-card">
                                    <div class="order-example-head"><time>"18:42"</time><span>"Astra"</span><b>{lang.t("900 баллов", "900 points")}</b></div>
                                    <b class="order-example-title">{lang.t("Челлендж на 5 минут", "Five-minute challenge")}</b>
                                    <div class="order-example-timer"><span>"04:18"</span><small>{lang.t("Осталось", "Remaining")}</small><i>{lang.t("Выполнено", "Done")}</i></div>
                                </div>
                                <p class="interactive-tool-note">{lang.t("Время из текста награды · отдельный таймер · отметить вручную", "Duration from reward text · separate timer · mark done manually")}</p>
                            </article>

                            <article class="interactive-tool-example">
                                <div class="interactive-tool-title"><ToolIcon kind="music"/><h4>{lang.t("Заявки на музыку", "Music requests")}</h4></div>
                                <div class="music-example-now">
                                    <span class="music-example-note">"♫"</span>
                                    <div><span>{lang.t("Играет · YouTube", "Playing · YouTube")}</span><b>{lang.t("Ночной город", "Night drive")}</b></div>
                                    <time>"01:24 / 03:12"</time>
                                </div>
                                <div class="music-example-progress" aria-hidden="true"><i style="width: 44%"></i></div>
                                <div class="music-example-next"><span>"02"</span><b>{lang.t("Далее · Дорога домой", "Next · The way home")}</b><small>{lang.t("YouTube · Katya", "YouTube · Katya")}</small></div>
                                <p class="interactive-tool-note">{lang.t("Заявка попадает в очередь · запуск по команде стримера", "Requests join the queue · playback starts by streamer action")}</p>
                            </article>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
fn ToolIcon(kind: &'static str) -> impl IntoView {
    match kind {
        "counter" => view! {
            <svg class="interactive-tool-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="3" y="3.5" width="18" height="13.5" rx="2"/><path d="M8 21h8m-4-4v4M7 7v6m5-6v6m5-6v6M5.8 9h2.4m2.6 2h2.4m2.6-2h2.4"/>
            </svg>
        }.into_view(),
        "coin" => view! {
            <svg class="interactive-tool-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="8.7"/><circle cx="12" cy="12" r="6.1"/><path d="m12 8.6 1.1 2.3 2.3 1.1-2.3 1.1-1.1 2.3-1.1-2.3-2.3-1.1 2.3-1.1Z"/>
            </svg>
        }.into_view(),
        "auction" => view! {
            <svg class="interactive-tool-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="2.6" y="4.2" width="8.8" height="4.3" rx=".5" transform="rotate(-43 7 6.35)"/><path d="m8.7 8.3 3.1 3.3M3 19.4h6.5M4.3 16.9h3.9"/><circle cx="17.2" cy="16.2" r="4.7"/><path d="M17.2 11.5v9.4m-4.7-4.7h9.4"/>
            </svg>
        }.into_view(),
        "giveaway" => view! {
            <svg class="interactive-tool-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M3 8h18v4H3V8ZM5 12v9h14v-9M12 8v13M12 8H8a3 3 0 1 1 3-3l1 3ZM12 8h4a3 3 0 1 0-3-3l-1 3Z"/>
            </svg>
        }.into_view(),
        "poll" => view! {
            <svg class="interactive-tool-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M5 20V10M12 20V4M19 20v-7"/>
            </svg>
        }.into_view(),
        "guess" => view! {
            <svg class="interactive-tool-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="2.1" y="5.4" width="8.2" height="13.2" rx="1.7"/><rect x="13.7" y="5.4" width="8.2" height="13.2" rx="1.7"/><path d="m4.2 14.8 2-5.8 2 5.8m-3.3-2h2.6M16.4 10a1.5 1.5 0 1 1 2.3 1.3c-.6.3-.9.6-.9 1.3m0 2.2h.01"/>
            </svg>
        }.into_view(),
        "orders" => view! {
            <svg class="interactive-tool-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M3 5h18v4a3 3 0 0 0 0 6v4H3v-4a3 3 0 0 0 0-6V5ZM15 5v2M15 10v2M15 15v4"/>
            </svg>
        }.into_view(),
        "music" => view! {
            <svg class="interactive-tool-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M9 18V5l11-2v13M9 8l11-2M9 18c0 2-6 3-6 0s6-3 6 0ZM20 16c0 2-6 3-6 0s6-3 6 0Z"/>
            </svg>
        }.into_view(),
        _ => view! {
            <svg class="interactive-tool-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M7 3h10a5 5 0 0 1 5 5v8a5 5 0 0 1-5 5h-2l-3-3-3 3H7a5 5 0 0 1-5-5V8a5 5 0 0 1 5-5ZM7 8v6m-3-3h6m7-1h.01M18 13h.01"/>
            </svg>
        }.into_view(),
    }
}

#[component]
fn PlatformCard(lang: Lang, platform: Platform) -> impl IntoView {
    let brand = match platform {
        // The supplied YouTube wordmark already contains the red play mark.
        Platform::Youtube => view! {
            <div class="platform-brand">
                <img class="platform-wordmark youtube-wordmark" src=platform.wordmark() alt="YouTube"/>
            </div>
        }.into_view(),
        Platform::Twitch => view! {
            <div class="platform-brand">
                <img class="platform-service-icon platform-service-icon-twitch" src=platform.icon() alt=""/>
                <img class="platform-wordmark twitch-wordmark" src=platform.wordmark() alt="Twitch"/>
            </div>
        }.into_view(),
        Platform::Vk => view! {
            <div class="platform-brand platform-brand-vk">
                <img class="platform-service-icon" src=platform.icon() alt=""/>
                <span>"VK Video Live"</span>
            </div>
        }.into_view(),
    };

    view! {
        <article class=format!("platform-card {}", platform.css())>
            <div class="platform-card-top">
                <span class="platform-status"><i></i>{lang.t("УКАЗАНА В СБОРКЕ", "LISTED IN BUILD")}</span>
                <span class="platform-index">{platform.index()}</span>
            </div>
            {brand}
            <p>{platform.description(lang)}</p>
            <details>
                <summary>{lang.t("Что проверить", "What to check")}</summary>
                <p>{platform.check(lang)}</p>
            </details>
        </article>
    }
}

#[component]
fn HomePage(lang: Lang) -> impl IntoView {
    view! {
        <SiteHeader lang=lang/>
        <QuickNav lang=lang/>
        <main>
            <section class="hero wrap" id="top" aria-labelledby="hero-title">
                <div class="hero-copy">
                    <div class="eyebrow"><span class="status-dot" aria-hidden="true"></span>"Windows" <span class="eyebrow-divider" aria-hidden="true">"/"</span>{lang.t("текущая рабочая сборка 1.9.132", "current working build 1.9.132")}</div>
                    <h1 id="hero-title">{lang.t("Чаты эфира.", "Live chats.")}<br/><span class="gradient">{lang.t("В одном окне.", "In one window.")}</span></h1>
                    <p class="lead">{lang.t(
                        "MarikoChat собирает чаты YouTube, Twitch и VK Video Live в общей рабочей области. Интеграции всё ещё тестируются: доступные действия зависят от площадки, канала и разрешений аккаунта.",
                        "MarikoChat brings YouTube, Twitch, and VK Video Live chats into one workspace. Integrations are still under test: available actions depend on the platform, channel, and account permissions."
                    )}</p>
                    <div class="hero-actions">
                        <a class="btn btn-primary" href="#download">{lang.t("Скачать 1.9.132", "Download 1.9.132")} <span aria-hidden="true">"↗"</span></a>
                        <a class="btn btn-glass" href="#how">{lang.t("Показать функции", "Explore the tools")} <span aria-hidden="true">"↓"</span></a>
                    </div>
                </div>
                <AppDemoWindow lang=lang/>
            </section>

            <section class="section wrap" id="platforms" aria-labelledby="platforms-title">
                <div class="section-heading">
                    <span class="kicker">{lang.t("Источники сообщений", "Message sources")}</span>
                    <h2 id="platforms-title">{lang.t("Три площадки — три разных правила", "Three platforms — three sets of rules")}</h2>
                    <p>{lang.t("В сборке 1.9.132 указаны YouTube, Twitch и VK Video Live. Проверяйте нужные сценарии на собственном канале: доступность чата и права аккаунта различаются.", "Build 1.9.132 lists YouTube, Twitch, and VK Video Live. Test the scenarios you need on your own channel; chat availability and account permissions differ.")}</p>
                </div>
                <div class="platform-grid">
                    <PlatformCard lang=lang platform=Platform::Youtube/>
                    <PlatformCard lang=lang platform=Platform::Twitch/>
                    <PlatformCard lang=lang platform=Platform::Vk/>
                </div>
                <div class="notice-line"><span class="notice-mark" aria-hidden="true">"i"</span><p><b>{lang.t("Важно:", "Important:")}</b> {lang.t("1.9.132 — текущая рабочая сборка, но интеграции продолжают тестироваться. Одобрение площадок и безошибочная работа каждой функции не заявляются.", "1.9.132 is the current working build, but integrations are still under test. Platform endorsement and error-free operation of every feature are not claimed.")}</p></div>
            </section>

            <section class="section section-how wrap" id="how" aria-labelledby="how-title">
                <div class="section-heading">
                    <span class="kicker">{lang.t("ИНТЕРАКТИВЫ ИЗ МЕНЮ ПРИЛОЖЕНИЯ", "TOOLS FROM THE APP MENU")}</span>
                    <h2 id="how-title">{lang.t("Что делает каждый пункт", "What each tool does")}</h2>
                    <p>{lang.t(
                        "Слева — меню из исходного интерфейса, справа — примеры состояний всех восьми функций.",
                        "The left side shows the app's menu; the right shows a sample state for each of its eight tools."
                    )}</p>
                </div>
                <InteractiveShowcase lang=lang/>
                <p class="section-footnote">{lang.t(
                    "Это статичный макет для сайта: значения условные, элементы управления не нажимаются, подключения к сервисам не выполняются.",
                    "This is a static website preview: values are illustrative, controls are inactive, and no services are connected."
                )}</p>
            </section>

            <section class="section wrap" id="access" aria-labelledby="access-title">
                <div class="access-panel">
                    <div class="access-number-block">
                        <span class="kicker">{lang.t("Пробный доступ", "Trial")}</span>
                        <strong>"72"<span>"ч"</span></strong>
                        <small>{lang.t("суммарной онлайн-работы", "of accumulated online use")}</small>
                    </div>
                    <div class="access-copy">
                        <span class="kicker">{lang.t("Не календарные трое суток", "Not three calendar days")}</span>
                        <h2 id="access-title">{lang.t("Лимит — по времени работы приложения", "The limit counts app runtime")}</h2>
                        <p>{lang.t("Считается суммарное время работы приложения при подключении к интернету. После исчерпания потребуется активировать доступ; локальные данные сохраняются. Штатный сброс или переустановка пробный период не возобновляют.", "It counts the app's total runtime while connected to the internet. Once used, access must be activated; local data remains saved. A normal reset or reinstall does not restart the trial.")}</p>
                        <div class="access-actions"><a class="btn btn-glass" href="mailto:marikochatofficial@gmail.com?subject=MarikoChat%201.9.132%20access%20question">{lang.t("Спросить об активации", "Ask about activation")}</a><span>{lang.t("Условия и сроки дополнительного доступа здесь не указаны.", "Terms and duration for additional access are not stated here.")}</span></div>
                    </div>
                    <div class="access-orbit" aria-hidden="true"><span>"72"</span><i></i><i></i><i></i></div>
                </div>
            </section>

            <section class="section section-download wrap" id="download" aria-labelledby="download-title">
                <div class="download-copy">
                    <h2 id="download-title">"MarikoChat 1.9.132"</h2>
                    <a class="btn btn-primary btn-download" href="https://drive.google.com/file/d/1Fqj8EDd-3F0Oq0fC8-37keuf0WZgibkA/view?usp=sharing" target="_blank" rel="noopener noreferrer">{lang.t("Скачать установщик", "Download installer")} <span aria-hidden="true">"↗"</span></a>
                    <p class="download-size">{lang.t("Размер файла: 264,6 МБ", "File size: 264.6 MB")}</p>
                </div>
            </section>

            <section class="section section-faq wrap" id="faq" aria-labelledby="faq-title">
                <div class="faq-intro"><span class="kicker">{lang.t("Коротко и честно", "Straight answers")}</span><h2 id="faq-title">{lang.t("Перед подключением", "Before connecting")}</h2><p>{lang.t("Короткие ответы о макете и тестируемых интеграциях.", "A few notes about the mockup and integrations under test.")}</p></div>
                <div class="faq-list">
                    <details><summary>{lang.t("Что означает «интеграция тестируется»?", "What does “integration under test” mean?")}</summary><p>{lang.t("Доступность и стабильность отдельных действий могут различаться. Проверяйте сценарий на собственном канале; одобрение платформы не заявляется.", "Availability and reliability may vary. Test the scenario on your own channel; no platform approval is claimed.")}</p></details>
                    <details><summary>{lang.t("Любое действие будет работать на моём аккаунте?", "Will every action work with my account?")}</summary><p>{lang.t("Не обязательно. Права отличаются по площадкам, каналам и ролям. Проверяйте результат на тестовом эфире.", "Not necessarily. Permissions vary by platform, channel, and role. Test on a stream you control.")}</p></details>
                    <details><summary>{lang.t("Как MarikoChat обрабатывает данные?", "How does MarikoChat handle data?")}</summary><p>{lang.t("Политика конфиденциальности описывает доступ Google/YouTube, локальный архив чатов и способы отозвать доступ.", "The privacy policy explains Google/YouTube access, the local chat archive, and how to revoke access.")} <a href={format!("privacy.html?lang={}#{}", lang.code(), lang.code())}>{lang.t("Открыть политику конфиденциальности.", "Read the Privacy Policy.")}</a></p></details>
                </div>
            </section>
        </main>
        <SiteFooter lang=lang/>
    }
}

#[component]
fn SiteFooter(lang: Lang) -> impl IntoView {
    view! {
        <footer class="site-footer" id="contact">
            <div class="footer-main wrap">
                <a class="brand footer-brand" href="#top"><img src="logo.png" alt="" width="36" height="36"/><span class="brand-word">"MarikoChat"</span></a>
                <p>{lang.t("Независимый проект. Логотипы площадок — товарные знаки их владельцев; одобрение сервисами не заявляется.", "Independent project. Platform logos are their owners' trademarks; no service endorsement is claimed.")}</p>
                <div class="footer-links">
                    <a href={format!("privacy.html?lang={}#{}", lang.code(), lang.code())}>{lang.t("Политика конфиденциальности", "Privacy Policy")}</a>
                    <a href={format!("?lang={}", lang.other().code())} lang=lang.other().code()>{lang.t("English", "Русский")}</a>
                    <a href="https://github.com/MarikoChatOfficial/marikochat-site" target="_blank" rel="noopener noreferrer">"GitHub"</a>
                    <a href="mailto:marikochatofficial@gmail.com">{lang.t("Связаться", "Contact")}</a>
                </div>
            </div>
            <div class="footer-bottom wrap"><span>"© MarikoChat · 1.9.132"</span><a href="#top">{lang.t("Наверх ↑", "Back to top ↑")}</a></div>
        </footer>
    }
}

#[component]
fn PrivacyPage(lang: Lang) -> impl IntoView {
    view! {
        <main class="wrap privacy-wrap">
            <a class="privacy-back" href={format!("?lang={}#top", lang.code())}>{lang.t("← MarikoChat", "← MarikoChat")}</a>
            <h1>{lang.t("Политика конфиденциальности", "Privacy Policy")}</h1>
            <p class="microcopy">{lang.t("Полная двуязычная политика опубликована как отдельная статическая страница.", "The complete bilingual policy is published as a standalone static page.")}</p>
            <p><a href={format!("privacy.html?lang={}#{}", lang.code(), lang.code())}>{lang.t("Открыть политику конфиденциальности.", "Open the Privacy Policy.")}</a></p>
            <p>{lang.t("Вопросы: ", "Questions: ")}<a href="mailto:marikochatofficial@gmail.com">marikochatofficial@gmail.com</a></p>
        </main>
    }
}
