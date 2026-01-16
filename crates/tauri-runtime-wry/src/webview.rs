// Copyright 2019-2024 Tauri Programme within The Commons Conservancy
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT

#[cfg(any(
  target_os = "linux",
  target_os = "dragonfly",
  target_os = "freebsd",
  target_os = "netbsd",
  target_os = "openbsd"
))]
mod imp {
  pub type Webview = webkit2gtk::WebView;
}

#[cfg(target_vendor = "apple")]
mod imp {
  use std::ffi::c_void;

  pub struct Webview {
    pub webview: *mut c_void,
    pub manager: *mut c_void,
    #[cfg(target_os = "macos")]
    pub ns_window: *mut c_void,
    #[cfg(target_os = "ios")]
    pub view_controller: *mut c_void,
  }
}

#[cfg(windows)]
mod imp {
  use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2CompositionController, ICoreWebView2Controller, ICoreWebView2Environment,
  };
  
  /// Windows platform webview - provides access to WebView2 COM interfaces.
  /// 
  /// When using composition mode (via `TAURI_COMPOSITION_CONTROLLER=true` env var),
  /// the `composition_controller` field will be `Some`, allowing you to:
  /// - Get the root visual for DirectComposition integration
  /// - Forward mouse/pointer input via `SendMouseInput`/`SendPointerInput`
  /// - Handle cursor changes
  pub struct Webview {
    pub controller: ICoreWebView2Controller,
    pub environment: ICoreWebView2Environment,
    /// The composition controller, if webview was created with `with_composition_controller(true)`.
    /// Use this for DirectComposition integration - get the visual with `get_RootVisualTarget()`.
    pub composition_controller: Option<ICoreWebView2CompositionController>,
    /// The container HWND used by this webview.
    /// In composition mode, this is the HWND that the WebView2 composition controller was created for.
    /// Use this when creating DirectComposition targets.
    pub container_hwnd: isize,
  }
}

#[cfg(target_os = "android")]
mod imp {
  use wry::JniHandle;
  pub type Webview = JniHandle;
}

pub use imp::*;
