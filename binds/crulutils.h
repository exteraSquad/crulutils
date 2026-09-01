// SPDX-License-Identifier: Apache-2.0

#ifndef CRULUTILS_H
#define CRULUTILS_H

#include <stdint.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

#if defined(_WIN32)
#   ifdef CRULUTILS_BUILD
#       define CRUL_API  __declspec(dllexport)
#   else
#       define CRUL_API  __declspec(dllimport)
#   endif
#elif defined(__GNUC__) || defined(__clang__)
#   define CRUL_API  __attribute__((visibility("default")))
#else
#   define CRUL_API
#endif

#define CRUL_OK                 0
#define CRUL_ERR_NULL_ARG       (-1)
#define CRUL_ERR_INVALID_UTF8   (-2)
#define CRUL_ERR_IO             (-3)
#define CRUL_ERR_BAD_FORMAT     (-4)
#define CRUL_ERR_NOT_FOUND      (-5)
#define CRUL_ERR_OUT_OF_RANGE   (-6)
#define CRUL_ERR_DECOMPRESS     (-7)

typedef struct CrulPlugin CrulPlugin;

// core
CRUL_API int crul_open(const char *path, CrulPlugin **out_plugin);
CRUL_API int crul_open_bytes(const uint8_t *data, size_t data_len, CrulPlugin **out_plugin);
CRUL_API void crul_close(CrulPlugin *plugin);

// frees a string returned by any crul_* out param
CRUL_API void crul_free_string(char *s);

// frees a buffer returned by any crul_*_data_* or crul_*_unpack_* function
CRUL_API void crul_free_buffer(uint8_t *ptr, size_t len);

