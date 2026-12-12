#include "../c/app_catalog.h"

int main(void) {
    if (veyra_app_catalog_count(NULL) != 0U) {
        return 1;
    }
    if (veyra_app_catalog_id_at(NULL, 0U) != NULL) {
        return 2;
    }
    if (veyra_app_catalog_name_at(NULL, 0U) != NULL) {
        return 3;
    }
    if (veyra_app_catalog_executable_at(NULL, 0U) != NULL) {
        return 4;
    }
    if (veyra_app_catalog_launch(NULL, "example.desktop") != 0) {
        return 5;
    }
    return 0;
}
