use pulldown_cmark::{html as md_html, Options, Parser};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, MouseEvent};
use yew::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
    async fn invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
}

#[derive(PartialEq, Clone, Copy)]
pub enum NewsMode {
    Ai,
    Rss,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NewsArticle {
    pub content: String,
    pub author: String,
    pub created_at: u64,
}

#[derive(Serialize)]
struct StringArgs {
    pub key: String,
}

#[derive(Serialize)]
struct UrlArgs {
    pub url: String,
}

#[function_component(News)]
pub fn news() -> Html {
    let articles = use_state(|| None::<Vec<NewsArticle>>);
    let error_msg = use_state(|| None::<String>);
    let show_config = use_state(|| false);
    let current_mode = use_state(|| NewsMode::Ai);
    let api_key_ref = use_node_ref();
    let rss_url_ref = use_node_ref();

    let load_news = {
        let articles = articles.clone();
        let error_msg = error_msg.clone();
        let current_mode = current_mode.clone();

        Callback::from(move |_e: MouseEvent| {
            let articles = articles.clone();
            let error_msg = error_msg.clone();
            let mode = *current_mode;

            articles.set(None);
            error_msg.set(None);

            spawn_local(async move {
                let command = match mode {
                    NewsMode::Ai => "fetch_ai_news",
                    NewsMode::Rss => "fetch_rss_news",
                };

                match invoke(command, JsValue::NULL).await {
                    Ok(res) => match serde_wasm_bindgen::from_value::<Vec<NewsArticle>>(res) {
                        Ok(new_news) => articles.set(Some(new_news)),
                        Err(e) => error_msg.set(Some(format!("Datenfehler: {}", e))),
                    },
                    Err(e) => {
                        let msg = e.as_string().unwrap_or_else(|| "Fehler beim Laden".into());
                        error_msg.set(Some(msg));
                    }
                }
            });
        })
    };

    let save_settings = {
        let show_config = show_config.clone();
        let api_key_ref = api_key_ref.clone();
        let rss_url_ref = rss_url_ref.clone();
        let load_news = load_news.clone();

        Callback::from(move |_| {
            let key = api_key_ref.cast::<HtmlInputElement>().unwrap().value();
            let url = rss_url_ref.cast::<HtmlInputElement>().unwrap().value();
            let show_config_handle = show_config.clone();
            let load_news_handle = load_news.clone();

            spawn_local(async move {
                let key_args = serde_wasm_bindgen::to_value(&StringArgs { key }).unwrap();
                let url_args = serde_wasm_bindgen::to_value(&UrlArgs { url }).unwrap();

                let _ = invoke("save_openrouter_key", key_args).await;
                let _ = invoke("save_rss_url", url_args).await;

                show_config_handle.set(false);
                load_news_handle.emit(MouseEvent::new("click").unwrap());
            });
        })
    };

    let switch_mode = {
        let current_mode = current_mode.clone();
        let load_news = load_news.clone();
        Callback::from(move |mode: NewsMode| {
            current_mode.set(mode);
            load_news.emit(MouseEvent::new("click").unwrap());
        })
    };

    {
        let load_news = load_news.clone();
        use_effect_with((), move |_| {
            load_news.emit(MouseEvent::new("click").unwrap());
            || ()
        });
    }

    let mode = *current_mode;
    let is_config_visible = *show_config;

    html! {
        <div class="feed-container">
            <div class="feed-header">
                <h1 class="feed-title">
                    { if mode == NewsMode::Ai { "📰 KI News" } else { "📻 RSS Feed" } }
                </h1>

                <div style="display: flex; gap: 10px; align-items: center;">
                    <div class="mode-switch">
                        <button
                            class={if mode == NewsMode::Ai { "switch-btn active-ai" } else { "switch-btn" }}
                            onclick={let switch = switch_mode.clone(); move |_| switch.emit(NewsMode::Ai)}
                        >
                            {"KI"}
                        </button>
                        <button
                            class={if mode == NewsMode::Rss { "switch-btn active-rss" } else { "switch-btn" }}
                            onclick={let switch = switch_mode.clone(); move |_| switch.emit(NewsMode::Rss)}
                        >
                            {"RSS"}
                        </button>
                    </div>

                    <button class="reload-btn" onclick={let sc = show_config.clone(); move |_| sc.set(!*sc)}>
                        {"⚙️"}
                    </button>
                    <button class="reload-btn" onclick={load_news.clone()}>
                        {"🔄"}
                    </button>
                </div>
            </div>

            if is_config_visible {
                <div class="config-panel">
                    <h3>{"Einstellungen"}</h3>
                    <div style="margin-bottom: 10px;">
                        <label style="font-size: 0.7rem; color: #4a90e2; display: block; margin-bottom: 4px;">{"OPENROUTER KEY"}</label>
                        <input
                            ref={api_key_ref}
                            type="password"
                            placeholder="sk-or-v1-..."
                            class="config-input"
                        />
                    </div>
                    <div style="margin-bottom: 15px;">
                        <label style="font-size: 0.7rem; color: #facc15; display: block; margin-bottom: 4px;">{"RSS URL"}</label>
                        <input
                            ref={rss_url_ref}
                            type="text"
                            placeholder="https://zum-rss-feed.xml"
                            class="config-input"
                        />
                    </div>
                    <button class="save-btn" onclick={save_settings}>{"Alles Speichern"}</button>
                </div>
            }

            {
                if let Some(msg) = (*error_msg).clone() {
                    html! {
                        <div class="error-card">
                            <p>{ format!("⚠️ {}", msg) }</p>
                        </div>
                    }
                } else if let Some(list) = (*articles).clone() {
                    html! {
                        <div class="posts-list">
                            { for list.iter().map(|a| html! { <NewsCard article={a.clone()} mode={mode} /> }) }
                            <div class="footer-action">
                                <button class="reload-btn-large" onclick={load_news}>
                                    { if mode == NewsMode::Ai { "Mehr News generieren" } else { "Feed aktualisieren" } }
                                </button>
                            </div>
                        </div>
                    }
                } else {
                    html! {
                        <p class="status-msg">
                            { if mode == NewsMode::Ai { "KI schreibt gerade News..." } else { "RSS Feeds werden geladen..." } }
                        </p>
                    }
                }
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct NewsProps {
    pub article: NewsArticle,
    pub mode: NewsMode,
}

#[function_component(NewsCard)]
pub fn news_card(props: &NewsProps) -> Html {
    let a = &props.article;
    let mode = props.mode;

    let markdown_html = {
        let mut options = Options::empty();
        options.insert(Options::ENABLE_STRIKETHROUGH);
        let parser = Parser::new_ext(&a.content, options);
        let mut html_output = String::new();
        md_html::push_html(&mut html_output, parser);
        html_output
    };

    html! {
        <div class="post-card">
            <div class="post-header">
                <span class="post-author" style={if mode == NewsMode::Ai { "color: #4a90e2;" } else { "color: #facc15;" }}>
                    { &a.author }
                </span>
                <span class="post-date">
                    { if mode == NewsMode::Ai { "✨ AI Generated" } else { "📡 RSS Source" } }
                </span>
            </div>
            <div class="post-content markdown-body">
                { Html::from_html_unchecked(AttrValue::from(markdown_html)) }
            </div>
        </div>
    }
}
