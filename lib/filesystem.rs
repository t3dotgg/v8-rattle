// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__filesystem/copy_options.h, third_party/libc++/src/include/__filesystem/directory_entry.h, third_party/libc++/src/include/__filesystem/directory_iterator.h, third_party/libc++/src/include/__filesystem/directory_options.h, third_party/libc++/src/include/__filesystem/file_status.h, third_party/libc++/src/include/__filesystem/file_type.h, third_party/libc++/src/include/__filesystem/operations.h, third_party/libc++/src/include/__filesystem/path.h, third_party/libc++/src/include/__filesystem/perms.h, third_party/libc++/src/include/__filesystem/recursive_directory_iterator.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::{
    __compare, __dereference, __extension, __filename, __increment, __libcpp_verbose_abort, __root_directory, __status,
    construct_with_path,
};
use crate::lib::chrono::{DurationI128, FilesystemClock, time_point};
use crate::lib::iomanip::print_i8_quoted_output_proxy;
use crate::lib::memory::{allocator, eq_shared_ptr, shared_ptr};
use crate::lib::ostream::basic_ostream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::system_error::{errc_, error_code, make_error_code};
use crate::lib::utility::__libcpp_unreachable;
use crate::opaque::{__dir_stream, __shared_imp};
use crate::src::base::strong_alias::PrintGcEpoch;
use crate::test_::common::copies::lib::iomanip::quoted;
#[cfg(feature = "unittests")]
use crate::imports::{
    __copy, __create_directories, __dereference_2, __increment_2, __parent_path, __remove, __remove_all, __rename,
    __stem, __temp_directory_path, construct_with_p,
};

pub type copy_options = u16;
pub mod copy_options_ {
    pub const NONE: u16 = 0;
    pub const SKIP_EXISTING: u16 = 1;
    pub const OVERWRITE_EXISTING: u16 = 2;
    pub const UPDATE_EXISTING: u16 = 4;
    pub const RECURSIVE: u16 = 8;
    pub const COPY_SYMLINKS: u16 = 16;
    pub const SKIP_SYMLINKS: u16 = 32;
    pub const DIRECTORIES_ONLY: u16 = 64;
    pub const CREATE_SYMLINKS: u16 = 128;
    pub const CREATE_HARD_LINKS: u16 = 256;
    pub const IN_RECURSIVE_COPY: u16 = 512;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct directory_entry {
    pub __p: path,
    pub __data: __cached_data,
}

pub type CacheType = u8;
impl directory_entry {
    pub const EMPTY: CacheType = 0;
    pub const ITER_SYMLINK: CacheType = 1;
    pub const ITER_NON_SYMLINK: CacheType = 2;
    pub const REFRESH_SYMLINK: CacheType = 3;
    pub const REFRESH_SYMLINK_UNRESOLVED: CacheType = 4;
    pub const REFRESH_NON_SYMLINK: CacheType = 5;
    pub const ITER_CACHED_SYMLINK: CacheType = 6;
    pub const ITER_CACHED_NON_SYMLINK: CacheType = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cached_data {
    pub __size: usize,
    pub __nlink: usize,
    pub __write_time: time_point<FilesystemClock, DurationI128>,
    pub __sym_perms: perms,
    pub __non_sym_perms: perms,
    pub __type: file_type,
    pub __cache_type: CacheType,
}

impl directory_entry {
    #[inline]
    pub unsafe fn path(this: *const Self) -> *const path { &raw const (*this).__p }

    #[inline]
    pub unsafe fn to_path(this: *const Self) -> *const path { &raw const (*this).__p }

    #[inline]
    pub unsafe fn is_directory(this: *const Self) -> bool {
        Self::__get_ft(this, std::ptr::null_mut::<error_code>()) == file_type_::DIRECTORY
    }

    #[inline]
    pub unsafe fn is_regular_file(this: *const Self) -> bool {
        Self::__get_ft(this, std::ptr::null_mut::<error_code>()) == file_type_::REGULAR
    }

