#include "../c/app_catalog.h"

#include <glib.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int has_application(const VeyraAppCatalog *catalog, const char *desktop_id) {
    for (size_t index = 0; index < veyra_app_catalog_count(catalog); index++) {
        const char *id = veyra_app_catalog_id_at(catalog, index);
        const char *name = veyra_app_catalog_name_at(catalog, index);
        const char *executable = veyra_app_catalog_executable_at(catalog, index);
        if (id != NULL && strcmp(id, desktop_id) == 0) {
            if (name == NULL || name[0] == '\0' || executable == NULL || executable[0] == '\0') {
                fprintf(stderr, "desktop entry %s has incomplete launch metadata\n", desktop_id);
                return 0;
            }
            return 1;
        }
    }
    return 0;
}

int main(int argc, char **argv) {
    if (argc < 3 || (strcmp(argv[1], "--check") != 0 && strcmp(argv[1], "--launch") != 0)) {
        fprintf(stderr,
                "Usage: %s --check DESKTOP-ID... | --launch DESKTOP-ID [HOLD-SECONDS]\n",
                argv[0]);
        return 2;
    }

    VeyraAppCatalog *catalog = veyra_app_catalog_new();
    if (catalog == NULL) {
        fprintf(stderr, "Veyra GIO application catalog could not be created\n");
        return 3;
    }

    int result = 0;
    if (strcmp(argv[1], "--check") == 0) {
        for (int index = 2; index < argc; index++) {
            if (!has_application(catalog, argv[index])) {
                fprintf(stderr, "installed desktop application is missing from GIO catalog: %s\n",
                        argv[index]);
                result = 4;
                break;
            }
            printf("GIO_DISCOVERED=%s\n", argv[index]);
        }
    } else if (argc > 4) {
        fprintf(stderr, "--launch accepts a desktop ID and optional hold seconds\n");
        result = 2;
    } else {
        long hold_seconds = 0;
        if (argc == 4) {
            char *end = NULL;
            hold_seconds = strtol(argv[3], &end, 10);
            if (end == argv[3] || *end != '\0' || hold_seconds < 0 || hold_seconds > 30) {
                fprintf(stderr, "invalid hold seconds: %s\n", argv[3]);
                result = 2;
            }
        }

        if (result == 0 && !has_application(catalog, argv[2])) {
            fprintf(stderr, "desktop application is missing from GIO catalog: %s\n", argv[2]);
            result = 4;
        } else if (result == 0 && !veyra_app_catalog_launch(catalog, argv[2])) {
            fprintf(stderr, "GIO could not launch desktop application: %s\n", argv[2]);
            result = 5;
        } else if (result == 0) {
            printf("GIO_LAUNCH_REQUEST_ACCEPTED=%s\n", argv[2]);
            if (hold_seconds > 0) {
                g_usleep((gulong)hold_seconds * G_USEC_PER_SEC);
            }
        }
    }

    veyra_app_catalog_free(catalog);
    return result;
}
