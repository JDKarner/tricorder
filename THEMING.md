# Tricorder Theming Guide

This guide explains how to customize the appearance of Tricorder using the theme configuration system.

## Quick Start

1. Copy the default `config.toml` to your preferred location:
   - Same directory as the tricorder binary: `./config.toml`
   - Alternative name in same directory: `./tricorder.toml`
   - User config directory: `~/.config/tricorder/config.toml`

2. Edit the file to customize colors, fonts, and spacing

3. Restart Tricorder to see your changes

## Configuration File Structure

The configuration file uses TOML format and is divided into four main sections:

### [theme] - Color Scheme

Controls all colors in the application. Colors must be in hexadecimal format.

```toml
[theme]
primary_color = "#4A90E2"          # Main accent color
background_color = "#1E1E1E"       # Application background
panel_color = "#2D2D2D"            # Panel/group backgrounds
text_color = "#E0E0E0"             # Primary text
heading_color = "#FFFFFF"          # Headings and titles
success_color = "#4CAF50"          # Success indicators
warning_color = "#FFC107"          # Warning indicators
error_color = "#F44336"            # Error indicators
info_color = "#2196F3"             # Information indicators
button_color = "#3A7BC8"           # Button backgrounds
button_hover_color = "#5AA3E8"     # Button hover state
border_color = "#404040"           # Borders and separators
selection_color = "#4A90E2"        # Selection highlights
```

### [font_sizes] - Typography

Controls text sizes throughout the application. Values are in pixels.

```toml
[font_sizes]
heading = 24.0                     # Main title (🖖 Tricorder)
subheading = 18.0                  # Section titles (CPU, Memory, etc.)
body = 14.0                        # Normal text
small = 12.0                       # Small/secondary text
monospace = 13.0                   # JSON view and code
```

### [spacing] - Layout

Controls spacing and padding. Values are in pixels.

```toml
[spacing]
section_spacing = 10.0             # Space between major sections
item_spacing = 5.0                 # Space between items in a section
group_padding = 8.0                # Padding inside panels
button_padding = 6.0               # Padding inside buttons
```

### [window] - Window Dimensions

Controls the initial window size and constraints.

```toml
[window]
default_width = 1200.0             # Initial window width
default_height = 800.0             # Initial window height
min_width = 800.0                  # Minimum allowed width
min_height = 600.0                 # Minimum allowed height
```

## Color Format

Colors can be specified in two formats:

- **RGB**: `#RRGGBB` (e.g., `#FF5733`)
- **RGBA**: `#RRGGBBAA` (e.g., `#FF5733CC` where CC is alpha/transparency)

Each component is a hexadecimal value from 00 to FF.

### Color Picker Resources

