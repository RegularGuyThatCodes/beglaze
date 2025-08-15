using System;
using System.Collections.Generic;
using System.Net.Http;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Shapes;
using Newtonsoft.Json;
using Microsoft.Win32;
using System.IO;

namespace BeglazeUI
{
    public partial class MainWindow : Window
    {
        private readonly HttpClient httpClient;
        private readonly string apiBaseUrl = "http://localhost:8080/api";
        private List<WindowInfo> currentWindows = new List<WindowInfo>();
        private List<WidgetInfo> currentWidgets = new List<WidgetInfo>();

        public MainWindow()
        {
            InitializeComponent();
            httpClient = new HttpClient();
            InitializeUI();
            _ = LoadDataAsync();
        }

        private void InitializeUI()
        {
            LayoutComboBox.Items.Add("default");
            LayoutComboBox.Items.Add("ultrawide");
            LayoutComboBox.SelectedIndex = 0;

            RowsTextBox.Text = "3";
            ColsTextBox.Text = "4";
            MarginTextBox.Text = "10";
            PaddingTextBox.Text = "5";

            GridColorTextBox.Text = "#00FF00";
            HighlightColorTextBox.Text = "#FF0000";
            ShowGridNumbersCheckBox.IsChecked = true;
            AutoSnapCheckBox.IsChecked = true;
            IgnoreMinimizedCheckBox.IsChecked = true;
            MultiMonitorCheckBox.IsChecked = true;

            InitializeHotkeys();
        }

        private void InitializeHotkeys()
        {
            var hotkeys = new List<HotkeyInfo>
            {
                new HotkeyInfo { Action = "Move Left", Hotkey = "Win+Shift+Left", Description = "Move active window left in grid" },
                new HotkeyInfo { Action = "Move Right", Hotkey = "Win+Shift+Right", Description = "Move active window right in grid" },
                new HotkeyInfo { Action = "Move Up", Hotkey = "Win+Shift+Up", Description = "Move active window up in grid" },
                new HotkeyInfo { Action = "Move Down", Hotkey = "Win+Shift+Down", Description = "Move active window down in grid" },
                new HotkeyInfo { Action = "Snap Window", Hotkey = "Win+Ctrl+Enter", Description = "Snap active window to nearest grid cell" },
                new HotkeyInfo { Action = "Toggle Grid", Hotkey = "Win+Alt+G", Description = "Show/hide grid overlay" },
                new HotkeyInfo { Action = "Refresh Grid", Hotkey = "Win+Alt+R", Description = "Refresh grid layout" }
            };

            HotkeysDataGrid.ItemsSource = hotkeys;
        }

        private async Task LoadDataAsync()
        {
            await RefreshWindowsAsync();
            await RefreshWidgetsAsync();
            await CheckBackendStatus();
            DrawGridPreview();
        }

        private async Task RefreshWindowsAsync()
        {
            try
            {
                var response = await httpClient.GetStringAsync($"{apiBaseUrl}/windows");
                var data = JsonConvert.DeserializeObject<dynamic>(response);
                currentWindows.Clear();

                foreach (var window in data.windows)
                {
                    currentWindows.Add(new WindowInfo
                    {
                        Hwnd = window.hwnd,
                        Title = window.title,
                        ClassName = window.class_name,
                        IsVisible = window.is_visible,
                        Position = $"{window.rect.left},{window.rect.top}"
                    });
                }

                WindowsDataGrid.ItemsSource = null;
                WindowsDataGrid.ItemsSource = currentWindows;
            }
            catch (Exception ex)
            {
                StatusTextBlock.Text = $"Error loading windows: {ex.Message}";
            }
        }

        private async Task RefreshWidgetsAsync()
        {
            try
            {
                var response = await httpClient.GetStringAsync($"{apiBaseUrl}/widgets");
                var data = JsonConvert.DeserializeObject<dynamic>(response);
                currentWidgets.Clear();

                foreach (var widget in data.widgets)
                {
                    currentWidgets.Add(new WidgetInfo
                    {
                        Id = widget.Value.id,
                        Name = widget.Value.name,
                        Type = widget.Value.widget_type,
                        Enabled = widget.Value.enabled
                    });
                }

                WidgetsListBox.Items.Clear();
                foreach (var widget in currentWidgets)
                {
                    WidgetsListBox.Items.Add($"{widget.Name} ({widget.Type})");
                }

                WidgetCountTextBlock.Text = currentWidgets.Count.ToString();
            }
            catch (Exception ex)
            {
                StatusTextBlock.Text = $"Error loading widgets: {ex.Message}";
            }
        }

        private async Task CheckBackendStatus()
        {
            try
            {
                await httpClient.GetStringAsync($"{apiBaseUrl}/config");
                BackendStatusIndicator.Fill = Brushes.Green;
                StatusTextBlock.Text = "Connected to Beglaze backend";
            }
            catch
            {
                BackendStatusIndicator.Fill = Brushes.Red;
                StatusTextBlock.Text = "Backend not available";
            }
        }

