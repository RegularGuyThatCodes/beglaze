using System;
using System.Windows;
using Microsoft.Win32;

namespace BeglazeUI
{
    public partial class WidgetCreatorDialog : Window
    {
        public WidgetCreatorDialog()
        {
            InitializeComponent();
            InitializeDefaults();
        }

        private void InitializeDefaults()
        {
            WidgetTypeComboBox.SelectedIndex = 0;
            AnchorComboBox.SelectedIndex = 0;
        }

        private void BrowseHtml_Click(object sender, RoutedEventArgs e)
        {
            var dialog = new OpenFileDialog
            {
                Filter = "HTML files (*.html)|*.html|All files (*.*)|*.*"
            };

            if (dialog.ShowDialog() == true)
            {
                HtmlFileTextBox.Text = dialog.FileName;
            }
        }

        private void BrowseCss_Click(object sender, RoutedEventArgs e)
        {
            var dialog = new OpenFileDialog
            {
                Filter = "CSS files (*.css)|*.css|All files (*.*)|*.*"
            };

            if (dialog.ShowDialog() == true)
            {
                CssFileTextBox.Text = dialog.FileName;
            }
        }

        private void BrowseJs_Click(object sender, RoutedEventArgs e)
        {
            var dialog = new OpenFileDialog
            {
                Filter = "JavaScript files (*.js)|*.js|All files (*.*)|*.*"
            };

            if (dialog.ShowDialog() == true)
            {
                JsFileTextBox.Text = dialog.FileName;
            }
        }

        private void CreateWidget_Click(object sender, RoutedEventArgs e)
        {
            if (ValidateInput())
            {
                DialogResult = true;
                Close();
            }
        }

        private void Cancel_Click(object sender, RoutedEventArgs e)
        {
            DialogResult = false;
            Close();
        }

        private bool ValidateInput()
        {
            if (string.IsNullOrWhiteSpace(WidgetNameTextBox.Text))
            {
                MessageBox.Show("Please enter a widget name.", "Validation Error", 
                               MessageBoxButton.OK, MessageBoxImage.Warning);
                return false;
            }

            if (WidgetTypeComboBox.SelectedIndex < 0)
            {
                MessageBox.Show("Please select a widget type.", "Validation Error", 
                               MessageBoxButton.OK, MessageBoxImage.Warning);
                return false;
            }

            if (!int.TryParse(PositionXTextBox.Text, out _) || 
                !int.TryParse(PositionYTextBox.Text, out _))
            {
                MessageBox.Show("Please enter valid position coordinates.", "Validation Error", 
                               MessageBoxButton.OK, MessageBoxImage.Warning);
                return false;
            }

            if (!uint.TryParse(WidthTextBox.Text, out _) || 
                !uint.TryParse(HeightTextBox.Text, out _))
            {
                MessageBox.Show("Please enter valid size dimensions.", "Validation Error", 
                               MessageBoxButton.OK, MessageBoxImage.Warning);
                return false;
            }

            if (!ulong.TryParse(UpdateIntervalTextBox.Text, out _))
            {
                MessageBox.Show("Please enter a valid update interval.", "Validation Error", 
                               MessageBoxButton.OK, MessageBoxImage.Warning);
                return false;
            }

            return true;
        }

        public WidgetCreationData GetWidgetData()
        {
            return new WidgetCreationData
            {
                Name = WidgetNameTextBox.Text,
                Type = ((ComboBoxItem)WidgetTypeComboBox.SelectedItem).Content.ToString(),
                X = int.Parse(PositionXTextBox.Text),
                Y = int.Parse(PositionYTextBox.Text),
                Width = uint.Parse(WidthTextBox.Text),
                Height = uint.Parse(HeightTextBox.Text),
                Anchor = ((ComboBoxItem)AnchorComboBox.SelectedItem).Content.ToString(),
                Transparent = TransparentCheckBox.IsChecked == true,
                AlwaysOnTop = AlwaysOnTopCheckBox.IsChecked == true,
                ClickThrough = ClickThroughCheckBox.IsChecked == true,
                Resizable = ResizableCheckBox.IsChecked == true,
                UpdateInterval = ulong.Parse(UpdateIntervalTextBox.Text),
                HtmlFile = HtmlFileTextBox.Text,
                CssFile = CssFileTextBox.Text,
                JsFile = JsFileTextBox.Text
            };
        }
    }

    public class WidgetCreationData
    {
        public string Name { get; set; }
        public string Type { get; set; }
        public int X { get; set; }
        public int Y { get; set; }
        public uint Width { get; set; }
        public uint Height { get; set; }
        public string Anchor { get; set; }
        public bool Transparent { get; set; }
        public bool AlwaysOnTop { get; set; }
        public bool ClickThrough { get; set; }
        public bool Resizable { get; set; }
        public ulong UpdateInterval { get; set; }
        public string HtmlFile { get; set; }
        public string CssFile { get; set; }
        public string JsFile { get; set; }
    }
}
