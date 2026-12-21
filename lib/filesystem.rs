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

use std::marker::PhantomData;
use std::ptr;
use crate::imports::{
    __compare, __dereference, __extension, __filename, __increment, __libcpp_verbose_abort, __root_directory, __status,
    construct_with_path,
};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::chrono::{FilesystemClock, duration, time_point};
use crate::lib::iomanip::print_i8_quoted_output_proxy;
use crate::lib::memory::{allocator, eq_value, shared_ptr};
use crate::lib::ostream::ostream;
use crate::lib::ratio::nano;
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::string_view;
use crate::lib::system_error::{errc_, error_code, make_error_code};
use crate::lib::utility::__libcpp_unreachable;
use crate::opaque::{__dir_stream, __shared_imp};
use crate::test_::common::copies::lib::iomanip::quoted;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::OpShl;
#[cfg(feature = "unittests")]
use crate::imports::{
    __copy, __create_directories, __dereference_2, __increment_2, __parent_path, __remove, __remove_all, __rename,
    __stem, __temp_directory_path, construct_with_path_and_opt,
};
use rt::{Place as _, Ptr, Text as _};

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
    pub __write_time: time_point<FilesystemClock, duration<i128, nano>>,
    pub __sym_perms: perms,
    pub __non_sym_perms: perms,
    pub __type: file_type,
    pub __cache_type: CacheType,
}

impl directory_entry {
    #[inline]
    pub unsafe fn path(&self) -> Ptr<path> { self.__p.p() }

    #[inline]
    pub unsafe fn to_path(&self) -> Ptr<path> { self.__p.p() }

    #[inline]
    pub unsafe fn is_directory(&self) -> bool { self.__get_ft(Ptr::null()) == file_type_::DIRECTORY }

    #[inline]
    pub unsafe fn is_regular_file(&self) -> bool { self.__get_ft(Ptr::null()) == file_type_::REGULAR }