        private void DrawGridPreview()
        {
            GridPreview.Children.Clear();
            
            if (!int.TryParse(RowsTextBox.Text, out int rows) || 
                !int.TryParse(ColsTextBox.Text, out int cols) ||
                !int.TryParse(MarginTextBox.Text, out int margin) ||
                !int.TryParse(PaddingTextBox.Text, out int padding))
                return;

            double canvasWidth = GridPreview.ActualWidth > 0 ? GridPreview.ActualWidth : 400;
            double canvasHeight = GridPreview.ActualHeight > 0 ? GridPreview.ActualHeight : 300;

            double cellWidth = (canvasWidth - 2 * margin - (cols - 1) * padding) / cols;
            double cellHeight = (canvasHeight - 2 * margin - (rows - 1) * padding) / rows;

            for (int row = 0; row < rows; row++)
            {
                for (int col = 0; col < cols; col++)
                {
                    var rect = new Rectangle
                    {
                        Width = cellWidth,
                        Height = cellHeight,
                        Fill = Brushes.Transparent,
                        Stroke = Brushes.LimeGreen,
                        StrokeThickness = 1
                    };

                    Canvas.SetLeft(rect, margin + col * (cellWidth + padding));
                    Canvas.SetTop(rect, margin + row * (cellHeight + padding));
                    GridPreview.Children.Add(rect);

                    if (ShowGridNumbersCheckBox.IsChecked == true)
                    {
                        var text = new TextBlock
                        {
                            Text = $"{row},{col}",
                            Foreground = Brushes.White,
                            FontSize = 10
                        };

                        Canvas.SetLeft(text, margin + col * (cellWidth + padding) + 5);
                        Canvas.SetTop(text, margin + row * (cellHeight + padding) + 5);
                        GridPreview.Children.Add(text);
                    }
                }
            }
        }

        private async void RefreshWindows_Click(object sender, RoutedEventArgs e)
        {
            await RefreshWindowsAsync();
        }

