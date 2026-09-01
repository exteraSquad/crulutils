# SPDX-License-Identifier: Apache-2.0

import ctypes
import os

_libName = "libcrulutils.so"
_libPath = os.path.join(os.path.dirname(os.path.abspath(__file__)), _libName)

CRUL_OK = 0
CRUL_ERR_NULL_ARG = -1
CRUL_ERR_INVALID_UTF8 = -2
CRUL_ERR_IO = -3
CRUL_ERR_BAD_FORMAT = -4
CRUL_ERR_NOT_FOUND = -5
CRUL_ERR_OUT_OF_RANGE = -6
CRUL_ERR_DECOMPRESS = -7

_errorMessages = {
    CRUL_ERR_NULL_ARG: "null argument",
    CRUL_ERR_INVALID_UTF8: "invalid utf-8",
    CRUL_ERR_IO: "io error",
    CRUL_ERR_BAD_FORMAT: "bad format",
    CRUL_ERR_NOT_FOUND: "not found",
    CRUL_ERR_OUT_OF_RANGE: "out of range",
    CRUL_ERR_DECOMPRESS: "decompress error",
}


class CrulError(Exception):
    def __init__(self, code, context=""):
        self.code = code
        message = _errorMessages.get(code, "unknown error %d" % code)
        if context: message = "%s: %s" % (context, message)
        super().__init__(message)


class CrulNotFoundError(CrulError): pass


class CrulOutOfRangeError(CrulError): pass


def _raiseFor(code, context=""):
    if code == CRUL_OK: return
    if code == CRUL_ERR_NOT_FOUND: raise CrulNotFoundError(code, context)
    if code == CRUL_ERR_OUT_OF_RANGE: raise CrulOutOfRangeError(code, context)
    raise CrulError(code, context)


class _CrulPluginHandle(ctypes.Structure): pass

_PluginPtr = ctypes.POINTER(_CrulPluginHandle)


