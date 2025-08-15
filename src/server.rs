use std::sync::Arc;
use tokio::sync::RwLock;
use warp::Filter;
use serde_json::json;
use crate::{WindowManager, GridSystem, WidgetManager, ConfigManager};

pub async fn start_server(
    window_manager: Arc<RwLock<WindowManager>>,
    grid_system: Arc<RwLock<GridSystem>>,
    widget_manager: Arc<RwLock<WidgetManager>>,
    config_manager: Arc<RwLock<ConfigManager>>,
) {
    let cors = warp::cors()
        .allow_any_origin()
        .allow_headers(vec!["content-type"])
        .allow_methods(vec!["GET", "POST", "PUT", "DELETE"]);

    let windows_route = warp::path("api")
        .and(warp::path("windows"))
        .and(warp::get())
        .and(with_window_manager(window_manager.clone()))
        .and_then(get_windows);

    let grid_route = warp::path("api")
        .and(warp::path("grid"))
        .and(warp::get())
        .and(with_grid_system(grid_system.clone()))
        .and_then(get_grid);

    let widgets_route = warp::path("api")
        .and(warp::path("widgets"))
        .and(warp::get())
        .and(with_widget_manager(widget_manager.clone()))
        .and_then(get_widgets);

    let config_route = warp::path("api")
        .and(warp::path("config"))
        .and(warp::get())
        .and(with_config_manager(config_manager.clone()))
        .and_then(get_config);

    let move_window_route = warp::path("api")
        .and(warp::path("windows"))
        .and(warp::path("move"))
        .and(warp::post())
        .and(warp::body::json())
        .and(with_window_manager(window_manager.clone()))
        .and_then(move_window);

    let snap_window_route = warp::path("api")
        .and(warp::path("windows"))
        .and(warp::path("snap"))
        .and(warp::post())
        .and(warp::body::json())
        .and(with_window_manager(window_manager.clone()))
        .and_then(snap_window);

    let create_widget_route = warp::path("api")
        .and(warp::path("widgets"))
        .and(warp::post())
        .and(warp::body::json())
        .and(with_widget_manager(widget_manager.clone()))
        .and_then(create_widget);

    let update_config_route = warp::path("api")
        .and(warp::path("config"))
        .and(warp::post())
        .and(warp::body::json())
        .and(with_config_manager(config_manager.clone()))
        .and_then(update_config);

    let static_files = warp::path("static")
        .and(warp::fs::dir("static"));

    let index = warp::path::end()
        .and(warp::fs::file("static/index.html"));

    let routes = windows_route
        .or(grid_route)
        .or(widgets_route)
        .or(config_route)
        .or(move_window_route)
        .or(snap_window_route)
        .or(create_widget_route)
        .or(update_config_route)
        .or(static_files)
        .or(index)
        .with(cors);

    warp::serve(routes)
        .run(([127, 0, 0, 1], 8080))
        .await;
}

fn with_window_manager(
    wm: Arc<RwLock<WindowManager>>,
) -> impl Filter<Extract = (Arc<RwLock<WindowManager>>,), Error = std::convert::Infallible> + Clone {
    warp::any().map(move || wm.clone())
}

fn with_grid_system(
    gs: Arc<RwLock<GridSystem>>,
) -> impl Filter<Extract = (Arc<RwLock<GridSystem>>,), Error = std::convert::Infallible> + Clone {
    warp::any().map(move || gs.clone())
}

fn with_widget_manager(
    wm: Arc<RwLock<WidgetManager>>,
) -> impl Filter<Extract = (Arc<RwLock<WidgetManager>>,), Error = std::convert::Infallible> + Clone {
    warp::any().map(move || wm.clone())
}

fn with_config_manager(
    cm: Arc<RwLock<ConfigManager>>,
) -> impl Filter<Extract = (Arc<RwLock<ConfigManager>>,), Error = std::convert::Infallible> + Clone {
    warp::any().map(move || cm.clone())
}

async fn get_windows(
    window_manager: Arc<RwLock<WindowManager>>,
) -> Result<impl warp::Reply, warp::Rejection> {
    let wm = window_manager.read().await;
    let windows = wm.get_all_windows();
    Ok(warp::reply::json(&json!({ "windows": windows })))
}

async fn get_grid(
    grid_system: Arc<RwLock<GridSystem>>,
) -> Result<impl warp::Reply, warp::Rejection> {
    let gs = grid_system.read().await;
    Ok(warp::reply::json(&json!({
        "layout": gs.current_layout,
        "cells": gs.cells
    })))
}

async fn get_widgets(
    widget_manager: Arc<RwLock<WidgetManager>>,
) -> Result<impl warp::Reply, warp::Rejection> {
    let wm = widget_manager.read().await;
    let widgets = wm.get_all_widgets();
    Ok(warp::reply::json(&json!({ "widgets": widgets })))
}

async fn get_config(
    config_manager: Arc<RwLock<ConfigManager>>,
) -> Result<impl warp::Reply, warp::Rejection> {
    let cm = config_manager.read().await;
    let config = cm.get_config();
    Ok(warp::reply::json(&json!({ "config": config })))
}

async fn move_window(
    body: serde_json::Value,
    window_manager: Arc<RwLock<WindowManager>>,
) -> Result<impl warp::Reply, warp::Rejection> {
    let hwnd = body["hwnd"].as_i64().unwrap_or(0) as isize;
    let position = serde_json::from_value(body["position"].clone()).unwrap();
    
    let mut wm = window_manager.write().await;
    let success = wm.move_window_to_grid(hwnd as *mut _, position).await;
    
    Ok(warp::reply::json(&json!({ "success": success })))
}

async fn snap_window(
    body: serde_json::Value,
    window_manager: Arc<RwLock<WindowManager>>,
) -> Result<impl warp::Reply, warp::Rejection> {
    let hwnd = body["hwnd"].as_i64().unwrap_or(0) as isize;
    
    let mut wm = window_manager.write().await;
    let success = wm.snap_window_to_grid(hwnd as *mut _).await;
    
    Ok(warp::reply::json(&json!({ "success": success })))
}

async fn create_widget(
    widget: crate::widgets::Widget,
    widget_manager: Arc<RwLock<WidgetManager>>,
) -> Result<impl warp::Reply, warp::Rejection> {
    let mut wm = widget_manager.write().await;
    let id = wm.create_widget(widget);
    
    Ok(warp::reply::json(&json!({ "id": id })))
}

async fn update_config(
    config: serde_json::Value,
    config_manager: Arc<RwLock<ConfigManager>>,
) -> Result<impl warp::Reply, warp::Rejection> {
    let mut cm = config_manager.write().await;
    let success = match cm.import_config(&config.to_string()) {
        Ok(_) => {
            cm.save_config().is_ok()
        }
        Err(_) => false,
    };
    
    Ok(warp::reply::json(&json!({ "success": success })))
}