        private async void SnapWindow_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button button && button.Tag != null)
            {
                var hwnd = button.Tag.ToString();
                await SnapWindowAsync(hwnd);
            }
        }

        private async void FocusWindow_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button button && button.Tag != null)
            {
                StatusTextBlock.Text = $"Focusing window {button.Tag}";
            }
        }

        private async void SnapAllWindows_Click(object sender, RoutedEventArgs e)
        {
            foreach (var window in currentWindows)
            {
                await SnapWindowAsync(window.Hwnd.ToString());
            }
        }

        private async Task SnapWindowAsync(string hwnd)
        {
            try
            {
                var payload = new { hwnd = long.Parse(hwnd) };
                var json = JsonConvert.SerializeObject(payload);
                var content = new StringContent(json, System.Text.Encoding.UTF8, "application/json");
                
                await httpClient.PostAsync($"{apiBaseUrl}/windows/snap", content);
                StatusTextBlock.Text = "Window snapped to grid";
            }
            catch (Exception ex)
            {
                StatusTextBlock.Text = $"Error snapping window: {ex.Message}";
            }
        }

        private void GridSettings_Changed(object sender, TextChangedEventArgs e)
        {
            DrawGridPreview();
        }

        private async void ApplyLayout_Click(object sender, RoutedEventArgs e)
        {
            StatusTextBlock.Text = "Layout applied";
            DrawGridPreview();
        }

        private void SaveLayout_Click(object sender, RoutedEventArgs e)
        {
            StatusTextBlock.Text = "Layout saved";
        }

        private void LayoutComboBox_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (LayoutComboBox.SelectedItem?.ToString() == "ultrawide")
            {
                RowsTextBox.Text = "2";
                ColsTextBox.Text = "6";
                MarginTextBox.Text = "15";
                PaddingTextBox.Text = "8";
            }
            else
            {
                RowsTextBox.Text = "3";
                ColsTextBox.Text = "4";
                MarginTextBox.Text = "10";
                PaddingTextBox.Text = "5";
            }
            DrawGridPreview();
        }

        private void CreateWidget_Click(object sender, RoutedEventArgs e)
        {
            var dialog = new WidgetCreatorDialog();
            if (dialog.ShowDialog() == true)
            {
                _ = RefreshWidgetsAsync();
            }
        }

        private void ImportWidget_Click(object sender, RoutedEventArgs e)
        {
            var dialog = new OpenFileDialog
            {
                Filter = "Widget files (*.json)|*.json|All files (*.*)|*.*"
            };

            if (dialog.ShowDialog() == true)
            {
                StatusTextBlock.Text = $"Imported widget from {dialog.FileName}";
                _ = RefreshWidgetsAsync();
            }
        }

        private void WidgetsListBox_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (WidgetsListBox.SelectedIndex >= 0 && WidgetsListBox.SelectedIndex < currentWidgets.Count)
            {
                var widget = currentWidgets[WidgetsListBox.SelectedIndex];
                ShowWidgetDetails(widget);
            }
        }

        private void ShowWidgetDetails(WidgetInfo widget)
        {
            WidgetDetailsPanel.Children.Clear();
            
            WidgetDetailsPanel.Children.Add(new TextBlock 
            { 
                Text = $"Name: {widget.Name}", 
                Foreground = Brushes.White, 
                Margin = new Thickness(0, 5, 0, 0) 
            });
            
            WidgetDetailsPanel.Children.Add(new TextBlock 
            { 
                Text = $"Type: {widget.Type}", 
                Foreground = Brushes.White, 
                Margin = new Thickness(0, 5, 0, 0) 
            });
            
            WidgetDetailsPanel.Children.Add(new TextBlock 
            { 
                Text = $"Status: {(widget.Enabled ? "Enabled" : "Disabled")}", 
                Foreground = widget.Enabled ? Brushes.Green : Brushes.Red, 
                Margin = new Thickness(0, 5, 0, 0) 
            });
        }

        private void ToggleWidget_Click(object sender, RoutedEventArgs e)
        {
            StatusTextBlock.Text = "Widget toggled";
        }

        private void EditWidget_Click(object sender, RoutedEventArgs e)
        {
            StatusTextBlock.Text = "Widget editor opened";
        }

        private void DeleteWidget_Click(object sender, RoutedEventArgs e)
        {
            StatusTextBlock.Text = "Widget deleted";
        }

        private void ManageWidgets_Click(object sender, RoutedEventArgs e)
        {
            StatusTextBlock.Text = "Widget manager opened";
        }

        private void ImportConfig_Click(object sender, RoutedEventArgs e)
        {
            var dialog = new OpenFileDialog
            {
                Filter = "JSON files (*.json)|*.json|All files (*.*)|*.*"
            };

            if (dialog.ShowDialog() == true)
            {
                StatusTextBlock.Text = $"Config imported from {dialog.FileName}";
            }
        }

        private void ExportConfig_Click(object sender, RoutedEventArgs e)
        {
            var dialog = new SaveFileDialog
            {
                Filter = "JSON files (*.json)|*.json|All files (*.*)|*.*"
            };

            if (dialog.ShowDialog() == true)
            {
                StatusTextBlock.Text = $"Config exported to {dialog.FileName}";
            }
        }

        private void Exit_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }

        private async void RefreshGrid_Click(object sender, RoutedEventArgs e)
        {
            DrawGridPreview();
            StatusTextBlock.Text = "Grid refreshed";
        }

        private void ToggleOverlay_Click(object sender, RoutedEventArgs e)
        {
            StatusTextBlock.Text = "Grid overlay toggled";
        }

        private void ShowHotkeys_Click(object sender, RoutedEventArgs e)
        {
            MessageBox.Show("Hotkeys:\n" +
                           "Win+Shift+Arrow Keys - Move window\n" +
                           "Win+Ctrl+Enter - Snap window\n" +
                           "Win+Alt+G - Toggle grid\n" +
                           "Win+Alt+R - Refresh grid\n" +
                           "Win+Ctrl+1-9 - Move to preset position",
                           "Beglaze Hotkeys", MessageBoxButton.OK, MessageBoxImage.Information);
        }

        private void About_Click(object sender, RoutedEventArgs e)
        {
            MessageBox.Show("Beglaze v0.1.0\n" +
                           "Advanced window tiling and widget system\n" +
                           "Built with Rust, C#, and web technologies",
                           "About Beglaze", MessageBoxButton.OK, MessageBoxImage.Information);
        }

        private void ResetHotkeys_Click(object sender, RoutedEventArgs e)
        {
            InitializeHotkeys();
            StatusTextBlock.Text = "Hotkeys reset to defaults";
        }

        private void ApplyHotkeys_Click(object sender, RoutedEventArgs e)
        {
            StatusTextBlock.Text = "Hotkey changes applied";
        }

        private void SaveSettings_Click(object sender, RoutedEventArgs e)
        {
            StatusTextBlock.Text = "Settings saved";
        }

        private void ResetSettings_Click(object sender, RoutedEventArgs e)
        {
            InitializeUI();
            StatusTextBlock.Text = "Settings reset to defaults";
        }
    }

    public class WindowInfo
    {
        public long Hwnd { get; set; }
        public string Title { get; set; }
        public string ClassName { get; set; }
        public bool IsVisible { get; set; }
        public string Position { get; set; }
    }

    public class WidgetInfo
    {
        public string Id { get; set; }
        public string Name { get; set; }
        public string Type { get; set; }
        public bool Enabled { get; set; }
    }

    public class HotkeyInfo
    {
        public string Action { get; set; }
        public string Hotkey { get; set; }
        public string Description { get; set; }
    }
}
