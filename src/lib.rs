use leptos::*;
use serde::{Deserialize, Serialize};

#[cfg(feature = "hydrate")]
use wasm_bindgen::prelude::*;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Pc {
    pub name: String,
    pub ip: String,
    pub mac: String,
}

#[server(GetPcs, "/api")]
pub async fn get_pcs() -> Result<Vec<Pc>, ServerFnError> {
    server::read_pcs().map_err(ServerFnError::ServerError)
}

#[server(WakePc, "/api")]
pub async fn wake_pc(mac: String) -> Result<(), ServerFnError> {
    let pcs = server::read_pcs().map_err(ServerFnError::ServerError)?;
    if !pcs.iter().any(|pc| pc.mac.eq_ignore_ascii_case(&mac)) {
        return Err(ServerFnError::ServerError("PC not found".into()));
    }
    let pc = pcs
        .into_iter()
        .find(|pc| pc.mac.eq_ignore_ascii_case(&mac))
        .expect("PC was checked above");
    server::send_magic_packet(&pc.mac, &pc.ip).map_err(ServerFnError::ServerError)
}

#[server(SavePc, "/api")]
pub async fn save_pc(old_mac: Option<String>, pc: Pc) -> Result<Vec<Pc>, ServerFnError> {
    server::validate_pc(&pc).map_err(ServerFnError::ServerError)?;
    let mut pcs = server::read_pcs().map_err(ServerFnError::ServerError)?;

    if let Some(old_mac) = old_mac {
        let existing = pcs
            .iter_mut()
            .find(|existing| existing.mac.eq_ignore_ascii_case(&old_mac))
            .ok_or_else(|| ServerFnError::ServerError("PC not found".into()))?;
        *existing = pc;
    } else {
        if pcs
            .iter()
            .any(|existing| existing.mac.eq_ignore_ascii_case(&pc.mac))
        {
            return Err(ServerFnError::ServerError(
                "A PC with that MAC already exists".into(),
            ));
        }
        pcs.push(pc);
    }

    server::write_pcs(&pcs).map_err(ServerFnError::ServerError)?;
    Ok(pcs)
}

#[server(DeletePc, "/api")]
pub async fn delete_pc(mac: String) -> Result<Vec<Pc>, ServerFnError> {
    let mut pcs = server::read_pcs().map_err(ServerFnError::ServerError)?;
    let original_len = pcs.len();
    pcs.retain(|pc| !pc.mac.eq_ignore_ascii_case(&mac));
    if pcs.len() == original_len {
        return Err(ServerFnError::ServerError("PC not found".into()));
    }
    server::write_pcs(&pcs).map_err(ServerFnError::ServerError)?;
    Ok(pcs)
}

