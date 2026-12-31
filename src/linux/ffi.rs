//! GTK 3 ve WebKitGTK'nin kullandığımız kadarı.
//!
//! Bütün nesneler tipsiz işaretçidir (`P`). Değişken sayıda argüman alan C işlevleri,
//! kullandığımız her argüman listesi için ayrı adla bildirilir (`link_name`).

use std::ffi::{CString, c_char, c_void};

pub type P = *mut c_void;
/// Sonu 0 olan C metni
pub type S = *const c_char;

pub const NULL: P = std::ptr::null_mut();

pub fn c(text: &str) -> CString {
    let bytes: Vec<u8> = text.bytes().filter(|b| *b != 0).collect();
    CString::new(bytes).unwrap_or_default()
}

/// C metnini kopyalar; null için boş metin verir.
pub fn text(s: S) -> String {
    if s.is_null() {
        return String::new();
    }
    let bytes = unsafe { std::slice::from_raw_parts(s as *const u8, strlen(s)) };
    String::from_utf8_lossy(bytes).to_string()
}

/// `text` gibi, ama C'nin verdiği belleği de serbest bırakır.
pub fn take_text(s: *mut c_char) -> String {
    let copy = text(s as S);
    unsafe { g_free(s as P) };
    copy
}

unsafe extern "C" {
    fn strlen(s: S) -> usize;

    // --- GLib ---
    pub fn g_free(p: P);
    pub fn g_strfreev(p: *mut *mut c_char);
    pub fn g_object_unref(o: P);
    pub fn g_object_ref(o: P) -> P;
    pub fn g_bytes_new(data: *const u8, size: usize) -> P;
    pub fn g_bytes_unref(b: P);
    pub fn g_list_free(list: P);
    pub fn g_list_append(list: P, data: P) -> P;
    pub fn g_get_monotonic_time() -> i64;
    pub fn g_get_user_special_dir(dir: i32) -> S;
    pub fn g_timeout_add_seconds(secs: u32, f: extern "C" fn(P) -> i32, data: P) -> u32;
    pub fn g_idle_add(f: extern "C" fn(P) -> i32, data: P) -> u32;
    pub fn g_spawn_command_line_sync(cmd: S, out: P, err: P, status: *mut i32, error: P) -> i32;
    pub fn g_setenv(name: S, value: S, overwrite: i32) -> i32;
    pub fn g_unsetenv(name: S);
    pub fn g_quark_to_string(quark: u32) -> S;
    pub fn eglQueryString(display: P, name: i32) -> S;
    pub fn g_set_prgname(name: S);
    pub fn g_application_run(app: P, argc: i32, argv: *const S) -> i32;
    pub fn g_application_quit(app: P);
    pub fn g_application_command_line_get_arguments(line: P, argc: *mut i32) -> *mut *mut c_char;
    pub fn g_application_command_line_get_cwd(line: P) -> S;

    #[link_name = "g_signal_connect_data"]
    pub fn on2(o: P, name: S, f: extern "C" fn(P, P), data: P, free: P, flags: i32) -> u64;
    #[link_name = "g_signal_connect_data"]
    pub fn on3(o: P, name: S, f: extern "C" fn(P, P, P), data: P, free: P, flags: i32) -> u64;
    #[link_name = "g_signal_connect_data"]
    pub fn on3_int(o: P, name: S, f: extern "C" fn(P, i32, P), data: P, free: P, flags: i32) -> u64;
    #[link_name = "g_signal_connect_data"]
    pub fn on4_int(o: P, name: S, f: extern "C" fn(P, P, u32, P), data: P, free: P, flags: i32) -> u64;
    #[link_name = "g_signal_connect_data"]
    pub fn ask2(o: P, name: S, f: extern "C" fn(P, P) -> i32, data: P, free: P, flags: i32) -> u64;
    #[link_name = "g_signal_connect_data"]
    pub fn ask3(o: P, name: S, f: extern "C" fn(P, P, P) -> i32, data: P, free: P, flags: i32) -> u64;
    #[link_name = "g_signal_connect_data"]
    pub fn ask3_text(o: P, name: S, f: extern "C" fn(P, S, P) -> i32, data: P, free: P, flags: i32) -> u64;
    #[link_name = "g_signal_connect_data"]
    pub fn ask4_tls(o: P, name: S, f: extern "C" fn(P, P, u32, P) -> i32, data: P, free: P, flags: i32) -> u64;
    #[link_name = "g_signal_connect_data"]
    pub fn ask4(o: P, name: S, f: extern "C" fn(P, P, P, P) -> i32, data: P, free: P, flags: i32) -> u64;
    #[link_name = "g_signal_connect_data"]
    pub fn ask4_int(o: P, name: S, f: extern "C" fn(P, P, i32, P) -> i32, data: P, free: P, flags: i32) -> u64;
    #[link_name = "g_signal_connect_data"]
    pub fn ask5_tls(o: P, name: S, f: extern "C" fn(P, S, P, u32, P) -> i32, data: P, free: P, flags: i32) -> u64;
    #[link_name = "g_signal_connect_data"]
    pub fn ask5_failed(o: P, name: S, f: extern "C" fn(P, i32, S, P, P) -> i32, data: P, free: P, flags: i32) -> u64;
    #[link_name = "g_signal_connect_data"]
    pub fn make3(o: P, name: S, f: extern "C" fn(P, P, P) -> P, data: P, free: P, flags: i32) -> u64;

    #[link_name = "g_object_new"]
    pub fn new_with_2(kind: usize, k1: S, v1: P, k2: S, v2: P, end: P) -> P;
    #[link_name = "g_object_new"]
    pub fn new_with_3(kind: usize, k1: S, v1: P, k2: S, v2: P, k3: S, v3: P, end: P) -> P;
    #[link_name = "g_object_set"]
    pub fn set_int(o: P, name: S, value: i32, end: P);

    // --- GDK ---
    pub fn gdk_event_get_keyval(event: P, keyval: *mut u32) -> i32;
    pub fn gdk_event_get_state(event: P, state: *mut u32) -> i32;
    pub fn gdk_event_get_button(event: P, button: *mut u32) -> i32;
    pub fn gdk_keyval_to_lower(keyval: u32) -> u32;
    pub fn gdk_screen_get_default() -> P;
    pub fn gdk_atom_intern_static_string(name: S) -> P;

    // --- GTK ---
    pub fn gtk_application_new(id: S, flags: i32) -> P;
    pub fn gtk_application_window_new(app: P) -> P;
    pub fn gtk_window_set_title(w: P, title: S);
    pub fn gtk_window_set_default_size(w: P, width: i32, height: i32);
    pub fn gtk_window_present(w: P);
    pub fn gtk_window_unfullscreen(w: P);
    pub fn gtk_container_add(parent: P, child: P);
    pub fn gtk_container_set_border_width(w: P, width: u32);
    pub fn gtk_box_new(vertical: i32, spacing: i32) -> P;
    pub fn gtk_box_pack_start(parent: P, child: P, expand: i32, fill: i32, padding: u32);
    pub fn gtk_box_pack_end(parent: P, child: P, expand: i32, fill: i32, padding: u32);
    pub fn gtk_scrolled_window_set_propagate_natural_width(s: P, on: i32);
    pub fn gtk_scrolled_window_get_hadjustment(s: P) -> P;
    pub fn gtk_adjustment_clamp_page(a: P, lower: f64, upper: f64);
    pub fn gtk_widget_translate_coordinates(from: P, to: P, x: i32, y: i32, out_x: *mut i32, out_y: *mut i32) -> i32;
    pub fn gtk_container_remove(container: P, child: P);
    pub fn gtk_widget_get_parent(w: P) -> P;
    pub fn gtk_overlay_new() -> P;
    pub fn gtk_overlay_add_overlay(o: P, w: P);
    pub fn gtk_overlay_set_overlay_pass_through(o: P, w: P, pass: i32);
    pub fn gtk_label_new(text: S) -> P;
    pub fn gtk_label_set_text(l: P, text: S);
    pub fn gtk_label_set_ellipsize(l: P, mode: i32);
    pub fn gtk_label_set_width_chars(l: P, n: i32);
    pub fn gtk_label_set_max_width_chars(l: P, n: i32);
    pub fn gtk_label_set_xalign(l: P, x: f32);
    pub fn gtk_button_new_with_label(text: S) -> P;
    pub fn gtk_button_new_from_icon_name(name: S, size: i32) -> P;
    pub fn gtk_button_set_label(b: P, text: S);
    pub fn gtk_event_box_new() -> P;
    pub fn gtk_scrolled_window_new(h: P, v: P) -> P;
    pub fn gtk_flow_box_new() -> P;
    pub fn gtk_flow_box_set_selection_mode(b: P, mode: i32);
    pub fn gtk_popover_new(relative: P) -> P;
    pub fn gtk_popover_popup(p: P);
    pub fn gtk_popover_popdown(p: P);
    pub fn gtk_widget_set_margin_start(w: P, px: i32);
    pub fn gtk_widget_set_margin_end(w: P, px: i32);
    pub fn gtk_widget_get_allocated_width(w: P) -> i32;
    /// Gizli parça için 0
    pub fn gtk_widget_get_preferred_width(w: P, least: *mut i32, natural: *mut i32);
    pub fn gtk_paned_set_position(p: P, position: i32);
    pub fn gtk_separator_new(vertical: i32) -> P;
    pub fn gtk_notebook_get_tab_pos(n: P) -> i32;
    pub fn gtk_entry_new() -> P;
    pub fn gtk_entry_set_text(e: P, text: S);
    pub fn gtk_entry_get_text(e: P) -> S;
    pub fn gtk_entry_set_placeholder_text(e: P, text: S);
    pub fn gtk_entry_set_progress_fraction(e: P, fraction: f64);
    pub fn gtk_entry_set_icon_from_icon_name(e: P, position: i32, name: S);
    pub fn gtk_entry_set_icon_tooltip_text(e: P, position: i32, text: S);
    pub fn gtk_entry_set_completion(e: P, completion: P);
    pub fn gtk_editable_select_region(e: P, start: i32, end: i32);
    pub fn gtk_editable_set_position(e: P, position: i32);
    pub fn gtk_entry_completion_new() -> P;
    pub fn gtk_entry_completion_set_model(c: P, model: P);
    pub fn gtk_entry_completion_set_text_column(c: P, column: i32);
    pub fn gtk_entry_completion_set_minimum_key_length(c: P, n: i32);
    pub fn gtk_entry_completion_set_match_func(c: P, f: extern "C" fn(P, S, P, P) -> i32, data: P, free: P);
    pub fn gtk_list_store_newv(n: i32, types: *const usize) -> P;
    pub fn gtk_list_store_clear(s: P);
    #[link_name = "gtk_list_store_insert_with_values"]
    pub fn store_add(s: P, iter: P, position: i32, c1: i32, v1: S, c2: i32, v2: S, end: i32);
    #[link_name = "gtk_tree_model_get"]
    pub fn model_get_text(model: P, iter: P, column: i32, out: *mut *mut c_char, end: i32);
    pub fn gtk_notebook_new() -> P;
    pub fn gtk_notebook_insert_page(n: P, child: P, label: P, position: i32) -> i32;
    pub fn gtk_notebook_remove_page(n: P, page: i32);
    pub fn gtk_notebook_page_num(n: P, child: P) -> i32;
    pub fn gtk_notebook_get_nth_page(n: P, page: i32) -> P;
    pub fn gtk_notebook_get_n_pages(n: P) -> i32;
    pub fn gtk_notebook_get_current_page(n: P) -> i32;
    pub fn gtk_notebook_set_current_page(n: P, page: i32);
    pub fn gtk_notebook_set_show_border(n: P, on: i32);
    pub fn gtk_notebook_set_show_tabs(n: P, on: i32);
    pub fn gtk_notebook_set_tab_reorderable(n: P, child: P, on: i32);
    pub fn gtk_widget_show_all(w: P);
    pub fn gtk_widget_show(w: P);
    pub fn gtk_widget_hide(w: P);
    pub fn gtk_widget_destroy(w: P);
    pub fn gtk_widget_grab_focus(w: P);
    pub fn gtk_widget_has_focus(w: P) -> i32;
    pub fn gtk_widget_set_sensitive(w: P, on: i32);
    pub fn gtk_widget_set_tooltip_text(w: P, text: S);
    pub fn gtk_widget_set_halign(w: P, align: i32);
    pub fn gtk_widget_set_valign(w: P, align: i32);
    pub fn gtk_widget_set_size_request(w: P, width: i32, height: i32);
    pub fn gtk_widget_set_no_show_all(w: P, on: i32);
    pub fn gtk_widget_get_style_context(w: P) -> P;
    pub fn gtk_style_context_add_class(s: P, name: S);
    pub fn gtk_style_context_remove_class(s: P, name: S);
    pub fn gtk_style_context_add_provider_for_screen(screen: P, provider: P, priority: u32);
    pub fn gtk_css_provider_new() -> P;
    pub fn gtk_css_provider_load_from_data(p: P, data: S, len: isize, error: P) -> i32;
    pub fn gtk_settings_get_default() -> P;
    pub fn gtk_clipboard_get(atom: P) -> P;
    pub fn gtk_clipboard_set_text(cb: P, text: S, len: i32);
    pub fn gtk_show_uri_on_window(parent: P, uri: S, time: u32, error: P) -> i32;

    pub fn gtk_header_bar_new() -> P;
    pub fn gtk_header_bar_set_show_close_button(h: P, on: i32);
    pub fn gtk_header_bar_set_custom_title(h: P, title: P);
    pub fn gtk_header_bar_pack_start(h: P, child: P);
    pub fn gtk_header_bar_pack_end(h: P, child: P);
    pub fn gtk_window_set_titlebar(w: P, titlebar: P);
    pub fn gtk_window_set_icon(w: P, pixbuf: P);
    pub fn gtk_button_new() -> P;
    pub fn gtk_entry_set_width_chars(e: P, n: i32);
    pub fn gtk_widget_set_hexpand(w: P, on: i32);
    pub fn gtk_widget_get_visible(w: P) -> i32;
    pub fn gtk_image_new() -> P;
    pub fn gtk_image_set_from_surface(i: P, surface: P);
    pub fn gtk_widget_get_scale_factor(w: P) -> i32;
    pub fn gdk_cairo_surface_create_from_pixbuf(pixbuf: P, scale: i32, window: P) -> P;
    pub fn gtk_image_set_from_icon_name(i: P, name: S, size: i32);
    pub fn gtk_flow_box_set_max_children_per_line(b: P, n: u32);
    pub fn gtk_flow_box_set_min_children_per_line(b: P, n: u32);
    pub fn gtk_flow_box_set_homogeneous(b: P, on: i32);
    pub fn gtk_flow_box_set_row_spacing(b: P, n: u32);
    pub fn gtk_flow_box_set_column_spacing(b: P, n: u32);
    pub fn gtk_notebook_set_tab_pos(n: P, position: i32);
    pub fn gtk_scrolled_window_set_policy(w: P, horizontal: i32, vertical: i32);
    pub fn gtk_paned_new(vertical: i32) -> P;
    pub fn gtk_paned_pack1(p: P, child: P, resize: i32, shrink: i32);
    pub fn gtk_paned_pack2(p: P, child: P, resize: i32, shrink: i32);
    pub fn gtk_combo_box_text_new() -> P;
    pub fn gtk_combo_box_text_append(c: P, id: S, text: S);
    pub fn gtk_combo_box_set_active_id(c: P, id: S) -> i32;
    pub fn gtk_combo_box_text_get_active_text(c: P) -> *mut c_char;
    pub fn gtk_text_view_new() -> P;
    pub fn gtk_text_view_get_buffer(v: P) -> P;
    pub fn gtk_text_view_set_editable(v: P, on: i32);
    pub fn gtk_text_view_set_wrap_mode(v: P, mode: i32);
    pub fn gtk_text_buffer_set_text(b: P, text: S, len: i32);
    pub fn gtk_text_buffer_get_bounds(b: P, start: P, end: P);
    pub fn gtk_text_buffer_get_text(b: P, start: P, end: P, hidden: i32) -> *mut c_char;
    pub fn g_object_set_data(object: P, key: S, data: P);
    pub fn g_object_set_data_full(o: P, key: S, data: P, free: extern "C" fn(P));
    pub fn g_object_get_data(o: P, key: S) -> P;
    pub fn g_strdup(s: S) -> *mut c_char;
    pub fn g_spawn_command_line_async(cmd: S, error: P) -> i32;
    pub fn g_memory_input_stream_new_from_data(data: *const u8, len: isize, free: P) -> P;
    pub fn gdk_pixbuf_new_from_stream_at_scale(s: P, w: i32, h: i32, keep: i32, cancel: P, error: P) -> P;
    pub fn gdk_pixbuf_get_from_surface(s: P, x: i32, y: i32, w: i32, h: i32) -> P;
    pub fn gdk_pixbuf_scale_simple(p: P, w: i32, h: i32, mode: i32) -> P;
    pub fn cairo_image_surface_get_width(s: P) -> i32;
    pub fn cairo_image_surface_get_height(s: P) -> i32;
    pub fn cairo_surface_write_to_png(s: P, path: S) -> i32;
    pub fn cairo_surface_destroy(s: P);

    // --- libsoup (WebKit'in zaten yüklediği HTTP kütüphanesi) ---
    pub fn soup_session_new() -> P;
    pub fn soup_message_new(method: S, url: S) -> P;
    pub fn soup_message_get_request_headers(m: P) -> P;
    pub fn soup_message_get_response_headers(m: P) -> P;
    pub fn soup_message_headers_replace(h: P, name: S, value: S);
    pub fn soup_message_headers_foreach(h: P, f: extern "C" fn(S, S, P), data: P);
    pub fn soup_message_set_request_body_from_bytes(m: P, kind: S, bytes: P);
    pub fn soup_message_get_uri(m: P) -> P;
    pub fn g_uri_to_string(uri: P) -> *mut c_char;
    pub fn soup_message_get_status(m: P) -> u32;
    pub fn soup_message_get_reason_phrase(m: P) -> S;
    pub fn soup_session_send_and_read_async(s: P, m: P, priority: i32, cancel: P, f: extern "C" fn(P, P, P), data: P);
    pub fn soup_session_send_and_read_finish(s: P, result: P, error: *mut P) -> P;
    pub fn g_bytes_get_data(b: P, size: *mut usize) -> *const u8;
    pub fn g_error_free(e: P);

    // --- WebKit: ortak ---
    pub fn webkit_memory_pressure_settings_new() -> P;
    pub fn webkit_memory_pressure_settings_free(s: P);
    pub fn webkit_memory_pressure_settings_set_memory_limit(s: P, mb: u32);
    pub fn webkit_memory_pressure_settings_set_kill_threshold(s: P, value: f64);
    pub fn webkit_memory_pressure_settings_set_strict_threshold(s: P, value: f64);
    pub fn webkit_memory_pressure_settings_set_conservative_threshold(s: P, value: f64);
    pub fn webkit_memory_pressure_settings_set_poll_interval(s: P, secs: f64);
    pub fn webkit_website_data_manager_set_memory_pressure_settings(s: P);
    pub fn webkit_website_data_manager_new_ephemeral() -> P;
    #[link_name = "webkit_website_data_manager_new"]
    pub fn data_manager_new(k1: S, v1: S, k2: S, v2: S, end: P) -> P;
    pub fn webkit_website_data_manager_set_itp_enabled(m: P, on: i32);
    pub fn webkit_website_data_manager_get_cookie_manager(m: P) -> P;
    pub fn webkit_website_data_manager_fetch(m: P, types: u32, cancel: P, f: extern "C" fn(P, P, P), data: P);
    pub fn webkit_website_data_manager_fetch_finish(m: P, result: P, error: P) -> P;
    pub fn webkit_website_data_manager_remove(m: P, types: u32, list: P, cancel: P, f: P, data: P);
    /// `since`: bu kadar mikrosaniye içinde yazılanlar, 0 = hepsi
    pub fn webkit_website_data_manager_clear(m: P, types: u32, since: i64, cancel: P, f: P, data: P);
    pub fn webkit_website_data_get_name(d: P) -> S;
    pub fn webkit_website_data_unref(d: P);
    pub fn webkit_cookie_manager_set_persistent_storage(m: P, file: S, kind: i32);
    pub fn webkit_web_context_get_type() -> usize;
    pub fn webkit_web_context_get_website_data_manager(ctx: P) -> P;
    pub fn webkit_web_context_set_cache_model(ctx: P, model: i32);
    pub fn webkit_web_context_set_sandbox_enabled(ctx: P, on: i32);
    pub fn webkit_web_context_allow_tls_certificate_for_host(ctx: P, certificate: P, host: S);
    pub fn webkit_user_content_filter_store_new(path: S) -> P;
    pub fn webkit_user_content_filter_store_load(s: P, id: S, cancel: P, f: extern "C" fn(P, P, P), data: P);
    pub fn webkit_user_content_filter_store_load_finish(s: P, result: P, error: P) -> P;
    pub fn webkit_user_content_filter_store_save(s: P, id: S, source: P, cancel: P, f: extern "C" fn(P, P, P), data: P);
    pub fn webkit_user_content_filter_store_save_finish(s: P, result: P, error: *mut P) -> P;

    pub fn webkit_web_context_set_favicon_database_directory(ctx: P, path: S);

    // --- WebKit: sekme başına ---
    pub fn webkit_web_view_get_favicon(v: P) -> P;
    pub fn webkit_web_view_get_snapshot(v: P, region: i32, options: i32, cancel: P, f: extern "C" fn(P, P, P), data: P);
    pub fn webkit_web_view_get_snapshot_finish(v: P, result: P, error: P) -> P;
    pub fn webkit_web_view_evaluate_javascript(v: P, script: S, len: isize, world: S, source: S, cancel: P, f: P, data: P);
    pub fn webkit_user_style_sheet_new(source: S, frames: i32, level: i32, allow: P, block: P) -> P;
    pub fn webkit_user_style_sheet_unref(s: P);
    pub fn webkit_user_content_manager_add_style_sheet(m: P, s: P);
    pub fn webkit_user_content_manager_remove_all_style_sheets(m: P);
    pub fn webkit_user_content_manager_new() -> P;
    pub fn webkit_user_content_manager_add_script(m: P, script: P);
    pub fn webkit_user_content_manager_add_filter(m: P, filter: P);
    pub fn webkit_user_content_manager_remove_all_filters(m: P);
    pub fn webkit_user_content_manager_register_script_message_handler_in_world(m: P, name: S, world: S) -> i32;
    pub fn webkit_user_script_new_for_world(source: S, frames: i32, time: i32, world: S, allow: P, block: P) -> P;
    pub fn webkit_user_script_unref(s: P);
    pub fn webkit_javascript_result_get_js_value(r: P) -> P;
    pub fn jsc_value_to_string(v: P) -> *mut c_char;
    pub fn webkit_settings_new() -> P;
    pub fn webkit_settings_set_enable_page_cache(s: P, on: i32);
    pub fn webkit_settings_set_enable_developer_extras(s: P, on: i32);
    pub fn webkit_settings_set_enable_smooth_scrolling(s: P, on: i32);
    pub fn webkit_settings_set_enable_webgl(s: P, on: i32);
    pub fn webkit_settings_set_enable_javascript(s: P, on: i32);
    pub fn webkit_settings_set_auto_load_images(s: P, on: i32);
    pub fn webkit_settings_set_user_agent(s: P, agent: S);
    pub fn webkit_settings_set_hardware_acceleration_policy(s: P, policy: i32);
    pub fn webkit_web_view_get_type() -> usize;
    pub fn webkit_web_view_get_user_content_manager(v: P) -> P;
    pub fn webkit_web_view_load_alternate_html(v: P, html: S, uri: S, base: S);
    pub fn webkit_web_view_load_uri(v: P, uri: S);
    pub fn webkit_web_view_load_plain_text(v: P, text: S);
    pub fn webkit_web_view_reload(v: P);
    pub fn webkit_web_view_terminate_web_process(v: P);
    pub fn webkit_web_view_reload_bypass_cache(v: P);
    pub fn webkit_web_view_stop_loading(v: P);
    pub fn webkit_web_view_is_loading(v: P) -> i32;
    pub fn webkit_web_view_go_back(v: P);
    pub fn webkit_web_view_go_forward(v: P);
    pub fn webkit_web_view_can_go_back(v: P) -> i32;
    pub fn webkit_web_view_can_go_forward(v: P) -> i32;
    pub fn webkit_web_view_get_uri(v: P) -> S;
    pub fn webkit_web_view_get_title(v: P) -> S;
    pub fn webkit_web_view_get_estimated_load_progress(v: P) -> f64;
    pub fn webkit_web_view_get_zoom_level(v: P) -> f64;
    pub fn webkit_web_view_set_zoom_level(v: P, zoom: f64);
    pub fn webkit_web_view_get_settings(v: P) -> P;
    pub fn webkit_web_view_get_inspector(v: P) -> P;
    pub fn webkit_web_view_is_playing_audio(v: P) -> i32;
    pub fn webkit_web_view_get_tls_info(v: P, certificate: *mut P, errors: *mut u32) -> i32;
    pub fn webkit_web_view_get_find_controller(v: P) -> P;
    pub fn webkit_web_view_get_main_resource(v: P) -> P;
    pub fn webkit_web_view_get_session_state(v: P) -> P;
    pub fn webkit_web_view_restore_session_state(v: P, state: P);
    pub fn webkit_web_view_session_state_new(bytes: P) -> P;
    pub fn webkit_web_view_session_state_serialize(state: P) -> P;
    pub fn webkit_web_view_session_state_unref(state: P);
    pub fn webkit_web_view_get_back_forward_list(v: P) -> P;
    pub fn webkit_back_forward_list_get_current_item(list: P) -> P;
    pub fn webkit_web_view_go_to_back_forward_list_item(v: P, item: P);
    pub fn webkit_web_resource_get_uri(r: P) -> S;
    pub fn webkit_web_resource_get_data(r: P, cancel: P, f: extern "C" fn(P, P, P), data: P);
    pub fn webkit_web_resource_get_data_finish(r: P, result: P, len: *mut usize, error: P) -> *mut u8;
    pub fn webkit_web_inspector_show(i: P);
    pub fn webkit_web_inspector_close(i: P);
    pub fn webkit_web_inspector_get_web_view(i: P) -> P;
    pub fn webkit_find_controller_search(f: P, text: S, options: u32, max: u32);
    pub fn webkit_find_controller_search_next(f: P);
    pub fn webkit_find_controller_search_previous(f: P);
    pub fn webkit_find_controller_search_finish(f: P);
    pub fn webkit_print_operation_new(v: P) -> P;
    pub fn webkit_print_operation_run_dialog(o: P, parent: P) -> i32;
    pub fn webkit_navigation_policy_decision_get_navigation_action(d: P) -> P;
    pub fn webkit_navigation_action_get_request(a: P) -> P;
    pub fn webkit_navigation_action_get_mouse_button(a: P) -> u32;
    pub fn webkit_navigation_action_get_modifiers(a: P) -> u32;
    pub fn webkit_navigation_action_is_user_gesture(a: P) -> i32;
    pub fn webkit_uri_request_get_uri(r: P) -> S;
    pub fn webkit_response_policy_decision_is_mime_type_supported(d: P) -> i32;
    pub fn webkit_policy_decision_ignore(d: P);
    pub fn webkit_policy_decision_download(d: P);
    pub fn webkit_hit_test_result_get_link_uri(h: P) -> S;
    pub fn webkit_download_set_destination(d: P, path: S);
    pub fn webkit_download_get_destination(d: P) -> S;
}