// plugin metadata
CRUL_API int crul_meta_title(const CrulPlugin *plugin, char **out);
CRUL_API int crul_meta_id(const CrulPlugin *plugin, char **out);
CRUL_API int crul_meta_version(const CrulPlugin *plugin, char **out);
CRUL_API int crul_meta_author(const CrulPlugin *plugin, char **out);
CRUL_API int crul_meta_app_version(const CrulPlugin *plugin, char **out);
CRUL_API int crul_meta_sdk_version(const CrulPlugin *plugin, char **out);
CRUL_API int crul_meta_build_hash(const CrulPlugin *plugin, char **out);
CRUL_API int crul_meta_version_num(const CrulPlugin *plugin, uint32_t *out);
CRUL_API int crul_meta_is_release(const CrulPlugin *plugin, int *out);
CRUL_API int crul_meta_extra_count(const CrulPlugin *plugin, size_t *out);
CRUL_API int crul_meta_extra_key(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_meta_extra_value(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_meta_extra_get(const CrulPlugin *plugin, const char *key, char **out);
CRUL_API int crul_meta_desc_offset(const CrulPlugin *plugin, uint64_t *out);

// CRUL_ERR_NOT_FOUND if the plugin has no icon
CRUL_API int crul_meta_icon_offset(const CrulPlugin *plugin, uint64_t *out);

// description

CRUL_API int crul_description_count(const CrulPlugin *plugin, size_t *out);
CRUL_API int crul_description_locale_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_description_text_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_description_get(const CrulPlugin *plugin, const char *locale, char **out);

// icon

CRUL_API int crul_has_icon(const CrulPlugin *plugin, int *out);
CRUL_API int crul_icon_file_name(const CrulPlugin *plugin, char **out);
CRUL_API int crul_icon_data(const CrulPlugin *plugin, uint8_t **out_ptr, size_t *out_len);

// refmap

CRUL_API int crul_refmap_count(const CrulPlugin *plugin, size_t *out);
CRUL_API int crul_refmap_key_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_refmap_path_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_refmap_get(const CrulPlugin *plugin, const char *key, char **out);

// fs, uncompressed entries
CRUL_API int crul_fs_count(const CrulPlugin *plugin, size_t *out);
CRUL_API int crul_fs_path_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_fs_is_dir_at(const CrulPlugin *plugin, size_t index, int *out);
CRUL_API int crul_fs_size_at(const CrulPlugin *plugin, size_t index, uint64_t *out);
CRUL_API int crul_fs_hash_at(const CrulPlugin *plugin, size_t index, uint64_t *out);
CRUL_API int crul_fs_data_at(const CrulPlugin *plugin, size_t index, uint8_t **out_ptr, size_t *out_len);
CRUL_API int crul_fs_data_get(const CrulPlugin *plugin, const char *relative_path, uint8_t **out_ptr, size_t *out_len);
CRUL_API int crul_fs_verify_at(const CrulPlugin *plugin, size_t index, int *out);

// zstdfs, zstd compressed entries
CRUL_API int crul_zstdfs_level(const CrulPlugin *plugin, uint8_t *out);
CRUL_API int crul_zstdfs_count(const CrulPlugin *plugin, size_t *out);
CRUL_API int crul_zstdfs_path_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_zstdfs_size_at(const CrulPlugin *plugin, size_t index, uint64_t *out);
CRUL_API int crul_zstdfs_hash_at(const CrulPlugin *plugin, size_t index, uint64_t *out);

// raw compressed bytes, as stored
CRUL_API int crul_zstdfs_data_at(const CrulPlugin *plugin, size_t index, uint8_t **out_ptr, size_t *out_len);
CRUL_API int crul_zstdfs_data_get(const CrulPlugin *plugin, const char *relative_path, uint8_t **out_ptr, size_t *out_len);

// decompressed bytes
CRUL_API int crul_zstdfs_unpack_at(const CrulPlugin *plugin, size_t index, uint8_t **out_ptr, size_t *out_len);
CRUL_API int crul_zstdfs_unpack_get(const CrulPlugin *plugin, const char *relative_path, uint8_t **out_ptr, size_t *out_len);
CRUL_API int crul_zstdfs_verify_at(const CrulPlugin *plugin, size_t index, int *out);

// pypi, all functions return CRUL_ERR_NOT_FOUND if the plugin has no pypi section

CRUL_API int crul_has_pypi(const CrulPlugin *plugin, int *out);

// [requirements.pypi] entries
CRUL_API int crul_pypi_count(const CrulPlugin *plugin, size_t *out);
CRUL_API int crul_pypi_name_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_pypi_version_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_pypi_metadata_at(const CrulPlugin *plugin, size_t index, char **out);

// [requirements.plugins] entries
CRUL_API int crul_pypi_plugins_count(const CrulPlugin *plugin, size_t *out);
CRUL_API int crul_pypi_plugins_name_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_pypi_plugins_url_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_pypi_plugins_version_at(const CrulPlugin *plugin, size_t index, char **out);

// [requirements.local] wheel entries
CRUL_API int crul_pypi_wheels_count(const CrulPlugin *plugin, size_t *out);
CRUL_API int crul_pypi_wheels_name_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_pypi_wheels_file_name_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_pypi_wheels_dist_name_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_pypi_wheels_dist_version_at(const CrulPlugin *plugin, size_t index, char **out);
CRUL_API int crul_pypi_wheels_size_at(const CrulPlugin *plugin, size_t index, uint64_t *out);
CRUL_API int crul_pypi_wheels_hash_at(const CrulPlugin *plugin, size_t index, uint64_t *out);

// raw wheel bytes, as stored
CRUL_API int crul_pypi_wheels_data_at(const CrulPlugin *plugin, size_t index, uint8_t **out_ptr, size_t *out_len);
CRUL_API int crul_pypi_wheels_data_get(const CrulPlugin *plugin, const char *name, uint8_t **out_ptr, size_t *out_len);
CRUL_API int crul_pypi_wheels_verify_at(const CrulPlugin *plugin, size_t index, int *out);

#ifdef __cplusplus
}
#endif

#endif
