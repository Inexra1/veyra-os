#ifndef VEYRA_APP_CATALOG_H
#define VEYRA_APP_CATALOG_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct VeyraAppCatalog VeyraAppCatalog;

VeyraAppCatalog *veyra_app_catalog_new(void);
void veyra_app_catalog_free(VeyraAppCatalog *catalog);
void veyra_app_catalog_refresh(VeyraAppCatalog *catalog);
size_t veyra_app_catalog_count(const VeyraAppCatalog *catalog);
const char *veyra_app_catalog_id_at(const VeyraAppCatalog *catalog, size_t index);
const char *veyra_app_catalog_name_at(const VeyraAppCatalog *catalog, size_t index);
const char *veyra_app_catalog_executable_at(const VeyraAppCatalog *catalog, size_t index);
int veyra_app_catalog_launch(const VeyraAppCatalog *catalog, const char *desktop_id);

#ifdef __cplusplus
}
#endif

#endif