    #[inline]
    pub unsafe fn __get_ft(this: *const Self, __ec: *mut error_code) -> file_type {
        match (*this).__data.__cache_type {
            Self::EMPTY | Self::ITER_SYMLINK | Self::ITER_CACHED_SYMLINK | Self::REFRESH_SYMLINK_UNRESOLVED => {
                return {
                    rt::local!(file_status, t = __status(&raw const (*this).__p, __ec));
                    file_status::type_(t)
                };
            }
            Self::ITER_CACHED_NON_SYMLINK
            | Self::ITER_NON_SYMLINK
            | Self::REFRESH_NON_SYMLINK
            | Self::REFRESH_SYMLINK => {
                let st = file_status::new((*this).__data.__type, perms_::UNKNOWN);
                if !__ec.is_null() && !exists(&mut { st }) {
                    *__ec = make_error_code(errc_::NO_SUCH_FILE_OR_DIRECTORY);
                } else if !__ec.is_null() {
                    error_code::clear(__ec);
                }
                return (*this).__data.__type;
            }
            _ => {}
        }
        __libcpp_unreachable()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct directory_iterator {
    pub __imp: shared_ptr<__dir_stream>,
}

impl directory_iterator {
    /// ctor & dtor
    #[inline]
    pub unsafe fn new() -> Self { Self { __imp: <shared_ptr<__dir_stream>>::new() } }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __p: *const path) {
        construct_with_path(this, __p, std::ptr::null_mut::<error_code>(), directory_options_::NONE);
    }

    #[inline]
    pub unsafe fn new_copy(p1: Self) -> Self { Self { __imp: <shared_ptr<__dir_stream>>::new_copy(p1.__imp) } }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { __imp: <shared_ptr<__dir_stream>>::new_move(&raw mut (*p1).__imp) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<__dir_stream>>::destroy(&raw mut (*this).__imp); }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const directory_entry {
        // Note: this check duplicates a check in `__dereference()`.
        rt::check!((*this).__imp.to_bool(), __libcpp_verbose_abort(c"%s".as_ptr(), c"directory_iterator.h:77: libc++ Hardening assertion __imp_ failed: The end iterator cannot be dereferenced\n".as_ptr()));
        __dereference(this)
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self { __increment(this, std::ptr::null_mut::<error_code>()) }
}

impl rt::Destroy for directory_iterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut directory_iterator) { directory_iterator::destroy(this) }
}

#[inline]
pub unsafe fn eq(__lhs: directory_iterator, __rhs: directory_iterator) -> bool {
    eq_shared_ptr::<__dir_stream>(__lhs.__imp, __rhs.__imp)
}

#[inline]
pub unsafe fn ne(__lhs: directory_iterator, __rhs: directory_iterator) -> bool { !eq(__lhs, __rhs) }

#[inline]
pub unsafe fn begin(mut __iter: directory_iterator) -> directory_iterator {
    let _iter = rt::guard(&raw mut __iter);
    directory_iterator::new_move(&raw mut __iter)
}

#[inline]
pub unsafe fn end(mut p1: directory_iterator) -> directory_iterator {
    let _unnamed = rt::guard(&raw mut p1);
    directory_iterator::new()
}

pub type directory_options = u8;
pub mod directory_options_ {
    pub const NONE: u8 = 0;
    pub const FOLLOW_DIRECTORY_SYMLINK: u8 = 1;
    pub const SKIP_PERMISSION_DENIED: u8 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct file_status {
    pub __ft: file_type,
    pub __prms: perms,
}

impl file_status {
    #[inline]
    pub unsafe fn new(__ft: file_type, __prms: perms) -> Self { Self { __ft, __prms } }

