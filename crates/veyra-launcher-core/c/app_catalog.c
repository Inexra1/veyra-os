#include "app_catalog.h"

#include <gio/gio.h>

struct VeyraAppCatalog {
    GPtrArray *applications;
};

static void populate_catalog(VeyraAppCatalog *catalog) {
    GList *all_applications = g_app_info_get_all();
    g_ptr_array_set_size(catalog->applications, 0);

    for (GList *item = all_applications; item != NULL; item = item->next) {
        GAppInfo *application = G_APP_INFO(item->data);
        if (g_app_info_should_show(application)) {
            g_ptr_array_add(catalog->applications, g_object_ref(application));
        }
    }

    g_list_free_full(all_applications, g_object_unref);
}

VeyraAppCatalog *veyra_app_catalog_new(void) {
    VeyraAppCatalog *catalog = g_new0(VeyraAppCatalog, 1);
    catalog->applications = g_ptr_array_new_with_free_func(g_object_unref);
    populate_catalog(catalog);
    return catalog;
}

void veyra_app_catalog_refresh(VeyraAppCatalog *catalog) {
    if (catalog != NULL) {
        populate_catalog(catalog);
    }
}

void veyra_app_catalog_free(VeyraAppCatalog *catalog) {
    if (catalog == NULL) {
        return;
    }

    g_ptr_array_unref(catalog->applications);
    g_free(catalog);
}

size_t veyra_app_catalog_count(const VeyraAppCatalog *catalog) {
    return catalog == NULL ? 0U : (size_t)catalog->applications->len;
}

static GAppInfo *application_at(const VeyraAppCatalog *catalog, size_t index) {
    if (catalog == NULL || index >= (size_t)catalog->applications->len) {
        return NULL;
    }

    return G_APP_INFO(g_ptr_array_index(catalog->applications, (guint)index));
}

const char *veyra_app_catalog_id_at(const VeyraAppCatalog *catalog, size_t index) {
    GAppInfo *application = application_at(catalog, index);
    return application == NULL ? NULL : g_app_info_get_id(application);
}

const char *veyra_app_catalog_name_at(const VeyraAppCatalog *catalog, size_t index) {
    GAppInfo *application = application_at(catalog, index);
    return application == NULL ? NULL : g_app_info_get_name(application);
}

const char *veyra_app_catalog_executable_at(const VeyraAppCatalog *catalog, size_t index) {
    GAppInfo *application = application_at(catalog, index);
    return application == NULL ? NULL : g_app_info_get_executable(application);
}

int veyra_app_catalog_launch(const VeyraAppCatalog *catalog, const char *desktop_id) {
    if (catalog == NULL || desktop_id == NULL) {
        return 0;
    }

    for (guint index = 0; index < catalog->applications->len; index++) {
        GAppInfo *application = G_APP_INFO(g_ptr_array_index(catalog->applications, index));
        const char *id = g_app_info_get_id(application);

        if (id != NULL && g_strcmp0(id, desktop_id) == 0) {
            GError *error = NULL;
            gboolean launched = g_app_info_launch(application, NULL, NULL, &error);
            if (error != NULL) {
                g_error_free(error);
            }
            return launched ? 1 : 0;
        }
    }

    return 0;
}
