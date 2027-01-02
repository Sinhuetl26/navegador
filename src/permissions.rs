use crate::Evento;
use serde::Serialize;
use tao::event_loop::EventLoopProxy;
use webview2_com::{
    GetNonDefaultPermissionSettingsCompletedHandler, Microsoft::Web::WebView2::Win32::*,
    SetPermissionStateCompletedHandler, take_pwstr,
};
use windows::core::{HSTRING, Interface, PCWSTR, PWSTR};
use wry::{WebView, WebViewExtWindows};

#[derive(Clone, Serialize)]
pub struct Permiso {
    pub origen: String,
    pub tipo: i32,
    pub estado: i32,
}

fn perfil(vista: &WebView) -> Result<ICoreWebView2Profile4, String> {
    let web = vista
        .webview()
        .cast::<ICoreWebView2_13>()
        .map_err(|e| e.to_string())?;
    unsafe { web.Profile() }
        .map_err(|e| e.to_string())?
        .cast()
        .map_err(|_| "El runtime no permite administrar permisos del perfil.".into())
}

fn origen_valido(texto: &str) -> Option<String> {
    let url = url::Url::parse(texto).ok()?;
    (matches!(url.scheme(), "http" | "https")
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none())
    .then(|| url.origin().ascii_serialization())
}

fn tipo_valido(tipo: i32) -> bool {
    [
        COREWEBVIEW2_PERMISSION_KIND_CAMERA,
        COREWEBVIEW2_PERMISSION_KIND_MICROPHONE,
        COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION,
        COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS,
    ]
    .iter()
    .any(|k| k.0 == tipo)
}

pub fn listar(vista: &WebView, proxy: &EventLoopProxy<Evento>) -> Result<(), String> {
    let perfil = perfil(vista)?;
    let proxy = proxy.clone();
    let handler = GetNonDefaultPermissionSettingsCompletedHandler::create(Box::new(
        move |resultado, lista| {
            let permisos = (|| -> Result<Vec<Permiso>, String> {
                resultado.map_err(|e| e.to_string())?;
                let lista = lista.ok_or("WebView2 no devolvió permisos")?;
                let mut count = 0;
                unsafe { lista.Count(&mut count) }.map_err(|e| e.to_string())?;
                let mut salida = Vec::new();
                for i in 0..count {
                    let item = unsafe { lista.GetValueAtIndex(i) }.map_err(|e| e.to_string())?;
                    let (mut origen, mut tipo, mut estado) = (
                        PWSTR::null(),
                        COREWEBVIEW2_PERMISSION_KIND::default(),
                        COREWEBVIEW2_PERMISSION_STATE::default(),
                    );
                    unsafe {
                        item.PermissionOrigin(&mut origen)
                            .map_err(|e| e.to_string())?;
                        item.PermissionKind(&mut tipo).map_err(|e| e.to_string())?;
                        item.PermissionState(&mut estado)
                            .map_err(|e| e.to_string())?;
                    }
                    let origen = take_pwstr(origen);
                    if tipo_valido(tipo.0) {
                        salida.push(Permiso {
                            origen,
                            tipo: tipo.0,
                            estado: estado.0,
                        });
                    }
                }
                Ok(salida)
            })();
            let _ = proxy.send_event(Evento::Permisos(permisos));
            Ok(())
        },
    ));
    unsafe { perfil.GetNonDefaultPermissionSettings(&handler) }.map_err(|e| e.to_string())
}

pub fn cambiar(
    vista: &WebView,
    proxy: &EventLoopProxy<Evento>,
    origen: &str,
    tipo: i32,
    estado: i32,
) -> Result<(), String> {
    let origen = origen_valido(origen).ok_or("Escribe un origen HTTP o HTTPS válido.")?;
    if !tipo_valido(tipo) || !(0..=2).contains(&estado) {
        return Err("Permiso no válido.".into());
    }
    let perfil = perfil(vista)?;
    let proxy = proxy.clone();
    let handler = SetPermissionStateCompletedHandler::create(Box::new(move |resultado| {
        let _ = proxy.send_event(Evento::PermisosCambiados(
            resultado.map_err(|e| e.to_string()),
        ));
        Ok(())
    }));
    let origen = HSTRING::from(origen);
    unsafe {
        perfil.SetPermissionState(
            COREWEBVIEW2_PERMISSION_KIND(tipo),
            PCWSTR(origen.as_ptr()),
            COREWEBVIEW2_PERMISSION_STATE(estado),
            &handler,
        )
    }
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn permisos_se_limitan_a_origenes_web() {
        assert_eq!(
            origen_valido("https://example.com:8443/ruta?q=1").as_deref(),
            Some("https://example.com:8443")
        );
        assert!(origen_valido("file:///C:/test").is_none());
        assert!(origen_valido("https://user@example.com").is_none());
        assert!(!tipo_valido(-1));
    }
}