def _loadLibrary(path):
    lib = ctypes.CDLL(path)

    lib.crul_api_version.argtypes = []
    lib.crul_api_version.restype = ctypes.c_uint32

    lib.crul_open.argtypes = [ctypes.c_char_p, ctypes.POINTER(_PluginPtr)]
    lib.crul_open.restype = ctypes.c_int

    lib.crul_open_bytes.argtypes = [ctypes.c_char_p, ctypes.c_size_t, ctypes.POINTER(_PluginPtr)]
    lib.crul_open_bytes.restype = ctypes.c_int

    lib.crul_close.argtypes = [_PluginPtr]
    lib.crul_close.restype = None

    lib.crul_free_string.argtypes = [ctypes.c_char_p]
    lib.crul_free_string.restype = None

    lib.crul_free_buffer.argtypes = [ctypes.POINTER(ctypes.c_uint8), ctypes.c_size_t]
    lib.crul_free_buffer.restype = None

    # pluginmeta: string getters
    for name in ("crul_meta_title", "crul_meta_id", "crul_meta_version", "crul_meta_author",
                 "crul_meta_app_version", "crul_meta_sdk_version", "crul_meta_build_hash"):
        fn = getattr(lib, name)
        fn.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_char_p)]
        fn.restype = ctypes.c_int

    lib.crul_meta_version_num.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_uint32)]
    lib.crul_meta_version_num.restype = ctypes.c_int

    lib.crul_meta_is_release.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_int)]
    lib.crul_meta_is_release.restype = ctypes.c_int

    lib.crul_meta_extra_count.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_meta_extra_count.restype = ctypes.c_int

    lib.crul_meta_extra_key.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
    lib.crul_meta_extra_key.restype = ctypes.c_int

    lib.crul_meta_extra_value.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
    lib.crul_meta_extra_value.restype = ctypes.c_int

    lib.crul_meta_extra_get.argtypes = [_PluginPtr, ctypes.c_char_p, ctypes.POINTER(ctypes.c_char_p)]
    lib.crul_meta_extra_get.restype = ctypes.c_int

    lib.crul_meta_desc_offset.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_uint64)]
    lib.crul_meta_desc_offset.restype = ctypes.c_int

    lib.crul_meta_icon_offset.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_uint64)]
    lib.crul_meta_icon_offset.restype = ctypes.c_int

    # description
    lib.crul_description_count.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_description_count.restype = ctypes.c_int

    lib.crul_description_locale_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
    lib.crul_description_locale_at.restype = ctypes.c_int

    lib.crul_description_text_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
    lib.crul_description_text_at.restype = ctypes.c_int

    lib.crul_description_get.argtypes = [_PluginPtr, ctypes.c_char_p, ctypes.POINTER(ctypes.c_char_p)]
    lib.crul_description_get.restype = ctypes.c_int

    # fs
    lib.crul_fs_count.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_fs_count.restype = ctypes.c_int

    lib.crul_fs_path_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
    lib.crul_fs_path_at.restype = ctypes.c_int

    lib.crul_fs_is_dir_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_int)]
    lib.crul_fs_is_dir_at.restype = ctypes.c_int

    lib.crul_fs_size_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_uint64)]
    lib.crul_fs_size_at.restype = ctypes.c_int

    lib.crul_fs_hash_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_uint64)]
    lib.crul_fs_hash_at.restype = ctypes.c_int

    lib.crul_fs_data_at.argtypes = [_PluginPtr, ctypes.c_size_t,
                                     ctypes.POINTER(ctypes.POINTER(ctypes.c_uint8)), ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_fs_data_at.restype = ctypes.c_int

    lib.crul_fs_data_get.argtypes = [_PluginPtr, ctypes.c_char_p,
                                      ctypes.POINTER(ctypes.POINTER(ctypes.c_uint8)), ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_fs_data_get.restype = ctypes.c_int

    lib.crul_fs_verify_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_int)]
    lib.crul_fs_verify_at.restype = ctypes.c_int

    # zstdfs
    lib.crul_zstdfs_level.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_uint8)]
    lib.crul_zstdfs_level.restype = ctypes.c_int

    lib.crul_zstdfs_count.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_zstdfs_count.restype = ctypes.c_int

    lib.crul_zstdfs_path_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
    lib.crul_zstdfs_path_at.restype = ctypes.c_int

    lib.crul_zstdfs_size_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_uint64)]
    lib.crul_zstdfs_size_at.restype = ctypes.c_int

    lib.crul_zstdfs_hash_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_uint64)]
    lib.crul_zstdfs_hash_at.restype = ctypes.c_int

    lib.crul_zstdfs_data_at.argtypes = [_PluginPtr, ctypes.c_size_t,
                                         ctypes.POINTER(ctypes.POINTER(ctypes.c_uint8)), ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_zstdfs_data_at.restype = ctypes.c_int

    lib.crul_zstdfs_data_get.argtypes = [_PluginPtr, ctypes.c_char_p,
                                          ctypes.POINTER(ctypes.POINTER(ctypes.c_uint8)), ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_zstdfs_data_get.restype = ctypes.c_int

    lib.crul_zstdfs_unpack_at.argtypes = [_PluginPtr, ctypes.c_size_t,
                                           ctypes.POINTER(ctypes.POINTER(ctypes.c_uint8)), ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_zstdfs_unpack_at.restype = ctypes.c_int

    lib.crul_zstdfs_unpack_get.argtypes = [_PluginPtr, ctypes.c_char_p,
                                            ctypes.POINTER(ctypes.POINTER(ctypes.c_uint8)), ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_zstdfs_unpack_get.restype = ctypes.c_int

    lib.crul_zstdfs_verify_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_int)]
    lib.crul_zstdfs_verify_at.restype = ctypes.c_int

    # refmap
    lib.crul_refmap_count.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_refmap_count.restype = ctypes.c_int

    lib.crul_refmap_key_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
    lib.crul_refmap_key_at.restype = ctypes.c_int

    lib.crul_refmap_path_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
    lib.crul_refmap_path_at.restype = ctypes.c_int

    lib.crul_refmap_get.argtypes = [_PluginPtr, ctypes.c_char_p, ctypes.POINTER(ctypes.c_char_p)]
    lib.crul_refmap_get.restype = ctypes.c_int

    # icon
    lib.crul_has_icon.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_int)]
    lib.crul_has_icon.restype = ctypes.c_int

    lib.crul_icon_file_name.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_char_p)]
    lib.crul_icon_file_name.restype = ctypes.c_int

    lib.crul_icon_data.argtypes = [_PluginPtr,
                                    ctypes.POINTER(ctypes.POINTER(ctypes.c_uint8)), ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_icon_data.restype = ctypes.c_int

    # pypi
    lib.crul_has_pypi.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_int)]
    lib.crul_has_pypi.restype = ctypes.c_int

    lib.crul_pypi_count.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_pypi_count.restype = ctypes.c_int

    for name in ("crul_pypi_name_at", "crul_pypi_version_at", "crul_pypi_metadata_at"):
        fn = getattr(lib, name)
        fn.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
        fn.restype = ctypes.c_int

    lib.crul_pypi_plugins_count.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_pypi_plugins_count.restype = ctypes.c_int

    for name in ("crul_pypi_plugins_name_at", "crul_pypi_plugins_url_at", "crul_pypi_plugins_version_at"):
        fn = getattr(lib, name)
        fn.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
        fn.restype = ctypes.c_int

    lib.crul_pypi_wheels_count.argtypes = [_PluginPtr, ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_pypi_wheels_count.restype = ctypes.c_int

    for name in ("crul_pypi_wheels_name_at", "crul_pypi_wheels_file_name_at", "crul_pypi_wheels_dist_name_at", "crul_pypi_wheels_dist_version_at"):
        fn = getattr(lib, name)
        fn.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
        fn.restype = ctypes.c_int

    lib.crul_pypi_wheels_size_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_uint64)]
    lib.crul_pypi_wheels_size_at.restype = ctypes.c_int

    lib.crul_pypi_wheels_hash_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_uint64)]
    lib.crul_pypi_wheels_hash_at.restype = ctypes.c_int

    lib.crul_pypi_wheels_data_at.argtypes = [_PluginPtr, ctypes.c_size_t,
                                              ctypes.POINTER(ctypes.POINTER(ctypes.c_uint8)), ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_pypi_wheels_data_at.restype = ctypes.c_int

    lib.crul_pypi_wheels_data_get.argtypes = [_PluginPtr, ctypes.c_char_p,
                                               ctypes.POINTER(ctypes.POINTER(ctypes.c_uint8)), ctypes.POINTER(ctypes.c_size_t)]
    lib.crul_pypi_wheels_data_get.restype = ctypes.c_int

    lib.crul_pypi_wheels_verify_at.argtypes = [_PluginPtr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_int)]
    lib.crul_pypi_wheels_verify_at.restype = ctypes.c_int

    return lib