- [HTML Color Picker](https://htmlcolorcodes.com/)
- [Coolors](https://coolors.co/) - Generate color palettes
- [Adobe Color](https://color.adobe.com/) - Create color schemes

## Example Themes

### Default Dark Theme (Current)

The default theme features a dark background with blue accents:

```toml
[theme]
primary_color = "#4A90E2"
background_color = "#1E1E1E"
panel_color = "#2D2D2D"
text_color = "#E0E0E0"
heading_color = "#FFFFFF"
```

### Light Theme

For a bright, clean appearance:

```toml
[theme]
primary_color = "#0066CC"
background_color = "#FFFFFF"
panel_color = "#F5F5F5"
text_color = "#333333"
heading_color = "#000000"
button_color = "#0066CC"
button_hover_color = "#0088FF"
border_color = "#CCCCCC"
selection_color = "#0066CC"
```

### High Contrast Theme

For maximum visibility and accessibility:

```toml
[theme]
primary_color = "#00FFFF"
background_color = "#000000"
panel_color = "#1A1A1A"
text_color = "#FFFFFF"
heading_color = "#FFFF00"
success_color = "#00FF00"
warning_color = "#FFAA00"
error_color = "#FF0000"
button_color = "#0088FF"
button_hover_color = "#00DDFF"
border_color = "#888888"
selection_color = "#00FFFF"

[font_sizes]
heading = 28.0
subheading = 20.0
body = 16.0
small = 14.0
monospace = 15.0
```

### Solarized Dark

Popular theme with muted colors:

```toml
[theme]
primary_color = "#268BD2"
background_color = "#002B36"
panel_color = "#073642"
text_color = "#839496"
heading_color = "#93A1A1"
success_color = "#859900"
warning_color = "#B58900"
error_color = "#DC322F"
info_color = "#268BD2"
button_color = "#268BD2"
button_hover_color = "#2AA198"
border_color = "#586E75"
selection_color = "#268BD2"
```

### Nord Theme

Cool, arctic-inspired colors:

```toml
[theme]
primary_color = "#88C0D0"
background_color = "#2E3440"
panel_color = "#3B4252"
text_color = "#ECEFF4"
heading_color = "#E5E9F0"
success_color = "#A3BE8C"
warning_color = "#EBCB8B"
error_color = "#BF616A"
info_color = "#88C0D0"
button_color = "#5E81AC"
button_hover_color = "#81A1C1"
border_color = "#4C566A"
selection_color = "#88C0D0"
```

### Dracula Theme

Popular purple-tinted dark theme:

```toml
[theme]
primary_color = "#BD93F9"
background_color = "#282A36"
panel_color = "#44475A"
text_color = "#F8F8F2"
heading_color = "#F8F8F2"
success_color = "#50FA7B"
warning_color = "#FFB86C"
error_color = "#FF5555"
info_color = "#8BE9FD"
button_color = "#BD93F9"
button_hover_color = "#FF79C6"
border_color = "#6272A4"
selection_color = "#BD93F9"
```

## Accessibility Considerations

When creating custom themes, consider:

1. **Contrast Ratio**: Ensure text has sufficient contrast against backgrounds
   - Minimum 4.5:1 for normal text
   - Minimum 3:1 for large text (18pt+)

2. **Font Sizes**: Consider increasing sizes for better readability
   - Recommended minimum body size: 14px
   - Larger sizes (16-18px) improve accessibility

3. **Color Blindness**: Avoid relying solely on color to convey information
   - Test your theme with colorblindness simulators
   - Use sufficient brightness differences

4. **Status Colors**: Make success/warning/error states distinguishable

## Troubleshooting

### Theme Not Loading

1. Check file location - must be in one of the supported paths
2. Verify TOML syntax - use an online TOML validator
3. Check for typos in color hex codes
4. Ensure all quotes are straight quotes (not smart quotes)

### Colors Not Appearing Correctly

1. Verify hex format: must start with `#`
2. Use 6 digits for RGB or 8 for RGBA
3. Check that values are valid hex (0-9, A-F)

### Application Looks Strange

1. Try resetting to default by removing/renaming config file
2. Check that spacing values are reasonable (1.0-50.0)
3. Verify font sizes are readable (10.0-40.0)
4. Ensure window dimensions are positive values

## Tips for Creating Themes

1. **Start with a base**: Copy an example theme and modify gradually
2. **Test as you go**: Small changes are easier to debug
3. **Keep backups**: Save working configurations before major changes
4. **Use color theory**: Tools like Coolors can help create harmonious palettes
5. **Consider context**: Dark themes are easier on eyes in low light
6. **Be consistent**: Use your primary color throughout for cohesion

## Advanced Customization

### Per-Monitor DPI Scaling

Font sizes are in pixels, but the application respects system DPI settings. If text appears too small/large:

1. Adjust system DPI settings first
2. Then fine-tune font sizes in the config

### Transparency

Use RGBA colors (8 digits) to add transparency:
- `#FF000080` = 50% transparent red
- `#0000FFCC` = 80% transparent blue

Note: Full transparency (`#RRGGBB00`) may cause rendering issues.

## Sharing Your Theme

Created a great theme? Share it with the community:

1. Save your `config.toml` with a descriptive name
2. Add a comment at the top describing the theme
3. Share on the project's discussion board or issues

## Default Configuration Reference

The complete default configuration with all options:

```toml
[theme]
primary_color = "#4A90E2"
background_color = "#1E1E1E"
panel_color = "#2D2D2D"
text_color = "#E0E0E0"
heading_color = "#FFFFFF"
success_color = "#4CAF50"
warning_color = "#FFC107"
error_color = "#F44336"
info_color = "#2196F3"
button_color = "#3A7BC8"
button_hover_color = "#5AA3E8"
border_color = "#404040"
selection_color = "#4A90E2"

[font_sizes]
heading = 24.0
subheading = 18.0
body = 14.0
small = 12.0
monospace = 13.0

[spacing]
section_spacing = 10.0
item_spacing = 5.0
group_padding = 8.0
button_padding = 6.0

[window]
default_width = 1200.0
default_height = 800.0
min_width = 800.0
min_height = 600.0
```

## Support

If you encounter issues with theming:

1. Check this documentation
2. Validate your TOML syntax
3. Try the default theme first
4. Report bugs with your config file attached