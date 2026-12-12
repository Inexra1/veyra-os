#include <gtk/gtk.h>
#include <gtk4-layer-shell.h>

/*
 * Keep the Wayland layer-shell calls in a tiny C boundary. GTK widgets and
 * application policy remain in Rust; C is used only for the native ABI.
 */
void veyra_layer_shell_configure_panel(GtkWindow *window) {
    gtk_layer_init_for_window(window);
    gtk_layer_set_namespace(window, "veyra-panel");
    gtk_layer_set_layer(window, GTK_LAYER_SHELL_LAYER_TOP);
    gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_TOP, TRUE);
    gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_LEFT, TRUE);
    gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_RIGHT, TRUE);
    gtk_layer_set_exclusive_zone(window, 38);
    gtk_layer_set_keyboard_mode(window, GTK_LAYER_SHELL_KEYBOARD_MODE_NONE);
}

void veyra_layer_shell_configure_dock(GtkWindow *window) {
    gtk_layer_init_for_window(window);
    gtk_layer_set_namespace(window, "veyra-dock");
    gtk_layer_set_layer(window, GTK_LAYER_SHELL_LAYER_TOP);
    gtk_layer_set_anchor(window, GTK_LAYER_SHELL_EDGE_BOTTOM, TRUE);
    gtk_layer_set_margin(window, GTK_LAYER_SHELL_EDGE_BOTTOM, 14);
    gtk_layer_set_exclusive_zone(window, 0);
    gtk_layer_set_keyboard_mode(window, GTK_LAYER_SHELL_KEYBOARD_MODE_NONE);
}