    #[inline]
    pub unsafe fn __get_ft(&self, __ec: Ptr<error_code>) -> file_type {
        match self.__data.__cache_type {
            Self::EMPTY | Self::ITER_SYMLINK | Self::ITER_CACHED_SYMLINK | Self::REFRESH_SYMLINK_UNRESOLVED => {
                rt::local!(t, file_status);
                __status(t.raw(), self.__p.p().raw(), __ec.raw());
                return t.type_();
            }
            Self::ITER_CACHED_NON_SYMLINK
            | Self::ITER_NON_SYMLINK
            | Self::REFRESH_NON_SYMLINK
            | Self::REFRESH_SYMLINK => {
                let st = file_status::new(self.__data.__type, perms_::UNKNOWN);
                if !__ec.is_null() && !exists(Ptr::to(&mut { st })) {
                    *__ec.m() = make_error_code(errc_::NO_SUCH_FILE_OR_DIRECTORY);
                } else if !__ec.is_null() {
                    __ec.clear();
                }
                return self.__data.__type;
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
    pub unsafe fn new() -> Self { Self { __imp: shared_ptr::new() } }

    #[inline]
    pub unsafe fn construct(&self, __p: Ptr<path>) {
        construct_with_path(self.p().raw(), __p.raw(), ptr::null_mut(), directory_options_::NONE);
    }

    #[inline]
    pub unsafe fn new_copy(other: Self) -> Self { Self { __imp: shared_ptr::new_copy(other.__imp) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __imp: shared_ptr::new_move(other.__imp.p()) } }

    #[inline]
    pub unsafe fn destroy(&self) { self.__imp.destroy(); }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<directory_entry> {
        // Note: this check duplicates a check in `__dereference()`.
        rt::check!(self.__imp.to_bool(), __libcpp_verbose_abort(c"%s".as_ptr(), c"directory_iterator.h:77: libc++ Hardening assertion __imp_ failed: The end iterator cannot be dereferenced\n".as_ptr() as *mut i8));
        Ptr::new(__dereference(self.p().raw()))
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> { Ptr::new(__increment(self.p().raw(), ptr::null_mut())) }
}

impl rt::Destroy for directory_iterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut directory_iterator) { directory_iterator::destroy(&*this) }
}

#[inline]
pub unsafe fn eq(__lhs: directory_iterator, __rhs: directory_iterator) -> bool { eq_value(__lhs.__imp, __rhs.__imp) }

#[inline]
pub unsafe fn ne(__lhs: directory_iterator, __rhs: directory_iterator) -> bool { !eq(__lhs, __rhs) }

#[inline]
pub unsafe fn begin(mut __iter: directory_iterator) -> directory_iterator {
    let _iter = rt::guard(__iter.p());
    directory_iterator::new_move(__iter.p())
}

#[inline]
pub unsafe fn end(mut p1: directory_iterator) -> directory_iterator {
    let _unnamed = rt::guard(p1.p());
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
    pub unsafe fn type_(&self) -> file_type { self.__ft }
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
pub unsafe fn copy(__from: Ptr<path>, __to: Ptr<path>, __opt: copy_options, __ec: Ptr<error_code>) {
    __copy(__from.raw(), __to.raw(), __opt, __ec.raw());
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn create_directories(__p: Ptr<path>) -> bool { __create_directories(__p.raw(), ptr::null_mut()) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn create_directories_with_ec(__p: Ptr<path>, __ec: Ptr<error_code>) -> bool {
    __create_directories(__p.raw(), __ec.raw())
}

#[inline]
pub unsafe fn status_known(__s: Ptr<file_status>) -> bool { __s.type_() != file_type_::NONE }

#[inline]
pub unsafe fn exists(__s: Ptr<file_status>) -> bool {
    status_known(Ptr::to(&mut { *__s })) && __s.type_() != file_type_::NOT_FOUND
}

#[inline]
pub unsafe fn exists_path(__p: Ptr<path>) -> bool {
    rt::local!(t, file_status);
    __status(t.raw(), __p.raw(), ptr::null_mut());
    exists(t)
}

#[inline]
pub unsafe fn is_directory(__s: Ptr<file_status>) -> bool { __s.type_() == file_type_::DIRECTORY }

#[inline]
pub unsafe fn is_directory_path(__p: Ptr<path>) -> bool {
    rt::local!(t, file_status);
    __status(t.raw(), __p.raw(), ptr::null_mut());
    is_directory(t)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn remove_all(__p: Ptr<path>, __ec: Ptr<error_code>) -> usize { __remove_all(__p.raw(), __ec.raw()) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn remove(__p: Ptr<path>, __ec: Ptr<error_code>) -> bool { __remove(__p.raw(), __ec.raw()) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn rename(__from: Ptr<path>, __to: Ptr<path>, __ec: Ptr<error_code>) {
    __rename(__from.raw(), __to.raw(), __ec.raw());
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn temp_directory_path(ret: Ptr<path>, __ec: Ptr<error_code>) {
    __temp_directory_path(ret.raw(), __ec.raw());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __is_pathable_char_array<_Source> {
    pub _empty: u8,
    pub _of: PhantomData<_Source>,
}

impl<_Source: Copy> __is_pathable_char_array<_Source> {
    #[inline]
    pub unsafe fn __range_end(__b: Ptr<i8>) -> Ptr<i8> {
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
    pub unsafe fn __append_range(__dest: Ptr<string>, __b: Ptr<i8>, __e: Ptr<i8>) {
        __dest.append_with_last_str(__b, __e);
    }

    #[inline]
    pub unsafe fn __append_source(__dest: Ptr<string>, __s: Ptr<i8>) {
        Self::__append_range(__dest, __s, __is_pathable_char_array::<Ptr<i8>>::__range_end(__s));
    }

    #[inline]
    pub unsafe fn __append_source_i8<const N: usize>(__dest: Ptr<string>, __s: Ptr<[i8; N]>) {
        Self::__append_range(__dest, __s.cast(), __is_pathable_char_array::<[i8; N]>::__range_end(__s.cast()));
    }
}

impl AppendSource<Ptr<i8>, Ptr<i8>> for PathCVT {
    #[inline(always)]
    unsafe fn __append_source(__dest: Ptr<string>, __s: Ptr<i8>) { PathCVT::__append_source(__dest, __s) }
}

impl<const N: usize> AppendSource<Ptr<[i8; N]>, [i8; N]> for PathCVT {
    #[inline(always)]
    unsafe fn __append_source(__dest: Ptr<string>, __s: Ptr<[i8; N]>) { PathCVT::__append_source_i8::<N>(__dest, __s) }
}

#[cfg(feature = "unittests")]
rt::forward!(PathCVT as AppendSource<string_view, string_view>: __append_source(__dest: Ptr<string>, __s: string_view) = Self::__append_source_string_view);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct path {
    pub __pn: string,
}

impl path {
    pub const PREFERRED_SEPARATOR: i8 = b'/' as i8;

    /// constructors and destructor
    #[inline]
    pub unsafe fn new() -> Self { Self { __pn: string::new() } }

    #[inline]
    pub unsafe fn new_copy(__p: Ptr<Self>) -> Self { Self { __pn: string::new_copy(__p.__pn.p()) } }

    #[inline]
    pub unsafe fn new_move(__p: Ptr<Self>) -> Self { Self { __pn: string::new_move(__p.__pn.p()) } }

    #[inline]
    pub unsafe fn from_string(__s: Ptr<string>) -> Self { Self { __pn: string::new_move(__s) } }

    #[inline]
    pub unsafe fn construct<_Source: Copy, T: Copy>(&self, __src: T)
    where
        PathCVT: AppendSource<T, _Source>,
    {
        self.m().__pn = string::new();
        <PathCVT as AppendSource<T, _Source>>::__append_source(self.__pn.p(), __src);
    }

    #[inline]
    pub unsafe fn assign_2<_Source: Copy>(&self, __src: Ptr<_Source>) -> Ptr<Self>
    where
        PathCVT: AppendSource<_Source, _Source>,
    {
        self.assign(__src)
    }

    #[inline]
    pub unsafe fn assign<_Source: Copy>(&self, __src: Ptr<_Source>) -> Ptr<Self>
    where
        PathCVT: AppendSource<_Source, _Source>,
    {
        self.__pn.clear();
        <PathCVT as AppendSource<_Source, _Source>>::__append_source(self.__pn.p(), *__src);
        self.p()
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
    pub unsafe fn destroy(&self) { self.__pn.destroy(); }

    #[inline]
    pub unsafe fn assign_move(&self, __p: Ptr<Self>) -> Ptr<Self> {
        self.__pn.assign_move(__p.__pn.p());
        self.p()
    }

    #[inline]
    pub unsafe fn div_assign(&self, __p: Ptr<Self>) -> Ptr<Self> {
        if __p.is_absolute() {
            self.__pn.assign_str_str_2(__p.__pn.p());
            return self.p();
        }
        if self.has_filename() {
            self.__pn.add_assign_i8(Self::PREFERRED_SEPARATOR);
        }
        self.__pn.add_assign(__p.native());
        self.p()
    }
}

#[inline]
pub unsafe fn eq_path(__lhs: Ptr<path>, __rhs: Ptr<path>) -> bool {
    __compare(__lhs.raw(), rt::same_bytes(__rhs.__pn.to_basic_string_view())) == 0
}

#[inline]
pub unsafe fn div(ret: Ptr<path>, __lhs: Ptr<path>, __rhs: Ptr<path>) {
    *ret.m() = path::new_copy(__lhs);
    let _result = rt::guard(ret);
    ret.div_assign(__rhs);
    core::mem::forget(_result);
}

impl path {
    /// native format observers
    #[inline]
    pub unsafe fn native(&self) -> Ptr<string> { self.__pn.p() }

    #[inline]
    pub unsafe fn c_str(&self) -> Ptr<i8> { self.__pn.c_str() }

    #[inline]
    pub unsafe fn string(&self, ret: Ptr<string>) { *ret.m() = string::new_copy(self.__pn.p()); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parent_path(&self, ret: Ptr<Self>) {
        *ret.m() = {
            Self::from_string(Ptr::to(
                &mut rt::scoped(string::with_string_view(
                    rt::same_bytes(__parent_path(self.p().raw())),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ))
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn stem(&self, ret: Ptr<Self>) {
        *ret.m() = {
            Self::from_string(Ptr::to(
                &mut rt::scoped(string::with_string_view(
                    rt::same_bytes(__stem(self.p().raw())),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn extension(&self, ret: Ptr<Self>) {
        *ret.m() = {
            Self::from_string(Ptr::to(
                &mut rt::scoped(string::with_string_view(
                    rt::same_bytes(__extension(self.p().raw())),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ))
        };
    }

    /// query
    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__pn.empty() }

    #[inline]
    pub unsafe fn has_root_directory(&self) -> bool {
        !rt::same_bytes::<_, string_view>(__root_directory(self.p().raw())).empty()
    }

    #[inline]
    pub unsafe fn has_filename(&self) -> bool { !rt::same_bytes::<_, string_view>(__filename(self.p().raw())).empty() }

    #[inline]
    pub unsafe fn is_absolute(&self) -> bool { self.has_root_directory() }

    #[inline]
    pub unsafe fn is_relative(&self) -> bool { !self.is_absolute() }
}

#[inline]
pub unsafe fn print_path(__os: Ptr<ostream>, __p: Ptr<path>) -> Ptr<ostream> {
    print_i8_quoted_output_proxy(__os, Ptr::to(&mut quoted(__p.native(), b'"' as i8, 92)));
    __os
}

impl rt::Destroy for path {
    #[inline(always)]
    unsafe fn destroy(this: *mut path) { path::destroy(&*this) }
}

rt::forward!(path as NewWithZone<Ptr<path>, false, (), (), (), false>: new(__p: Ptr<path>) -> Self = Self::new_copy);

pub trait AppendSource<T, _Source>: Sized {
    unsafe fn __append_source(__dest: Ptr<string>, __s: T);
}

rt::forward!(Ptr<ostream> as OpShl<path, i8, CharTraitsI8>: op_shl(__os: Self, __p: Ptr<path>) -> Self = print_path);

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
    pub unsafe fn new() -> Self { Self { __imp: shared_ptr::new(), __rec: false } }

    #[inline]
    pub unsafe fn construct(&self, __p: Ptr<path>, __xoptions: directory_options) {
        construct_with_path_and_opt(self.p().raw(), __p.raw(), __xoptions, ptr::null_mut());
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { __imp: shared_ptr::new_copy(other.__imp), __rec: other.__rec }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { __imp: shared_ptr::new_move(other.__imp.p()), __rec: other.__rec }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.__imp.destroy(); }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<directory_entry> { Ptr::new(__dereference_2(self.p().raw())) }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> { Ptr::new(__increment_2(self.p().raw(), ptr::null_mut())) }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for recursive_directory_iterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut recursive_directory_iterator) { recursive_directory_iterator::destroy(&*this) }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn eq_recursive_directory_iterator(
    __lhs: Ptr<recursive_directory_iterator>,
    __rhs: Ptr<recursive_directory_iterator>,
) -> bool {
    eq_value(__lhs.__imp, __rhs.__imp)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn ne_recursive_directory_iterator(
    __lhs: Ptr<recursive_directory_iterator>,
    __rhs: Ptr<recursive_directory_iterator>,
) -> bool {
    !eq_recursive_directory_iterator(__lhs, __rhs)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn begin_recursive_directory_iterator(
    mut __iter: recursive_directory_iterator,
) -> recursive_directory_iterator {
    let _iter = rt::guard(__iter.p());
    recursive_directory_iterator::new_move(__iter.p())
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn end_recursive_directory_iterator(mut p1: recursive_directory_iterator) -> recursive_directory_iterator {
    let _unnamed = rt::guard(p1.p());
    recursive_directory_iterator::new()
}