_lib = _loadLibrary(_libPath)


def apiVersion(): return _lib.crul_api_version()


def _takeString(lib, code, ptr, context=""):
    _raiseFor(code, context)
    value = ptr.value
    text = value.decode("utf-8") if value is not None else ""
    lib.crul_free_string(ptr)
    return text


def _takeBuffer(lib, code, ptrPtr, lenVal, context=""):
    _raiseFor(code, context)
    size = lenVal.value
    if size == 0: return b""
    data = ctypes.string_at(ptrPtr, size)
    lib.crul_free_buffer(ptrPtr, size)
    return data


class DescriptionEntry:
    def __init__(self, locale, text):
        self.locale = locale
        self.text = text

    def __repr__(self): return "DescriptionEntry(locale=%r, text=%r)" % (self.locale, self.text)


class FsEntry:
    def __init__(self, path, isDir, size, hash_):
        self.path = path
        self.isDir = isDir
        self.size = size
        self.hash = hash_

    def __repr__(self): return "FsEntry(path=%r, isDir=%r, size=%r, hash=%r)" % (self.path, self.isDir, self.size, self.hash)


class ZstdFsEntry:
    def __init__(self, path, size, hash_):
        self.path = path
        self.size = size
        self.hash = hash_

    def __repr__(self): return "ZstdFsEntry(path=%r, size=%r, hash=%r)" % (self.path, self.size, self.hash)


class RefMapEntry:
    def __init__(self, key, path):
        self.key = key
        self.path = path

    def __repr__(self): return "RefMapEntry(key=%r, path=%r)" % (self.key, self.path)


class Icon:
    def __init__(self, fileName, data):
        self.fileName = fileName
        self.data = data

    def __repr__(self): return "Icon(fileName=%r, size=%r)" % (self.fileName, len(self.data))


class PypiEntry:
    def __init__(self, name, version, metadata):
        self.name = name
        self.version = version
        self.metadata = metadata

    def __repr__(self): return "PypiEntry(name=%r, version=%r)" % (self.name, self.version)


class PluginRefEntry:
    def __init__(self, name, url, version):
        self.name = name
        self.url = url
        self.version = version

    def __repr__(self): return "PluginRefEntry(name=%r, url=%r, version=%r)" % (self.name, self.url, self.version)