    /// observers
    #[inline]
    pub unsafe fn type_(this: *const Self) -> file_type { (*this).__ft }
}

/// On Windows, the library never identifies files as block, character, fifo
/// or socket.
pub type file_type = i8;
pub mod file_type_ {
    pub const NONE: i8 = 0;
    pub const NOT_FOUND: i8 = -1;
    pub const REGULAR: i8 = 1;
    pub const DIRECTORY: i8 = 2;
    pub const SYMLINK: i8 = 3;
    pub const BLOCK: i8 = 4;
    pub const CHARACTER: i8 = 5;
    pub const FIFO: i8 = 6;
    pub const SOCKET: i8 = 7;
    pub const UNKNOWN: i8 = 8;
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn copy(__from: *const path, __to: *const path, __opt: copy_options, __ec: *mut error_code) {
    __copy(__from, __to, __opt, __ec);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn create_directories(__p: *const path) -> bool {
    __create_directories(__p, std::ptr::null_mut::<error_code>())
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn create_directories_with_ec(__p: *const path, __ec: *mut error_code) -> bool {
    __create_directories(__p, __ec)
}

#[inline]
pub unsafe fn status_known(__s: *mut file_status) -> bool { file_status::type_(__s) != file_type_::NONE }

#[inline]
pub unsafe fn exists(__s: *mut file_status) -> bool {
    status_known(&mut { *__s }) && file_status::type_(__s) != file_type_::NOT_FOUND
}

#[inline]
pub unsafe fn exists_path(__p: *const path) -> bool {
    rt::local!(file_status, t = __status(__p, std::ptr::null_mut::<error_code>()));
    exists(t)
}

#[inline]
pub unsafe fn is_directory(__s: *mut file_status) -> bool { file_status::type_(__s) == file_type_::DIRECTORY }

#[inline]
pub unsafe fn is_directory_path(__p: *const path) -> bool {
    rt::local!(file_status, t = __status(__p, std::ptr::null_mut::<error_code>()));
    is_directory(t)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn remove_all(__p: *const path, __ec: *mut error_code) -> usize { __remove_all(__p, __ec) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn remove(__p: *const path, __ec: *mut error_code) -> bool { __remove(__p, __ec) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn rename(__from: *const path, __to: *const path, __ec: *mut error_code) { __rename(__from, __to, __ec); }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn temp_directory_path(ret: *mut path, __ec: *mut error_code) { __temp_directory_path(ret, __ec); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __is_pathable_char_array<_Source, _DS = _Source> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Source, _DS)>,
}

pub type IsPathableCharArrayI8 = __is_pathable_char_array<[i8; 6], *mut i8>;

pub type IsPathableCharArrayI8_2 = __is_pathable_char_array<[i8; 8], *mut i8>;

impl<_Source: Copy, _DS: Copy> __is_pathable_char_array<_Source, _DS> {
    #[inline]
    pub unsafe fn __range_end(__b: *const i8) -> *const i8 {
        let sentinel: i8 = 0;
        let mut e = __b;
        while *e != sentinel {
            e = e.add(1);
        }
        e
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PathCVT {
    pub _empty: u8,
}

impl PathCVT {
    #[inline]
    pub unsafe fn __append_range(__dest: *mut basic_string<i8>, __b: *const i8, __e: *const i8) {
        <basic_string<i8>>::append_with_last_str(__dest, __b, __e);
    }

    #[inline]
    pub unsafe fn __append_source_i8(__dest: *mut basic_string<i8>, __s: *mut i8) {
        Self::__append_range(__dest, __s, <__is_pathable_char_array<*mut i8>>::__range_end(__s));
    }

    #[inline]
    pub unsafe fn __append_source<const N: usize>(__dest: *mut basic_string<i8>, __s: *const [i8; N]) {
        Self::__append_range(
            __dest,
            __s as *const i8,
            __is_pathable_char_array::<[i8; N], *mut i8>::__range_end(__s as *const i8),
        );
    }

    #[inline]
    pub unsafe fn __append_source_str(__dest: *mut basic_string<i8>, __s: *const i8) {
        Self::__append_range(__dest, __s, <__is_pathable_char_array<*const i8>>::__range_end(__s));
    }
}

pub trait AppendSource<T, _Source>: Sized {
    unsafe fn __append_source(__dest: *mut basic_string<i8>, __s: T);
}

impl AppendSource<*mut i8, *mut i8> for PathCVT {
    #[inline(always)]
    unsafe fn __append_source(__dest: *mut basic_string<i8>, __s: *mut i8) { PathCVT::__append_source_i8(__dest, __s) }
}

impl<const N: usize> AppendSource<*const [i8; N], [i8; N]> for PathCVT {
    #[inline(always)]
    unsafe fn __append_source(__dest: *mut basic_string<i8>, __s: *const [i8; N]) {
        PathCVT::__append_source::<N>(__dest, __s)
    }
}

impl AppendSource<*const i8, *const i8> for PathCVT {
    #[inline(always)]
    unsafe fn __append_source(__dest: *mut basic_string<i8>, __s: *const i8) {
        PathCVT::__append_source_str(__dest, __s)
    }
}

#[cfg(feature = "unittests")]
impl AppendSource<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>> for PathCVT {
    #[inline(always)]
    unsafe fn __append_source(__dest: *mut basic_string<i8>, __s: basic_string_view<i8, CharTraitsI8>) {
        PathCVT::__append_source_string_view(__dest, __s)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct path {
    pub __pn: basic_string<i8>,
}

impl path {
    pub const PREFERRED_SEPARATOR: i8 = b'/' as i8;

    /// constructors and destructor
    #[inline]
    pub unsafe fn construct(this: *mut Self) { <basic_string<i8>>::construct(&raw mut (*this).__pn); }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __p: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).__pn, &raw const (*__p).__pn);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __p: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).__pn, &raw mut (*__p).__pn);
    }

    #[inline]
    pub unsafe fn construct_from_string(this: *mut Self, __s: *mut basic_string<i8>) {
        <basic_string<i8>>::construct_move(&raw mut (*this).__pn, __s);
    }

    #[inline]
    pub unsafe fn construct_from_src<T: Copy, _Source: Copy>(this: *mut Self, __src: T)
    where
        PathCVT: AppendSource<T, _Source>,
    {
        <basic_string<i8>>::construct(&raw mut (*this).__pn);
        <PathCVT as AppendSource<T, _Source>>::__append_source(&raw mut (*this).__pn, __src);
    }

    #[inline]
    pub unsafe fn assign_2<_Source: Copy>(this: *mut Self, __src: *const _Source) -> *mut Self
    where
        PathCVT: AppendSource<_Source, _Source>,
    {
        Self::assign::<_Source>(this, __src)
    }

    #[inline]
    pub unsafe fn assign<_Source: Copy>(this: *mut Self, __src: *const _Source) -> *mut Self
    where
        PathCVT: AppendSource<_Source, _Source>,
    {
        <basic_string<i8>>::clear(&raw mut (*this).__pn);
        <PathCVT as AppendSource<_Source, _Source>>::__append_source(&raw mut (*this).__pn, *__src);
        this
    }

    // #if _LIBCPP_HAS_LOCALIZATION
    // TODO Implement locale conversions.
    // template <class _Source, class = _EnableIfPathable<_Source, void> >
    // path(const _Source& __src, const locale& __loc, format = format::auto_format);
    // template <class _InputIt>
    // path(_InputIt __first, _InputIt _last, const locale& __loc,
    // format = format::auto_format);
    // #endif

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).__pn); }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __p: *mut Self) -> *mut Self {
        <basic_string<i8>>::assign_move(&raw mut (*this).__pn, &raw mut (*__p).__pn);
        this
    }

