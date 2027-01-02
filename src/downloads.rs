use std::{
    cell::Cell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};

use serde::Serialize;
use tao::event_loop::EventLoopProxy;
use webview2_com::{
    BytesReceivedChangedEventHandler, DownloadStartingEventHandler,
    Microsoft::Web::WebView2::Win32::*, StateChangedEventHandler, take_pwstr,
};
use windows::core::{HSTRING, Interface, PWSTR};
use wry::WebViewExtWindows;

use crate::Evento;

static SIGUIENTE: AtomicUsize = AtomicUsize::new(1);

#[derive(Clone, Serialize)]
pub struct Actualizacion {
    pub id: usize,
    pub ruta: String,
    pub recibidos: i64,
    pub total: i64,
    pub estado: &'static str,
}

fn destino_disponible(carpeta: &Path, sugerido: &Path) -> Option<PathBuf> {
    let nombre = sugerido.file_name()?;
    let destino = carpeta.join(nombre);
    if !destino.exists() {
        return Some(destino);
    }
    let base = sugerido.file_stem()?.to_string_lossy();
    let extension = sugerido
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    (1..=9999)
        .map(|i| carpeta.join(format!("{base} ({i}){extension}")))
        .find(|p| !p.exists())
}

fn actualizar(
    op: &ICoreWebView2DownloadOperation,
    id: usize,
    ruta: &str,
    estado: &'static str,
    proxy: &EventLoopProxy<Evento>,
) {
    let (mut recibidos, mut total) = (0, -1);
    unsafe {
        let _ = op.BytesReceived(&mut recibidos);
        let _ = op.TotalBytesToReceive(&mut total);
    }
    let _ = proxy.send_event(Evento::Descarga(Actualizacion {
        id,
        ruta: ruta.into(),
        recibidos,
        total,
        estado,
    }));
}

pub fn registrar(vista: &wry::WebView, proxy: &EventLoopProxy<Evento>) {
    let Ok(web) = vista.webview().cast::<ICoreWebView2_4>() else {
        return;
    };
    let proxy = proxy.clone();
    let handler = DownloadStartingEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let op = unsafe { args.DownloadOperation()? };
        let mut ruta = PWSTR::null();
        unsafe {
            args.ResultFilePath(&mut ruta)?;
        }
        let mut ruta = PathBuf::from(take_pwstr(ruta));
        if let Ok(Some(carpeta)) = crate::cargar_valor_configuracion("carpeta_descargas") {
            let carpeta = PathBuf::from(carpeta);
            if carpeta.is_absolute()
                && carpeta.is_dir()
                && let Some(destino) = destino_disponible(&carpeta, &ruta)
            {
                unsafe {
                    args.SetResultFilePath(&HSTRING::from(destino.as_path()))?;
                }
                ruta = destino;
            }
        }
        let id = SIGUIENTE.fetch_add(1, Ordering::Relaxed);
        let ruta = ruta.to_string_lossy().into_owned();
        actualizar(&op, id, &ruta, "En curso", &proxy);
        let (p, r) = (proxy.clone(), ruta.clone());
        let ultimo = Rc::new(Cell::new(-1i64));
        let bytes = BytesReceivedChangedEventHandler::create(Box::new(move |op, _| {
            if let Some(op) = op {
                let mut n = 0;
                unsafe {
                    op.BytesReceived(&mut n)?;
                }
                if n - ultimo.get() >= 262_144 {
                    ultimo.set(n);
                    actualizar(&op, id, &r, "En curso", &p);
                }
            }
            Ok(())
        }));
        let (p, r) = (proxy.clone(), ruta.clone());
        let estado = StateChangedEventHandler::create(Box::new(move |op, _| {
            if let Some(op) = op {
                let mut estado = COREWEBVIEW2_DOWNLOAD_STATE::default();
                unsafe {
                    op.State(&mut estado)?;
                }
                if estado == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                    actualizar(&op, id, &r, "Completada", &p);
                } else if estado == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED {
                    actualizar(&op, id, &r, "Interrumpida", &p);
                }
            }
            Ok(())
        }));
        unsafe {
            op.add_BytesReceivedChanged(&bytes, &mut Default::default())?;
            op.add_StateChanged(&estado, &mut Default::default())?;
        }
        Ok(())
    }));
    if let Err(error) = unsafe { web.add_DownloadStarting(&handler, &mut Default::default()) } {
        eprintln!("No se pudo registrar el seguimiento de descargas: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conserva_el_nombre_del_archivo_sugerido() {
        let destino =
            destino_disponible(Path::new("C:/carpeta"), Path::new("C:/otra/informe.pdf")).unwrap();
        assert_eq!(destino.file_name().unwrap(), "informe.pdf");
        assert!(destino_disponible(Path::new("C:/carpeta"), Path::new("")).is_none());
    }
}