class WheelEntry:
    def __init__(self, name, fileName, distName, distVersion, size, hash_):
        self.name = name
        self.fileName = fileName
        self.distName = distName
        self.distVersion = distVersion
        self.size = size
        self.hash = hash_

    def __repr__(self): return "WheelEntry(name=%r, fileName=%r, size=%r)" % (self.name, self.fileName, self.size)


class PluginMeta:
    def __init__(self, title, id_, version, versionNum, author, appVersion,
                 sdkVersion, buildHash, isRelease, extra):
        self.title = title
        self.id = id_
        self.version = version
        self.versionNum = versionNum
        self.author = author
        self.appVersion = appVersion
        self.sdkVersion = sdkVersion
        self.buildHash = buildHash
        self.isRelease = isRelease
        self.extra = extra

    def __repr__(self): return "PluginMeta(id=%r, title=%r, version=%r)" % (self.id, self.title, self.version)


class CrulPlugin:
    def __init__(self, handle):
        self._handle = handle
        self._lib = _lib

    @classmethod
    def open(cls, path):
        handle = _PluginPtr()
        code = _lib.crul_open(path.encode("utf-8"), ctypes.byref(handle))
        _raiseFor(code, "open(%r)" % path)
        return cls(handle)

    @classmethod
    def openBytes(cls, data):
        handle = _PluginPtr()
        buf = ctypes.create_string_buffer(data, len(data))
        code = _lib.crul_open_bytes(buf, len(data), ctypes.byref(handle))
        _raiseFor(code, "open_bytes")
        return cls(handle)

    def close(self):
        if self._handle:
            self._lib.crul_close(self._handle)
            self._handle = None

    def __enter__(self): return self

    def __exit__(self, excType, excValue, traceback): self.close()

    def __del__(self): self.close()

    def _checkOpen(self):
        if not self._handle:
            raise CrulError(CRUL_ERR_NULL_ARG, "plugin is closed")
            
    def _metaString(self, fn, context):
        self._checkOpen()
        out = ctypes.c_char_p()
        code = fn(self._handle, ctypes.byref(out))
        return _takeString(self._lib, code, out, context)

    @property
    def title(self): return self._metaString(self._lib.crul_meta_title, "meta_title")

    @property
    def id(self): return self._metaString(self._lib.crul_meta_id, "meta_id")

    @property
    def version(self): return self._metaString(self._lib.crul_meta_version, "meta_version")

    @property
    def author(self): return self._metaString(self._lib.crul_meta_author, "meta_author")

    @property
    def appVersion(self): return self._metaString(self._lib.crul_meta_app_version, "meta_app_version")

    @property
    def sdkVersion(self): return self._metaString(self._lib.crul_meta_sdk_version, "meta_sdk_version")

    @property
    def buildHash(self): return self._metaString(self._lib.crul_meta_build_hash, "meta_build_hash")

    @property
    def versionNum(self):
        self._checkOpen()
        out = ctypes.c_uint32()
        code = self._lib.crul_meta_version_num(self._handle, ctypes.byref(out))
        _raiseFor(code, "meta_version_num")
        return out.value

    @property
    def isRelease(self):
        self._checkOpen()
        out = ctypes.c_int()
        code = self._lib.crul_meta_is_release(self._handle, ctypes.byref(out))
        _raiseFor(code, "meta_is_release")
        return bool(out.value)

    @property
    def descOffset(self):
        self._checkOpen()
        out = ctypes.c_uint64()
        code = self._lib.crul_meta_desc_offset(self._handle, ctypes.byref(out))
        _raiseFor(code, "meta_desc_offset")
        return out.value

    @property
    def iconOffset(self):
        self._checkOpen()
        out = ctypes.c_uint64()
        code = self._lib.crul_meta_icon_offset(self._handle, ctypes.byref(out))
        if code == CRUL_ERR_NOT_FOUND: return None
        _raiseFor(code, "meta_icon_offset")
        return out.value

    @property
    def extraCount(self):
        self._checkOpen()
        out = ctypes.c_size_t()
        code = self._lib.crul_meta_extra_count(self._handle, ctypes.byref(out))
        _raiseFor(code, "meta_extra_count")
        return out.value

    def extraKeyAt(self, index):
        self._checkOpen()
        out = ctypes.c_char_p()
        code = self._lib.crul_meta_extra_key(self._handle, index, ctypes.byref(out))
        return _takeString(self._lib, code, out, "meta_extra_key[%d]" % index)

    def extraValueAt(self, index):
        self._checkOpen()
        out = ctypes.c_char_p()
        code = self._lib.crul_meta_extra_value(self._handle, index, ctypes.byref(out))
        return _takeString(self._lib, code, out, "meta_extra_value[%d]" % index)

    def extraGet(self, key, default=None):
        self._checkOpen()
        out = ctypes.c_char_p()
        code = self._lib.crul_meta_extra_get(self._handle, key.encode("utf-8"), ctypes.byref(out))
        if code == CRUL_ERR_NOT_FOUND: return default
        return _takeString(self._lib, code, out, "meta_extra_get(%r)" % key)

    @property
    def extra(self): return {self.extraKeyAt(i): self.extraValueAt(i) for i in range(self.extraCount)}

    @property
    def meta(self):
        return PluginMeta(
            title=self.title,
            id_=self.id,
            version=self.version,
            versionNum=self.versionNum,
            author=self.author,
            appVersion=self.appVersion,
            sdkVersion=self.sdkVersion,
            buildHash=self.buildHash,
            isRelease=self.isRelease,
            extra=self.extra,
        )

    @property
    def descriptionCount(self):
        self._checkOpen()
        out = ctypes.c_size_t()
        code = self._lib.crul_description_count(self._handle, ctypes.byref(out))
        _raiseFor(code, "description_count")
        return out.value

    def descriptionAt(self, index):
        self._checkOpen()
        localeOut = ctypes.c_char_p()
        code = self._lib.crul_description_locale_at(self._handle, index, ctypes.byref(localeOut))
        locale = _takeString(self._lib, code, localeOut, "description_locale_at[%d]" % index)
        textOut = ctypes.c_char_p()
        code = self._lib.crul_description_text_at(self._handle, index, ctypes.byref(textOut))
        text = _takeString(self._lib, code, textOut, "description_text_at[%d]" % index)
        return DescriptionEntry(locale, text)

    @property
    def descriptions(self):
        return [self.descriptionAt(i) for i in range(self.descriptionCount)]

    def description(self, locale, default=None):
        # returns default if the locale is missing, instead of raising
        self._checkOpen()
        out = ctypes.c_char_p()
        code = self._lib.crul_description_get(self._handle, locale.encode("utf-8"), ctypes.byref(out))
        if code == CRUL_ERR_NOT_FOUND:
            return default
        return _takeString(self._lib, code, out, "description_get(%r)" % locale)

    @property
    def fsCount(self):
        self._checkOpen()
        out = ctypes.c_size_t()
        code = self._lib.crul_fs_count(self._handle, ctypes.byref(out))
        _raiseFor(code, "fs_count")
        return out.value

    def fsEntryAt(self, index):
        self._checkOpen()
        pathOut = ctypes.c_char_p()
        code = self._lib.crul_fs_path_at(self._handle, index, ctypes.byref(pathOut))
        path = _takeString(self._lib, code, pathOut, "fs_path_at[%d]" % index)

        dirOut = ctypes.c_int()
        code = self._lib.crul_fs_is_dir_at(self._handle, index, ctypes.byref(dirOut))
        _raiseFor(code, "fs_is_dir_at[%d]" % index)

        sizeOut = ctypes.c_uint64()
        code = self._lib.crul_fs_size_at(self._handle, index, ctypes.byref(sizeOut))
        _raiseFor(code, "fs_size_at[%d]" % index)

        hashOut = ctypes.c_uint64()
        code = self._lib.crul_fs_hash_at(self._handle, index, ctypes.byref(hashOut))
        _raiseFor(code, "fs_hash_at[%d]" % index)

        return FsEntry(path, bool(dirOut.value), sizeOut.value, hashOut.value)

    @property
    def fsEntries(self): return [self.fsEntryAt(i) for i in range(self.fsCount)]

    def fsDataAt(self, index):
        self._checkOpen()
        ptrOut = ctypes.POINTER(ctypes.c_uint8)()
        lenOut = ctypes.c_size_t()
        code = self._lib.crul_fs_data_at(self._handle, index, ctypes.byref(ptrOut), ctypes.byref(lenOut))
        return _takeBuffer(self._lib, code, ptrOut, lenOut, "fs_data_at[%d]" % index)

    def fsData(self, relativePath):
        self._checkOpen()
        ptrOut = ctypes.POINTER(ctypes.c_uint8)()
        lenOut = ctypes.c_size_t()
        code = self._lib.crul_fs_data_get(self._handle, relativePath.encode("utf-8"),
                                           ctypes.byref(ptrOut), ctypes.byref(lenOut))
        return _takeBuffer(self._lib, code, ptrOut, lenOut, "fs_data_get(%r)" % relativePath)

    def fsVerifyAt(self, index):
        self._checkOpen()
        out = ctypes.c_int()
        code = self._lib.crul_fs_verify_at(self._handle, index, ctypes.byref(out))
        _raiseFor(code, "fs_verify_at[%d]" % index)
        return bool(out.value)

    @property
    def zstdLevel(self):
        self._checkOpen()
        out = ctypes.c_uint8()
        code = self._lib.crul_zstdfs_level(self._handle, ctypes.byref(out))
        _raiseFor(code, "zstdfs_level")
        return out.value

    @property
    def zstdCount(self):
        self._checkOpen()
        out = ctypes.c_size_t()
        code = self._lib.crul_zstdfs_count(self._handle, ctypes.byref(out))
        _raiseFor(code, "zstdfs_count")
        return out.value

    def zstdEntryAt(self, index):
        self._checkOpen()
        pathOut = ctypes.c_char_p()
        code = self._lib.crul_zstdfs_path_at(self._handle, index, ctypes.byref(pathOut))
        path = _takeString(self._lib, code, pathOut, "zstdfs_path_at[%d]" % index)

        sizeOut = ctypes.c_uint64()
        code = self._lib.crul_zstdfs_size_at(self._handle, index, ctypes.byref(sizeOut))
        _raiseFor(code, "zstdfs_size_at[%d]" % index)

        hashOut = ctypes.c_uint64()
        code = self._lib.crul_zstdfs_hash_at(self._handle, index, ctypes.byref(hashOut))
        _raiseFor(code, "zstdfs_hash_at[%d]" % index)

        return ZstdFsEntry(path, sizeOut.value, hashOut.value)

    @property
    def zstdEntries(self):
        return [self.zstdEntryAt(i) for i in range(self.zstdCount)]

    def zstdDataAt(self, index):
        self._checkOpen()
        ptrOut = ctypes.POINTER(ctypes.c_uint8)()
        lenOut = ctypes.c_size_t()
        code = self._lib.crul_zstdfs_data_at(self._handle, index, ctypes.byref(ptrOut), ctypes.byref(lenOut))
        return _takeBuffer(self._lib, code, ptrOut, lenOut, "zstdfs_data_at[%d]" % index)

    def zstdData(self, relativePath):
        self._checkOpen()
        ptrOut = ctypes.POINTER(ctypes.c_uint8)()
        lenOut = ctypes.c_size_t()
        code = self._lib.crul_zstdfs_data_get(self._handle, relativePath.encode("utf-8"),
                                               ctypes.byref(ptrOut), ctypes.byref(lenOut))
        return _takeBuffer(self._lib, code, ptrOut, lenOut, "zstdfs_data_get(%r)" % relativePath)

    def zstdUnpackAt(self, index):
        self._checkOpen()
        ptrOut = ctypes.POINTER(ctypes.c_uint8)()
        lenOut = ctypes.c_size_t()
        code = self._lib.crul_zstdfs_unpack_at(self._handle, index, ctypes.byref(ptrOut), ctypes.byref(lenOut))
        return _takeBuffer(self._lib, code, ptrOut, lenOut, "zstdfs_unpack_at[%d]" % index)

    def zstdUnpack(self, relativePath):
        self._checkOpen()
        ptrOut = ctypes.POINTER(ctypes.c_uint8)()
        lenOut = ctypes.c_size_t()
        code = self._lib.crul_zstdfs_unpack_get(self._handle, relativePath.encode("utf-8"),
                                                 ctypes.byref(ptrOut), ctypes.byref(lenOut))
        return _takeBuffer(self._lib, code, ptrOut, lenOut, "zstdfs_unpack_get(%r)" % relativePath)

    def zstdVerifyAt(self, index):
        self._checkOpen()
        out = ctypes.c_int()
        code = self._lib.crul_zstdfs_verify_at(self._handle, index, ctypes.byref(out))
        _raiseFor(code, "zstdfs_verify_at[%d]" % index)
        return bool(out.value)

    @property
    def refmapCount(self):
        self._checkOpen()
        out = ctypes.c_size_t()
        code = self._lib.crul_refmap_count(self._handle, ctypes.byref(out))
        _raiseFor(code, "refmap_count")
        return out.value

    def refmapAt(self, index):
        self._checkOpen()
        keyOut = ctypes.c_char_p()
        code = self._lib.crul_refmap_key_at(self._handle, index, ctypes.byref(keyOut))
        key = _takeString(self._lib, code, keyOut, "refmap_key_at[%d]" % index)

        pathOut = ctypes.c_char_p()
        code = self._lib.crul_refmap_path_at(self._handle, index, ctypes.byref(pathOut))
        path = _takeString(self._lib, code, pathOut, "refmap_path_at[%d]" % index)

        return RefMapEntry(key, path)

    @property
    def refmapEntries(self): return [self.refmapAt(i) for i in range(self.refmapCount)]

    @property
    def refmap(self): return {entry.key: entry.path for entry in self.refmapEntries}

    def refmapGet(self, key, default=None):
        self._checkOpen()
        out = ctypes.c_char_p()
        code = self._lib.crul_refmap_get(self._handle, key.encode("utf-8"), ctypes.byref(out))
        if code == CRUL_ERR_NOT_FOUND: return default
        return _takeString(self._lib, code, out, "refmap_get(%r)" % key)

    @property
    def hasIcon(self):
        self._checkOpen()
        out = ctypes.c_int()
        code = self._lib.crul_has_icon(self._handle, ctypes.byref(out))
        _raiseFor(code, "has_icon")
        return bool(out.value)

    @property
    def icon(self):
        self._checkOpen()
        if not self.hasIcon: return None

        nameOut = ctypes.c_char_p()
        code = self._lib.crul_icon_file_name(self._handle, ctypes.byref(nameOut))
        fileName = _takeString(self._lib, code, nameOut, "icon_file_name")

        ptrOut = ctypes.POINTER(ctypes.c_uint8)()
        lenOut = ctypes.c_size_t()
        code = self._lib.crul_icon_data(self._handle, ctypes.byref(ptrOut), ctypes.byref(lenOut))
        data = _takeBuffer(self._lib, code, ptrOut, lenOut, "icon_data")

        return Icon(fileName, data)

    @property
    def hasPypi(self):
        self._checkOpen()
        out = ctypes.c_int()
        code = self._lib.crul_has_pypi(self._handle, ctypes.byref(out))
        _raiseFor(code, "has_pypi")
        return bool(out.value)

    @property
    def pypiCount(self):
        self._checkOpen()
        out = ctypes.c_size_t()
        code = self._lib.crul_pypi_count(self._handle, ctypes.byref(out))
        if code == CRUL_ERR_NOT_FOUND: return 0
        _raiseFor(code, "pypi_count")
        return out.value

    def pypiEntryAt(self, index):
        self._checkOpen()
        nameOut = ctypes.c_char_p()
        code = self._lib.crul_pypi_name_at(self._handle, index, ctypes.byref(nameOut))
        name = _takeString(self._lib, code, nameOut, "pypi_name_at[%d]" % index)

        versionOut = ctypes.c_char_p()
        code = self._lib.crul_pypi_version_at(self._handle, index, ctypes.byref(versionOut))
        version = _takeString(self._lib, code, versionOut, "pypi_version_at[%d]" % index)

        metadataOut = ctypes.c_char_p()
        code = self._lib.crul_pypi_metadata_at(self._handle, index, ctypes.byref(metadataOut))
        metadata = _takeString(self._lib, code, metadataOut, "pypi_metadata_at[%d]" % index)

        return PypiEntry(name, version, metadata)

    @property
    def pypiEntries(self): return [self.pypiEntryAt(i) for i in range(self.pypiCount)]

    @property
    def pypiPluginsCount(self):
        self._checkOpen()
        out = ctypes.c_size_t()
        code = self._lib.crul_pypi_plugins_count(self._handle, ctypes.byref(out))
        if code == CRUL_ERR_NOT_FOUND: return 0
        _raiseFor(code, "pypi_plugins_count")
        return out.value

    def pypiPluginAt(self, index):
        self._checkOpen()
        nameOut = ctypes.c_char_p()
        code = self._lib.crul_pypi_plugins_name_at(self._handle, index, ctypes.byref(nameOut))
        name = _takeString(self._lib, code, nameOut, "pypi_plugins_name_at[%d]" % index)

        urlOut = ctypes.c_char_p()
        code = self._lib.crul_pypi_plugins_url_at(self._handle, index, ctypes.byref(urlOut))
        url = _takeString(self._lib, code, urlOut, "pypi_plugins_url_at[%d]" % index)

        versionOut = ctypes.c_char_p()
        code = self._lib.crul_pypi_plugins_version_at(self._handle, index, ctypes.byref(versionOut))
        version = _takeString(self._lib, code, versionOut, "pypi_plugins_version_at[%d]" % index)

        return PluginRefEntry(name, url, version)

    @property
    def pypiPlugins(self): return [self.pypiPluginAt(i) for i in range(self.pypiPluginsCount)]

    @property
    def wheelCount(self):
        self._checkOpen()
        out = ctypes.c_size_t()
        code = self._lib.crul_pypi_wheels_count(self._handle, ctypes.byref(out))
        if code == CRUL_ERR_NOT_FOUND: return 0
        _raiseFor(code, "pypi_wheels_count")
        return out.value

    def wheelEntryAt(self, index):
        self._checkOpen()
        nameOut = ctypes.c_char_p()
        code = self._lib.crul_pypi_wheels_name_at(self._handle, index, ctypes.byref(nameOut))
        name = _takeString(self._lib, code, nameOut, "pypi_wheels_name_at[%d]" % index)

        fileNameOut = ctypes.c_char_p()
        code = self._lib.crul_pypi_wheels_file_name_at(self._handle, index, ctypes.byref(fileNameOut))
        fileName = _takeString(self._lib, code, fileNameOut, "pypi_wheels_file_name_at[%d]" % index)

        distNameOut = ctypes.c_char_p()
        code = self._lib.crul_pypi_wheels_dist_name_at(self._handle, index, ctypes.byref(distNameOut))
        distName = _takeString(self._lib, code, distNameOut, "pypi_wheels_dist_name_at[%d]" % index)

        distVersionOut = ctypes.c_char_p()
        code = self._lib.crul_pypi_wheels_dist_version_at(self._handle, index, ctypes.byref(distVersionOut))
        distVersion = _takeString(self._lib, code, distVersionOut, "pypi_wheels_dist_version_at[%d]" % index)

        sizeOut = ctypes.c_uint64()
        code = self._lib.crul_pypi_wheels_size_at(self._handle, index, ctypes.byref(sizeOut))
        _raiseFor(code, "pypi_wheels_size_at[%d]" % index)

        hashOut = ctypes.c_uint64()
        code = self._lib.crul_pypi_wheels_hash_at(self._handle, index, ctypes.byref(hashOut))
        _raiseFor(code, "pypi_wheels_hash_at[%d]" % index)

        return WheelEntry(name, fileName, distName, distVersion, sizeOut.value, hashOut.value)

    @property
    def wheelEntries(self): return [self.wheelEntryAt(i) for i in range(self.wheelCount)]

    def wheelDataAt(self, index):
        self._checkOpen()
        ptrOut = ctypes.POINTER(ctypes.c_uint8)()
        lenOut = ctypes.c_size_t()
        code = self._lib.crul_pypi_wheels_data_at(self._handle, index, ctypes.byref(ptrOut), ctypes.byref(lenOut))
        return _takeBuffer(self._lib, code, ptrOut, lenOut, "pypi_wheels_data_at[%d]" % index)

    def wheelData(self, name):
        self._checkOpen()
        ptrOut = ctypes.POINTER(ctypes.c_uint8)()
        lenOut = ctypes.c_size_t()
        code = self._lib.crul_pypi_wheels_data_get(self._handle, name.encode("utf-8"),
                                                     ctypes.byref(ptrOut), ctypes.byref(lenOut))
        return _takeBuffer(self._lib, code, ptrOut, lenOut, "pypi_wheels_data_get(%r)" % name)

    def wheelVerifyAt(self, index):
        self._checkOpen()
        out = ctypes.c_int()
        code = self._lib.crul_pypi_wheels_verify_at(self._handle, index, ctypes.byref(out))
        _raiseFor(code, "pypi_wheels_verify_at[%d]" % index)
        return bool(out.value)

    def __repr__(self):
        state = "closed" if not self._handle else "open"
        return "CrulPlugin(%s)" % state