    #[inline]
    pub unsafe fn div_assign(this: *mut Self, __p: *const Self) -> *mut Self {
        if Self::is_absolute(__p) {
            <basic_string<i8>>::assign_str_str_2(&raw mut (*this).__pn, &raw const (*__p).__pn);
            return this;
        }
        if Self::has_filename(this) {
            <basic_string<i8>>::add_assign_i8(&raw mut (*this).__pn, Self::PREFERRED_SEPARATOR);
        }
        <basic_string<i8>>::add_assign(&raw mut (*this).__pn, Self::native(__p));
        this
    }
}

#[inline]
pub unsafe fn eq_path(__lhs: *const path, __rhs: *const path) -> bool {
    __compare(__lhs, <basic_string<i8>>::to_string_view(&raw const (*__rhs).__pn)) == 0
}

#[inline]
pub unsafe fn div(ret: *mut path, __lhs: *const path, __rhs: *const path) {
    path::construct_copy(ret, __lhs);
    let _result = rt::guard(ret);
    path::div_assign(ret, __rhs);
    core::mem::forget(_result);
}

impl path {
    /// native format observers
    #[inline]
    pub unsafe fn native(this: *const Self) -> *const basic_string<i8> { &raw const (*this).__pn }

    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const i8 { <basic_string<i8>>::c_str(&raw const (*this).__pn) }

    #[inline]
    pub unsafe fn string(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_copy(ret, &raw const (*this).__pn);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parent_path(ret: *mut Self, this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), __parent_path(this), rt::zeroed!(allocator<i8>));
            Self::construct_from_string(ret, t.live());
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn stem(ret: *mut Self, this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), __stem(this), rt::zeroed!(allocator<i8>));
            Self::construct_from_string(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn extension(ret: *mut Self, this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), __extension(this), rt::zeroed!(allocator<i8>));
            Self::construct_from_string(ret, t.live());
        }
    }

    /// query
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { <basic_string<i8>>::empty(&raw const (*this).__pn) }

    #[inline]
    pub unsafe fn has_root_directory(this: *const Self) -> bool { !__root_directory(this).empty() }

    #[inline]
    pub unsafe fn has_filename(this: *const Self) -> bool { !__filename(this).empty() }

    #[inline]
    pub unsafe fn is_absolute(this: *const Self) -> bool { Self::has_root_directory(this) }

    #[inline]
    pub unsafe fn is_relative(this: *const Self) -> bool { !Self::is_absolute(this) }
}