#[component]
pub fn App() -> impl IntoView {
    let pcs = create_resource(|| (), |_| get_pcs());
    let wake = create_action(|mac: &String| {
        let mac = mac.clone();
        async move { wake_pc(mac).await }
    });
    let save = create_action(|request: &(Option<String>, Pc)| {
        let (old_mac, pc) = request.clone();
        async move { save_pc(old_mac, pc).await }
    });
    let delete = create_action(|mac: &String| {
        let mac = mac.clone();
        async move { delete_pc(mac).await }
    });
    let editing = create_rw_signal(None::<Pc>);
    let show_settings = create_rw_signal(false);
    let form_name = create_rw_signal(String::new());
    let form_ip = create_rw_signal(String::new());
    let form_mac = create_rw_signal(String::new());

    let refresh = move |result: Result<Vec<Pc>, ServerFnError>| {
        if result.is_ok() {
            pcs.refetch();
            editing.set(None);
            form_name.set(String::new());
            form_ip.set(String::new());
            form_mac.set(String::new());
        }
    };

    view! {
        <link rel="stylesheet" href="/style/main.css"/>
        <main class="app-shell">
            <div class="ambient ambient-purple"></div>
            <div class="ambient ambient-cyan"></div>
            <div class="noise"></div>
            <header class="topbar">
                <a class="brand" href="/">
                    <span class="brand-mark"><span></span></span>
                    <span>
                        <strong>"WOL"</strong>
                        <small>"WAKE ON LAN"</small>
                    </span>
                </a>
                <button class="settings-trigger" on:click=move |_| show_settings.update(|value| *value = !*value)>
                    <span class="settings-icon">"⚙"</span>
                    "Manage PCs"
                </button>
            </header>
            <section class="machines-header">
                <div>
                    <h2>"Available machines"</h2>
                </div>
                <span class="machine-count">
                    {move || pcs.get().and_then(|result| result.as_ref().ok().map(|items| items.len())).unwrap_or(0)}
                    " registered"
                </span>
            </section>
            <Suspense fallback=|| view! { <p>"Loading..."</p> }>
                {move || pcs.get().map(|result| match result {
                    Ok(pcs) => {
                        let has_pcs = !pcs.is_empty();
                        view! {
                        <section class="pc-grid">
                            {pcs.into_iter().map(|pc| {
                                let wake_mac = pc.mac.clone();
                                let edit_pc = pc.clone();
                                view! {
                                    <article class="pc-card">
                                        <div class="card-topline">
                                            <span class="status-chip"><i></i>"READY"</span>
                                            <code>{pc.ip.clone()}</code>
                                        </div>
                                        <div class="pc-identity">
                                            <div class="pc-avatar"><span></span></div>
                                            <div>
                                                <h3>{pc.name.clone()}</h3>
                                                <p>{pc.mac.clone()}</p>
                                            </div>
                                        </div>
                                        <button class="wake-button" on:click=move |_| wake.dispatch(wake_mac.clone())>
                                            <span class="wake-symbol">"↯"</span>
                                            "Wake machine"
                                            <span class="button-arrow">"↗"</span>
                                        </button>
                                        {move || wake.value().get().and_then(|result| result.err()).map(|error| view! {
                                            <p class="action-error">{error.to_string()}</p>
                                        })}
                                    {move || if show_settings.get() {
                                        let pc = edit_pc.clone();
                                        view! { <button class="edit-button" on:click=move |_| {
                                            editing.set(Some(pc.clone()));
                                            form_name.set(pc.name.clone());
                                            form_ip.set(pc.ip.clone());
                                            form_mac.set(pc.mac.clone());
                                        }>"Edit target"</button> }.into_view()
                                    } else { ().into_view() }}
                                    </article>
                                }
                            }).collect_view()}
                            {if !has_pcs {
                                view! {
                                    <div class="empty-state">
                                        <div class="empty-icon">"+"</div>
                                        <h3>"No targets configured"</h3>
                                        <p>"Open Manage PCs to add your first gaming machine."</p>
                                    </div>
                                }.into_view()
                            } else { ().into_view() }}
                        </section>
                        }.into_view()
                    },
                    Err(error) => view! { <p class="action-error">{error.to_string()}</p> }.into_view(),
                })}
            </Suspense>
            {move || if show_settings.get() {
                view! {
                    <div class="modal-backdrop">
                        <section class="settings-modal">
                            <div class="modal-heading">
                                <div>
                                    <h2>{move || if editing.get().is_some() { "Edit target" } else { "Add a machine" }}</h2>
                                </div>
                                <button class="close-button" on:click=move |_| show_settings.set(false)>"×"</button>
                            </div>
                        <form class="pc-form" on:submit=move |event| {
                            event.prevent_default();
                            let old_mac = editing.get().map(|pc| pc.mac);
                            save.dispatch((old_mac, Pc {
                                name: form_name.get(), ip: form_ip.get(), mac: form_mac.get()
                            }));
                        }>
                            <label>
                                <span>"Display name"</span>
                                <input
                                    placeholder="e.g. Main Rig"
                                    prop:value=form_name
                                    on:input=move |event| form_name.set(event_target_value(&event))
                                />
                            </label><br/>
                            <div class="form-row">
                            <label>
                                <span>"IP address"</span>
                                <input
                                    placeholder="192.168.1.100"
                                    prop:value=form_ip
                                    on:input=move |event| form_ip.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"MAC address"</span>
                                <input
                                    placeholder="AA:BB:CC:DD:EE:FF"
                                    prop:value=form_mac
                                    on:input=move |event| form_mac.set(event_target_value(&event))
                                />
                            </label>
                            </div>
                            <div class="form-actions">
                                <button class="primary-button" type="submit">"Save"</button>
                                <button class="ghost-button" type="button" on:click=move |_| {
                                    editing.set(None);
                                    show_settings.set(false);
                                }>"Cancel"</button>
                            </div>
                        </form>
                        <div class="remove-list">
                            <div class="remove-heading">
                                <p class="eyebrow">"DANGER ZONE"</p>
                                <span>"Remove"</span>
                            </div>
                        {move || pcs.get().and_then(|result| result.ok()).map(|pcs| view! {
                            {pcs.into_iter().map(|pc| {
                                let mac = pc.mac.clone();
                                view! {
                                    <div class="remove-row">
                                        <span>{pc.name}</span>
                                        <button class="remove-button" on:click=move |_| delete.dispatch(mac.clone())>"Remove"</button>
                                    </div>
                                }
                            }).collect_view()}
                        })}
                        </div>
                        {move || save.value().get().and_then(|result| result.err()).map(|error| view! {
                            <p>{error.to_string()}</p>
                        })}
                        {move || delete.value().get().and_then(|result| result.err()).map(|error| view! {
                            <p>{error.to_string()}</p>
                        })}
                        </section>
                    </div>
                }.into_view()
            } else { ().into_view() }}
            {move || save.value().get().map(|result| { refresh(result); ().into_view() })}
            {move || delete.value().get().map(|result| { refresh(result); ().into_view() })}
        </main>
    }
}