#[inline]
pub unsafe fn print_path(__os: *mut basic_ostream, __p: *const path) -> *mut basic_ostream {
    print_i8_quoted_output_proxy::<CharTraitsI8>(__os, &quoted(path::native(__p), b'"' as i8, 92));
    __os
}

impl rt::Destroy for path {
    #[inline(always)]
    unsafe fn destroy(this: *mut path) { path::destroy(this) }
}

pub trait ConstructCopy<T>: Sized {
    unsafe fn construct_copy(this: *mut path, __p: T);
}

impl ConstructCopy<*const path> for path {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __p: *const Self) { path::construct_copy(this, __p) }
}

impl ConstructCopy<*mut path> for path {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __p: *mut Self) { path::construct_move(this, __p) }
}

impl Destroy<(), (), (), 0, 0, 0> for path {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { path::destroy(this) }
}

impl PrintGcEpoch<path, i8, CharTraitsI8> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_gc_epoch(__os: Self, __p: *const path) -> Self { print_path(__os, __p) }
}

/// On Windows, these permission bits map to one single readonly flag per
/// file, and the executable bit is always returned as set. When setting
/// permissions, as long as the write bit is set for either owner, group or
/// others, the readonly flag is cleared.
pub type perms = u32;
pub mod perms_ {
    pub const NONE: u32 = 0;
    pub const OWNER_READ: u32 = 0o400;
    pub const OWNER_WRITE: u32 = 0o200;
    pub const OWNER_EXEC: u32 = 0o100;
    pub const OWNER_ALL: u32 = 0o700;
    pub const GROUP_READ: u32 = 0o40;
    pub const GROUP_WRITE: u32 = 0o20;
    pub const GROUP_EXEC: u32 = 8;
    pub const GROUP_ALL: u32 = 0o70;
    pub const OTHERS_READ: u32 = 4;
    pub const OTHERS_WRITE: u32 = 2;
    pub const OTHERS_EXEC: u32 = 1;
    pub const OTHERS_ALL: u32 = 7;
    pub const ALL: u32 = 0o777;
    pub const SET_UID: u32 = 0o4000;
    pub const SET_GID: u32 = 0o2000;
    pub const STICKY_BIT: u32 = 0o1000;
    pub const MASK: u32 = 0o7777;
    pub const UNKNOWN: u32 = 0xFFFF;
}

/// class recursive_directory_iterator
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct recursive_directory_iterator {
    pub __imp: shared_ptr<__shared_imp>,
    pub __rec: bool,
}

#[cfg(feature = "unittests")]
impl recursive_directory_iterator {
    /// constructors and destructor
    #[inline]
    pub unsafe fn new() -> Self { Self { __imp: <shared_ptr<__shared_imp>>::new(), __rec: false } }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __p: *const path, __xoptions: directory_options) {
        construct_with_p(this, __p, __xoptions, std::ptr::null_mut::<error_code>());
    }

    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self { __imp: <shared_ptr<__shared_imp>>::new_copy((*p1).__imp), __rec: (*p1).__rec }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { __imp: <shared_ptr<__shared_imp>>::new_move(&raw mut (*p1).__imp), __rec: (*p1).__rec }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<__shared_imp>>::destroy(&raw mut (*this).__imp); }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const directory_entry { __dereference_2(this) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self { __increment_2(this, std::ptr::null_mut::<error_code>()) }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for recursive_directory_iterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut recursive_directory_iterator) { recursive_directory_iterator::destroy(this) }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn eq_recursive_directory_iterator(
    __lhs: *const recursive_directory_iterator,
    __rhs: *const recursive_directory_iterator,
) -> bool {
    eq_shared_ptr::<__shared_imp>((*__lhs).__imp, (*__rhs).__imp)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn ne_recursive_directory_iterator(
    __lhs: *const recursive_directory_iterator,
    __rhs: *const recursive_directory_iterator,
) -> bool {
    !eq_recursive_directory_iterator(__lhs, __rhs)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn begin_recursive_directory_iterator(
    mut __iter: recursive_directory_iterator,
) -> recursive_directory_iterator {
    let _iter = rt::guard(&raw mut __iter);
    recursive_directory_iterator::new_move(&raw mut __iter)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn end_recursive_directory_iterator(mut p1: recursive_directory_iterator) -> recursive_directory_iterator {
    let _unnamed = rt::guard(&raw mut p1);
    recursive_directory_iterator::new()
}