#[cfg(feature = "hydrate")]
#[wasm_bindgen]
pub fn hydrate() {
    mount_to_body(App);
}

#[cfg(feature = "ssr")]
mod server {
    use super::Pc;
    use std::{
        fs,
        net::{IpAddr, SocketAddr, UdpSocket},
        path::PathBuf,
        sync::{Mutex, OnceLock},
    };

    static FILE_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

    fn pcs_path() -> PathBuf {
        std::env::var("WOL_DATA_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("/data/pcs.json"))
    }

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        FILE_LOCK
            .get_or_init(|| Mutex::new(()))
            .lock()
            .expect("file lock poisoned")
    }

    pub fn read_pcs() -> Result<Vec<Pc>, String> {
        let _guard = lock();
        let path = pcs_path();
        if !path.exists() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            fs::write(&path, "[]\n").map_err(|error| error.to_string())?;
        }
        let content = fs::read_to_string(path).map_err(|error| error.to_string())?;
        serde_json::from_str(&content).map_err(|error| error.to_string())
    }

    pub fn write_pcs(pcs: &[Pc]) -> Result<(), String> {
        let _guard = lock();
        let path = pcs_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let temp_path = path.with_extension("tmp");
        let content = serde_json::to_string_pretty(pcs).map_err(|error| error.to_string())? + "\n";
        fs::write(&temp_path, content).map_err(|error| error.to_string())?;
        fs::rename(temp_path, path).map_err(|error| error.to_string())
    }

    pub fn validate_pc(pc: &Pc) -> Result<(), String> {
        if pc.name.trim().is_empty() || pc.name.len() > 100 {
            return Err("Name is required and must be at most 100 characters".into());
        }
        pc.ip
            .parse::<IpAddr>()
            .map_err(|_| "Invalid IP address".to_string())?;
        let mac = pc.mac.replace([':', '-', '.'], "");
        if mac.len() != 12 || !mac.chars().all(|character| character.is_ascii_hexdigit()) {
            return Err("MAC must contain 12 hexadecimal digits".into());
        }
        Ok(())
    }

    pub fn send_magic_packet(mac: &str, ip: &str) -> Result<(), String> {
        let bytes = mac.replace([':', '-', '.'], "");
        let mac = (0..12)
            .step_by(2)
            .map(|index| u8::from_str_radix(&bytes[index..index + 2], 16))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())?;
        let mut packet = vec![0xff; 6];
        packet.extend(mac.iter().copied().cycle().take(16 * 6));
        let socket = UdpSocket::bind(SocketAddr::from(([0, 0, 0, 0], 0)))
            .map_err(|error| error.to_string())?;
        socket
            .set_broadcast(true)
            .map_err(|error| error.to_string())?;
        let broadcast = match ip.parse::<IpAddr>().map_err(|error| error.to_string())? {
            IpAddr::V4(address) => {
                let octets = address.octets();
                Some(SocketAddr::from((
                    [octets[0], octets[1], octets[2], 255],
                    9,
                )))
            }
            IpAddr::V6(_) => None,
        };

        if let Some(broadcast) = broadcast {
            if socket.send_to(&packet, broadcast).is_ok() {
                return Ok(());
            }
        }

        socket
            .send_to(&packet, format!("{ip}:9"))
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
}
