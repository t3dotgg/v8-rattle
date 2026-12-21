// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/regex

use std::ptr;
use crate::imports::{
    __exec, __get_classname, __get_collation_name, __libcpp_verbose_abort, __libcpp_verbose_abort_2, construct_12,
    construct_copy_locale, dispose_39, name_2,
};
use crate::include::v8_maybe;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::iterator;
use crate::lib::algorithm::{copy_2, equal_3, find, find_wrap_iter, search};
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
use crate::lib::deque::deque;
use crate::lib::iterator::{Distance, __wrap_iter, back_insert_iterator, back_inserter, distance, eq_wrap_iter, next, prev};
use crate::lib::locale_dir::{ctype, ctype_base, locale, use_facet_ctype};
use crate::lib::memory::{__to_address, allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::string::{CharTraitsI8, CopyNonOverlappingRange, InitWithSizeClosure, cmp, eq_str, string};
use crate::lib::utility::{__exception_guard_exceptions, make_pair, make_pair_2, pair};
use crate::lib::vector::{VectorI8Pair, VectorStringPairString, VectorUsizePairStr, vector};
use crate::src::copies::lib::locale_dir::{collate, use_facet};
use crate::src::copies::lib::utility::eq_i8;
use rt::{Place as _, Ptr, Text as _};

// syntax_option_type

pub type syntax_option_type = u32;
pub const ICASE: syntax_option_type = 1 << 0;
pub const NOSUBS: syntax_option_type = 1 << 1;
pub const OPTIMIZE: syntax_option_type = 1 << 2;
pub const COLLATE: syntax_option_type = 1 << 3;
pub const ECMA_SCRIPT: syntax_option_type = 1 << 9;
pub const BASIC: syntax_option_type = 1 << 4;
pub const EXTENDED: syntax_option_type = 1 << 5;
pub const AWK: syntax_option_type = 1 << 6;
pub const GREP: syntax_option_type = 1 << 7;
pub const EGREP: syntax_option_type = 1 << 8;
/// 1 << 9 may be used by ECMAScript
pub const MULTILINE: syntax_option_type = 1 << 10;

#[inline]
pub unsafe fn __get_grammar(__g: syntax_option_type) -> syntax_option_type { __g & 0x3F0 }

#[inline]
pub unsafe fn bitand(__x: syntax_option_type, __y: syntax_option_type) -> syntax_option_type { __x & __y }

#[inline]
pub unsafe fn bitor(__x: syntax_option_type, __y: syntax_option_type) -> syntax_option_type { __x | __y }

#[inline]
pub unsafe fn bitor_assign(__x: Ptr<syntax_option_type>, __y: syntax_option_type) -> Ptr<syntax_option_type> {
    *__x.m() = bitor(*__x, __y);
    __x
}

// match_flag_type

pub type match_flag_type = u32;
pub const MATCH_DEFAULT: match_flag_type = 0;
pub const MATCH_NOT_BOL: match_flag_type = 1 << 0;
pub const MATCH_NOT_EOL: match_flag_type = 1 << 1;
pub const MATCH_NOT_BOW: match_flag_type = 1 << 2;
pub const MATCH_NOT_EOW: match_flag_type = 1 << 3;
pub const MATCH_ANY: match_flag_type = 1 << 4;
pub const MATCH_NOT_NULL: match_flag_type = 1 << 5;
pub const MATCH_CONTINUOUS: match_flag_type = 1 << 6;
pub const MATCH_PREV_AVAIL: match_flag_type = 1 << 7;
pub const FORMAT_DEFAULT: match_flag_type = 0;
pub const FORMAT_SED: match_flag_type = 1 << 8;
pub const FORMAT_NO_COPY: match_flag_type = 1 << 9;
pub const FORMAT_FIRST_ONLY: match_flag_type = 1 << 10;
pub const NO_UPDATE_POS: match_flag_type = 1 << 11;
pub const FULL_MATCH: match_flag_type = 1 << 12;

#[inline]
pub unsafe fn bitnot(__x: match_flag_type) -> match_flag_type { !__x & 0x0FFF }

#[inline]
pub unsafe fn bitand_match_flag_type(__x: match_flag_type, __y: match_flag_type) -> match_flag_type { __x & __y }

#[inline]
pub unsafe fn bitor_match_flag_type(__x: match_flag_type, __y: match_flag_type) -> match_flag_type { __x | __y }

#[inline]
pub unsafe fn bitand_assign(__x: Ptr<match_flag_type>, __y: match_flag_type) -> Ptr<match_flag_type> {
    *__x.m() = bitand_match_flag_type(*__x, __y);
    __x
}

#[inline]
pub unsafe fn bitor_assign_match_flag_type(__x: Ptr<match_flag_type>, __y: match_flag_type) -> Ptr<match_flag_type> {
    *__x.m() = bitor_match_flag_type(*__x, __y);
    __x
}

#[inline]
pub unsafe fn __throw_regex_error() -> ! {
    __libcpp_verbose_abort_2(c"regex_error was thrown in -fno-exceptions mode".as_ptr())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct regex_traits {
    pub __loc: locale,
    pub __ct: Ptr<ctype>,
    pub __col: Ptr<collate>,
}

impl regex_traits {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        construct_copy_locale(self.__loc.p().raw(), other.__loc.p().raw());
        self.m().__ct = other.__ct;
        self.m().__col = other.__col;
    }

    #[inline]
    pub unsafe fn destroy(&self) { dispose_39(self.__loc.p().raw()); }

    #[inline]
    pub unsafe fn length(__p: Ptr<i8>) -> usize { CharTraitsI8::length_2(__p) }

    #[inline]
    pub unsafe fn translate(&self, __c: i8) -> i8 { __c }

    #[inline]
    pub unsafe fn transform_primary<_ForwardIterator: Copy>(
        &self,
        ret: Ptr<string>,
        __f: _ForwardIterator,
        __l: _ForwardIterator,
    ) where
        __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, _ForwardIterator>>: rt::Destroy,
        _ForwardIterator: Distance,
        string: CopyNonOverlappingRange<_ForwardIterator>,
    {
        self.__transform_primary(ret, __f, __l, 0);
    }

    #[inline]
    pub unsafe fn lookup_collatename<_ForwardIterator: Copy>(
        &self,
        ret: Ptr<string>,
        __f: _ForwardIterator,
        __l: _ForwardIterator,
    ) where
        Self: LookupCollatename<_ForwardIterator>,
    {
        <Self as LookupCollatename<_ForwardIterator>>::__lookup_collatename(self, ret, __f, __l, 0);
    }

    #[inline]
    pub unsafe fn lookup_collatename_str(&self, ret: Ptr<string>, __f: Ptr<i8>, __l: Ptr<i8>) {
        self.__lookup_collatename_str(ret, __f, __l, 0);
    }

    #[inline]
    pub unsafe fn lookup_classname<_ForwardIterator: Copy>(
        &self,
        __f: _ForwardIterator,
        __l: _ForwardIterator,
        __icase: bool,
    ) -> u16
    where
        Self: LookupClassname<_ForwardIterator>,
    {
        <Self as LookupClassname<_ForwardIterator>>::__lookup_classname(self, __f, __l, __icase, 0)
    }

    #[inline]
    pub unsafe fn value(&self, __ch: i8, __radix: i32) -> i32 { self.__regex_traits_value(__ch, __radix) }

    #[inline]
    pub unsafe fn getloc(&self, ret: Ptr<locale>) { construct_copy_locale(ret.raw(), self.__loc.p().raw()); }

    #[inline]
    pub unsafe fn __regex_traits_value(&self, __ch: i8, __radix: i32) -> i32 {
        Self::__regex_traits_value_u8(__ch as u8, __radix)
    }

    pub unsafe fn construct(&self) {
        construct_12(self.__loc.p().raw());
        self.__init();
    }

    pub unsafe fn translate_nocase(&self, __c: i8) -> i8 { self.__ct.tolower(__c) }

    pub unsafe fn transform<_ForwardIterator: Copy>(
        &self,
        ret: Ptr<string>,
        __f: _ForwardIterator,
        __l: _ForwardIterator,
    ) where
        __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, _ForwardIterator>>: rt::Destroy,
        _ForwardIterator: Distance,
        string: CopyNonOverlappingRange<_ForwardIterator>,
    {
        rt::scoped!(string, s = string::with_first_i8::<_ForwardIterator>(__f, __l, rt::zeroed!(allocator<i8>)));
        self.__col.transform(ret, s.data_mut(), s.data_mut().add(s.size()));
    }

    pub unsafe fn __init(&self) {
        self.m().__ct = use_facet_ctype(self.__loc.p());
        self.m().__col = use_facet(self.__loc.p());
    }

    pub unsafe fn __transform_primary<_ForwardIterator: Copy>(
        &self,
        ret: Ptr<string>,
        __f: _ForwardIterator,
        __l: _ForwardIterator,
        p3: i8,
    ) where
        __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, _ForwardIterator>>: rt::Destroy,
        _ForwardIterator: Distance,
        string: CopyNonOverlappingRange<_ForwardIterator>,
    {
        rt::scoped!(string, s = string::with_first_i8::<_ForwardIterator>(__f, __l, rt::zeroed!(allocator<i8>)));
        self.__col.transform(ret, s.data(), s.data().add(s.size()));
        let _d = rt::guard(ret);
        // glibc's strxfrm() likewise writes the whole primary level first, then a
        // '\1' level separator (and a trailing '\0' after the last level); real
        // weight bytes are always >= 2.  Keep only the primary level, as above.
        let sep = ret.find_2(1, 0);
        if sep != usize::MAX {
            ret.erase_usize(sep, usize::MAX);
        }
        core::mem::forget(_d);
    }

    pub unsafe fn __lookup_collatename_i8(&self, ret: Ptr<string>, __f: Ptr<i8>, __l: Ptr<i8>, p3: i8) {
        rt::scoped!(string, s = string::with_first_i8(__f, __l, rt::zeroed!(allocator<i8>)));
        *ret.m() = string::new();
        let _r = rt::guard(ret);
        if !s.empty() {
            {
                rt::temp!(t, string);
                ret.assign_move({
                    __get_collation_name(t.p().raw(), s.c_str().raw());
                    t.live()
                });
            }
            if ret.empty() && s.size() <= 2 {
                {
                    rt::object!(string, t = self.__col.transform(s.data_mut(), s.data_mut().add(s.size())));
                    ret.assign_move(t);
                }
                if ret.size() == 1 || ret.size() == 12 {
                    ret.assign_str_str_2(s.p());
                } else {
                    ret.clear();
                }
            }
        }
        core::mem::forget(_r);
    }

    pub unsafe fn __lookup_collatename_str(&self, ret: Ptr<string>, __f: Ptr<i8>, __l: Ptr<i8>, p3: i8) {
        rt::scoped!(string, s = string::with_first_str(__f, __l, rt::zeroed!(allocator<i8>)));
        *ret.m() = string::new();
        let _r = rt::guard(ret);
        if !s.empty() {
            {
                rt::temp!(t, string);
                ret.assign_move({
                    __get_collation_name(t.p().raw(), s.c_str().raw());
                    t.live()
                });
            }
            if ret.empty() && s.size() <= 2 {
                {
                    rt::object!(string, t = self.__col.transform(s.data_mut(), s.data_mut().add(s.size())));
                    ret.assign_move(t);
                }
                if ret.size() == 1 || ret.size() == 12 {
                    ret.assign_str_str_2(s.p());
                } else {
                    ret.clear();
                }
            }
        }
        core::mem::forget(_r);
    }

    pub unsafe fn __lookup_classname(&self, __f: Ptr<i8>, __l: Ptr<i8>, __icase: bool, p4: i8) -> u16 {
        rt::scoped!(string, s = string::with_first_str(__f, __l, rt::zeroed!(allocator<i8>)));
        self.__ct.tolower_ptr(s.index_mut(0), s.index_mut(0).add(s.size()));
        __get_classname(s.c_str().raw(), __icase)
    }

    pub unsafe fn isctype(&self, __c: i8, __m: u16) -> bool {
        if self.__ct.is(__m, __c) {
            return true;
        }
        __c as u8 == b'_' && (__m & 128) != 0
    }

    pub unsafe fn __regex_traits_value_u8(mut __ch: u8, __radix: i32) -> i32 {
        // '0' <= __ch && __ch <= '7'
        if __is_07(__ch) {
            return __ch as i32 - b'0' as i32;
        }
        if __radix != 8 {
            // '8' <= __ch && __ch <= '9'
            if __is_89(__ch) {
                return __ch as i32 - b'0' as i32;
            }
            if __radix == 16 {
                __ch = __to_lower(__ch); // tolower
                if b'a' <= __ch && __ch <= b'f' {
                    return __ch as i32 - (b'a' as i32 - 10);
                }
            }
        }
        -1
    }
}

pub trait LookupCollatename<_ForwardIterator>: Sized {
    unsafe fn __lookup_collatename(&self, ret: Ptr<string>, __f: _ForwardIterator, __l: _ForwardIterator, p3: i8);
}

pub trait LookupClassname<_ForwardIterator>: Sized {
    unsafe fn __lookup_classname(&self, __f: _ForwardIterator, __l: _ForwardIterator, __icase: bool, p4: i8) -> u16;
}

rt::forward!(regex_traits as LookupCollatename<Ptr<i8>>: __lookup_collatename(&self, ret: Ptr<string>, __f: Ptr<i8>, __l: Ptr<i8>, p3: i8) = Self::__lookup_collatename_i8);
#[cfg(feature = "testing")]
rt::forward!(regex_traits as LookupCollatename<__wrap_iter<Ptr<i8>>>: __lookup_collatename(&self, ret: Ptr<string>, __f: __wrap_iter<Ptr<i8>>, __l: __wrap_iter<Ptr<i8>>, p3: i8) = Self::__lookup_collatename_str_wrap_iter);
rt::forward!(regex_traits as LookupClassname<Ptr<i8>>: __lookup_classname(&self, __f: Ptr<i8>, __l: Ptr<i8>, __icase: bool, p4: i8) -> u16 = Self::__lookup_classname);
#[cfg(feature = "testing")]
rt::forward!(regex_traits as LookupClassname<__wrap_iter<Ptr<i8>>>: __lookup_classname(&self, __f: __wrap_iter<Ptr<i8>>, __l: __wrap_iter<Ptr<i8>>, __icase: bool, p4: i8) -> u16 = Self::__lookup_classname_wrap_iter);

#[inline]
pub unsafe fn __is_07(__c: u8) -> bool { (__c & 0xF8) == 0x30 }

#[inline]
pub unsafe fn __is_89(__c: u8) -> bool { (__c & 0xFE) == 0x38 }

#[inline]
pub unsafe fn __to_lower(__c: u8) -> u8 { __c | 0x20 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __state {
    pub __do: i32,
    pub __first: Ptr<i8>,
    pub __current: Ptr<i8>,
    pub __last: Ptr<i8>,
    pub __sub_matches: vector<csub_match, allocator<csub_match>>,
    pub __loop_data: VectorUsizePairStr,
    pub __node: Ptr<__node>,
    pub __flags: match_flag_type,
    pub __at_first: bool,
}

impl __state {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            __do: other.__do,
            __first: other.__first,
            __current: other.__current,
            __last: other.__last,
            __sub_matches: vector::new_move(other.__sub_matches.p()),
            __loop_data: VectorUsizePairStr::new_move(other.__loop_data.p()),
            __node: other.__node,
            __flags: other.__flags,
            __at_first: other.__at_first,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            __do: other.__do,
            __first: other.__first,
            __current: other.__current,
            __last: other.__last,
            __sub_matches: vector::new_copy_vector(other.__sub_matches.p()),
            __loop_data: VectorUsizePairStr::new_copy_vector_3(other.__loop_data.p()),
            __node: other.__node,
            __flags: other.__flags,
            __at_first: other.__at_first,
        }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().__do = other.__do;
        self.m().__first = other.__first;
        self.m().__current = other.__current;
        self.m().__last = other.__last;
        self.__sub_matches.assign_value_csub_match(other.__sub_matches.p());
        self.__loop_data.assign_value_pair(other.__loop_data.p());
        self.m().__node = other.__node;
        self.m().__flags = other.__flags;
        self.m().__at_first = other.__at_first;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.__loop_data.destroy();
        self.__sub_matches.destroy();
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __do: 0,
            __first: Ptr::null(),
            __current: Ptr::null(),
            __last: Ptr::null(),
            __sub_matches: vector::new(),
            __loop_data: VectorUsizePairStr::new(),
            __node: Ptr::null(),
            __flags: 0,
            __at_first: false,
        }
    }
}

rt::forward!(__state as NewWithZone<Ptr<__state>, false, (), (), (), false>: new(other: Ptr<__state>) -> Self = Self::new_move);

pub type StateEnum = i32;
impl __state {
    pub const END_STATE: StateEnum = -1000;
    /// -999
    pub const CONSUME_INPUT: StateEnum = -999;
    /// -998
    pub const BEGIN_MARKED_EXPR: StateEnum = -998;
    /// -997
    pub const END_MARKED_EXPR: StateEnum = -997;
    /// -996
    pub const POP_STATE: StateEnum = -996;
    /// -995
    pub const ACCEPT_AND_CONSUME: StateEnum = -995;
    /// -994
    pub const ACCEPT_BUT_NOT_CONSUME: StateEnum = -994;
    /// -993
    pub const REJECT: StateEnum = -993;
    pub const SPLIT: StateEnum = -992;
    pub const REPEAT: StateEnum = -991;
}

impl rt::Destroy for __state {
    #[inline(always)]
    unsafe fn destroy(this: *mut __state) { __state::destroy(&*this) }
}

// __node

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __node {
    pub vptr: Ptr<rt::Table>,
}

impl __node {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(NODE_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<NodeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn dyn___exec(&self, p1: Ptr<__state>) {
        ((*self.p().cast::<Ptr<NodeVtable>>()).__exec)(self.p().raw(), p1.raw())
    }

    #[inline]
    pub unsafe fn __exec(&self, p1: Ptr<__state>) {}

    #[inline(always)]
    pub unsafe fn dyn___exec_split(&self, p1: bool, p2: Ptr<__state>) {
        ((*self.p().cast::<Ptr<NodeVtable>>()).__exec_split)(self.p().raw(), p1, p2.raw())
    }

    #[inline]
    pub unsafe fn __exec_split(&self, p1: bool, p2: Ptr<__state>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeVtable {
    pub destroy: unsafe fn(*mut __node),
    pub delete: unsafe fn(*mut __node),
    pub __exec: unsafe fn(*const __node, *mut __state),
    pub __exec_split: unsafe fn(*const __node, bool, *mut __state),
}

pub static NODE_VTABLE: rt::Const<(rt::VTable<NodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { (*p0).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __end_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __end_state {
    pub base: __node,
}

rt::derives!(__end_state, base: __node);

impl __end_state {
    #[inline]
    pub unsafe fn destroy(&self) { __node::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: __node::new() };
        this.vptr = Ptr::new(rt::table!(END_STATE_VTABLE));
        this
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) { __s.m().__do = __state::END_STATE; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EndStateVtable {
    pub destroy: unsafe fn(*mut __end_state),
    pub delete: unsafe fn(*mut __end_state),
    pub __exec: unsafe fn(*const __end_state, *mut __state),
    pub __exec_split: unsafe fn(*const __end_state, bool, *mut __state),
}

pub static END_STATE_VTABLE: rt::Const<(rt::VTable<EndStateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EndStateVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __has_one_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __has_one_state {
    pub base: __node,
    pub __first: Ptr<__node>,
}

rt::derives!(__has_one_state, base: __node);

impl __has_one_state {
    #[inline]
    pub unsafe fn destroy(&self) { __node::destroy(self); }

    #[inline]
    pub unsafe fn new(__s: Ptr<__node>) -> Self {
        let mut this = Self { base: __node::new(), __first: __s };
        this.vptr = Ptr::new(rt::table!(HAS_ONE_STATE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn first(&self) -> Ptr<__node> { self.__first }

    #[inline]
    pub unsafe fn first_mut(&self) -> Ptr<Ptr<__node>> { self.__first.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasOneStateVtable {
    pub destroy: unsafe fn(*mut __has_one_state),
    pub delete: unsafe fn(*mut __has_one_state),
    pub __exec: unsafe fn(*const __has_one_state, *mut __state),
    pub __exec_split: unsafe fn(*const __has_one_state, bool, *mut __state),
}

pub static HAS_ONE_STATE_VTABLE: rt::Const<(rt::VTable<HasOneStateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HasOneStateVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { Ptr::new(p0 as *mut __node).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __owns_one_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __owns_one_state {
    pub base: __has_one_state,
}

rt::derives!(__owns_one_state, base: __has_one_state);

impl __owns_one_state {
    #[inline]
    pub unsafe fn new(__s: Ptr<__node>) -> Self {
        let mut this = Self { base: __has_one_state::new(__s) };
        this.vptr = Ptr::new(rt::table!(OWNS_ONE_STATE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<OwnsOneStateVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(OWNS_ONE_STATE_VTABLE));
        let p = *self.first_mut();
        if !p.is_null() {
            p.delete();
        }
        __has_one_state::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnsOneStateVtable {
    pub destroy: unsafe fn(*mut __owns_one_state),
    pub delete: unsafe fn(*mut __owns_one_state),
    pub __exec: unsafe fn(*const __owns_one_state, *mut __state),
    pub __exec_split: unsafe fn(*const __owns_one_state, bool, *mut __state),
}

pub static OWNS_ONE_STATE_VTABLE: rt::Const<(rt::VTable<OwnsOneStateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OwnsOneStateVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { Ptr::new(p0 as *mut __node).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __empty_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __empty_state {
    pub base: __owns_one_state,
}

rt::derives!(__empty_state, base: __owns_one_state);

impl __empty_state {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<EmptyStateVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { __owns_one_state::destroy(self); }

    #[inline]
    pub unsafe fn new(__s: Ptr<__node>) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EMPTY_STATE_VTABLE));
        this
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
        __s.m().__node = self.first();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStateVtable {
    pub destroy: unsafe fn(*mut __empty_state),
    pub delete: unsafe fn(*mut __empty_state),
    pub __exec: unsafe fn(*const __empty_state, *mut __state),
    pub __exec_split: unsafe fn(*const __empty_state, bool, *mut __state),
}

pub static EMPTY_STATE_VTABLE: rt::Const<(rt::VTable<EmptyStateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EmptyStateVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __empty_non_own_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __empty_non_own_state {
    pub base: __has_one_state,
}

rt::derives!(__empty_non_own_state, base: __has_one_state);

impl __empty_non_own_state {
    #[inline]
    pub unsafe fn destroy(&self) { __has_one_state::destroy(self); }

    #[inline]
    pub unsafe fn new(__s: Ptr<__node>) -> Self {
        let mut this = Self { base: __has_one_state::new(__s) };
        this.vptr = Ptr::new(rt::table!(EMPTY_NON_OWN_STATE_VTABLE));
        this
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
        __s.m().__node = self.first();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyNonOwnStateVtable {
    pub destroy: unsafe fn(*mut __empty_non_own_state),
    pub delete: unsafe fn(*mut __empty_non_own_state),
    pub __exec: unsafe fn(*const __empty_non_own_state, *mut __state),
    pub __exec_split: unsafe fn(*const __empty_non_own_state, bool, *mut __state),
}

pub static EMPTY_NON_OWN_STATE_VTABLE: rt::Const<(rt::VTable<EmptyNonOwnStateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EmptyNonOwnStateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
            __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
        },
    },));

// __repeat_one_loop

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __repeat_one_loop {
    pub base: __has_one_state,
}

rt::derives!(__repeat_one_loop, base: __has_one_state);

impl __repeat_one_loop {
    #[inline]
    pub unsafe fn destroy(&self) { __has_one_state::destroy(self); }

    #[inline]
    pub unsafe fn new(__s: Ptr<__node>) -> Self {
        let mut this = Self { base: __has_one_state::new(__s) };
        this.vptr = Ptr::new(rt::table!(REPEAT_ONE_LOOP_VTABLE));
        this
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        __s.m().__do = __state::REPEAT;
        __s.m().__node = self.first();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepeatOneLoopVtable {
    pub destroy: unsafe fn(*mut __repeat_one_loop),
    pub delete: unsafe fn(*mut __repeat_one_loop),
    pub __exec: unsafe fn(*const __repeat_one_loop, *mut __state),
    pub __exec_split: unsafe fn(*const __repeat_one_loop, bool, *mut __state),
}

pub static REPEAT_ONE_LOOP_VTABLE: rt::Const<(rt::VTable<RepeatOneLoopVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RepeatOneLoopVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __owns_two_states

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __owns_two_states {
    pub base: __owns_one_state,
    pub __second: Ptr<__owns_one_state>,
}

rt::derives!(__owns_two_states, base: __owns_one_state);

impl __owns_two_states {
    #[inline]
    pub unsafe fn new(__s1: Ptr<__node>, __s2: Ptr<__owns_one_state>) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s1), __second: __s2 };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OWNS_TWO_STATES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn second(&self) -> Ptr<__owns_one_state> { self.__second }

    #[inline]
    pub unsafe fn second_mut(&self) -> Ptr<Ptr<__owns_one_state>> { self.__second.p() }

    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OWNS_TWO_STATES_VTABLE));
        if !self.__second.is_null() {
            self.__second.delete();
        }
        __owns_one_state::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnsTwoStatesVtable {
    pub destroy: unsafe fn(*mut __owns_two_states),
    pub delete: unsafe fn(*mut __owns_two_states),
    pub __exec: unsafe fn(*const __owns_two_states, *mut __state),
    pub __exec_split: unsafe fn(*const __owns_two_states, bool, *mut __state),
}

pub static OWNS_TWO_STATES_VTABLE: rt::Const<(rt::VTable<OwnsTwoStatesVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OwnsTwoStatesVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { Ptr::new(p0 as *mut __node).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __loop

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __loop {
    pub base: __owns_two_states,
    pub __min: usize,
    pub __max: usize,
    pub __loop_id: u32,
    pub __mexp_begin: u32,
    pub __mexp_end: u32,
    pub __greedy: bool,
}

rt::derives!(__loop, base: __owns_two_states);

impl __loop {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<LoopVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { __owns_two_states::destroy(self); }

    #[inline]
    pub unsafe fn new(
        __loop_id: u32,
        __s1: Ptr<__node>,
        __s2: Ptr<__owns_one_state>,
        __mexp_begin: u32,
        __mexp_end: u32,
        __greedy: bool,
        __min: usize,
        __max: usize,
    ) -> Self {
        let mut this = Self {
            base: __owns_two_states::new(__s1, __s2),
            __min,
            __max,
            __loop_id,
            __mexp_begin,
            __mexp_end,
            __greedy,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn __init_repeat(&self, __s: Ptr<__state>) {
        __s.__loop_data.index_mut(self.__loop_id as usize).m().second = __s.__current;
        let mut i = self.__mexp_begin.wrapping_sub(1) as usize;
        while i != self.__mexp_end.wrapping_sub(1) as usize {
            __s.__sub_matches.index_mut(i).m().first = __s.__last;
            __s.__sub_matches.index_mut(i).m().second = __s.__last;
            __s.__sub_matches.index_mut(i).m().matched = false;
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        if __s.__do == __state::REPEAT {
            let p = __s.__loop_data.index_mut(self.__loop_id as usize).first.p();
            *p.m() = (*p).wrapping_add(1);
            let mut do_repeat = *p < self.__max;
            let do_alt = __s.__loop_data.index_mut(self.__loop_id as usize).first >= self.__min;
            if do_repeat && do_alt && __s.__loop_data.index_mut(self.__loop_id as usize).second == __s.__current {
                do_repeat = false;
            }
            if do_repeat && do_alt {
                __s.m().__do = __state::SPLIT;
            } else if do_repeat {
                __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
                __s.m().__node = self.first();
                self.__init_repeat(__s);
            } else {
                __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
                __s.m().__node = self.second().base.base.p();
            }
        } else {
            __s.__loop_data.index_mut(self.__loop_id as usize).m().first = 0;
            let mut do_repeat = 0 < self.__max;
            let do_alt = 0 >= self.__min;
            if do_repeat && do_alt {
                __s.m().__do = __state::SPLIT;
            } else if do_repeat {
                __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
                __s.m().__node = self.first();
                self.__init_repeat(__s);
            } else {
                __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
                __s.m().__node = self.second().base.base.p();
            }
        }
    }

    pub unsafe fn __exec_split(&self, __second: bool, __s: Ptr<__state>) {
        __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
        if self.__greedy != __second {
            __s.m().__node = self.first();
            self.__init_repeat(__s);
        } else {
            __s.m().__node = self.second().base.base.p();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopVtable {
    pub destroy: unsafe fn(*mut __loop),
    pub delete: unsafe fn(*mut __loop),
    pub __exec: unsafe fn(*const __loop, *mut __state),
    pub __exec_split: unsafe fn(*const __loop, bool, *mut __state),
}

pub static LOOP_VTABLE: rt::Const<(rt::VTable<LoopVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { (*p0).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __alternate

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alternate {
    pub base: __owns_two_states,
}

rt::derives!(__alternate, base: __owns_two_states);

impl __alternate {
    #[inline]
    pub unsafe fn destroy(&self) { __owns_two_states::destroy(self); }

    #[inline]
    pub unsafe fn new(__s1: Ptr<__owns_one_state>, __s2: Ptr<__owns_one_state>) -> Self {
        let mut this = Self { base: __owns_two_states::new(__s1.base.base.p(), __s2) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ALTERNATE_VTABLE));
        this
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) { __s.m().__do = __state::SPLIT; }

    pub unsafe fn __exec_split(&self, __second: bool, __s: Ptr<__state>) {
        __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
        if __second {
            __s.m().__node = self.second().base.base.p();
        } else {
            __s.m().__node = self.first();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlternateVtable {
    pub destroy: unsafe fn(*mut __alternate),
    pub delete: unsafe fn(*mut __alternate),
    pub __exec: unsafe fn(*const __alternate, *mut __state),
    pub __exec_split: unsafe fn(*const __alternate, bool, *mut __state),
}

pub static ALTERNATE_VTABLE: rt::Const<(rt::VTable<AlternateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AlternateVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { (*p0).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __begin_marked_subexpression

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __begin_marked_subexpression {
    pub base: __owns_one_state,
    pub __mexp: u32,
}

rt::derives!(__begin_marked_subexpression, base: __owns_one_state);

impl __begin_marked_subexpression {
    #[inline]
    pub unsafe fn destroy(&self) { __owns_one_state::destroy(self); }

    #[inline]
    pub unsafe fn new(__mexp: u32, __s: Ptr<__node>) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s), __mexp };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BEGIN_MARKED_SUBEXPRESSION_VTABLE));
        this
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
        __s.__sub_matches.index_mut(self.__mexp.wrapping_sub(1) as usize).m().first = __s.__current;
        __s.m().__node = self.first();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BeginMarkedSubexpressionVtable {
    pub destroy: unsafe fn(*mut __begin_marked_subexpression),
    pub delete: unsafe fn(*mut __begin_marked_subexpression),
    pub __exec: unsafe fn(*const __begin_marked_subexpression, *mut __state),
    pub __exec_split: unsafe fn(*const __begin_marked_subexpression, bool, *mut __state),
}

pub static BEGIN_MARKED_SUBEXPRESSION_VTABLE: rt::Const<(rt::VTable<BeginMarkedSubexpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BeginMarkedSubexpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
            __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
        },
    },));

// __end_marked_subexpression

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __end_marked_subexpression {
    pub base: __owns_one_state,
    pub __mexp: u32,
}

rt::derives!(__end_marked_subexpression, base: __owns_one_state);

impl __end_marked_subexpression {
    #[inline]
    pub unsafe fn destroy(&self) { __owns_one_state::destroy(self); }

    #[inline]
    pub unsafe fn new(__mexp: u32, __s: Ptr<__node>) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s), __mexp };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(END_MARKED_SUBEXPRESSION_VTABLE));
        this
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
        __s.__sub_matches.index_mut(self.__mexp.wrapping_sub(1) as usize).m().second = __s.__current;
        __s.__sub_matches.index_mut(self.__mexp.wrapping_sub(1) as usize).m().matched = true;
        __s.m().__node = self.first();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EndMarkedSubexpressionVtable {
    pub destroy: unsafe fn(*mut __end_marked_subexpression),
    pub delete: unsafe fn(*mut __end_marked_subexpression),
    pub __exec: unsafe fn(*const __end_marked_subexpression, *mut __state),
    pub __exec_split: unsafe fn(*const __end_marked_subexpression, bool, *mut __state),
}

pub static END_MARKED_SUBEXPRESSION_VTABLE: rt::Const<(rt::VTable<EndMarkedSubexpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EndMarkedSubexpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
            __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
        },
    },));

// __back_ref

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __back_ref {
    pub base: __owns_one_state,
    pub __mexp: u32,
}

rt::derives!(__back_ref, base: __owns_one_state);

impl __back_ref {
    #[inline]
    pub unsafe fn destroy(&self) { __owns_one_state::destroy(self); }

    #[inline]
    pub unsafe fn new(__mexp: u32, __s: Ptr<__node>) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s), __mexp };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BACK_REF_VTABLE));
        this
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        if self.__mexp as usize > __s.__sub_matches.size() {
            __throw_regex_error();
        }
        let sm = __s.__sub_matches.index_mut(self.__mexp.wrapping_sub(1) as usize);
        if sm.matched {
            let len: isize = rt::ptr_diff(sm.second, sm.first);
            if rt::ptr_diff(__s.__last, __s.__current) >= len && equal_3(sm.first, sm.second, __s.__current) {
                __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
                __s.m().__current = __s.__current.offset(len);
                __s.m().__node = self.first();
            } else {
                __s.m().__do = __state::REJECT;
                __s.m().__node = Ptr::null();
            }
        } else {
            __s.m().__do = __state::REJECT;
            __s.m().__node = Ptr::null();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackRefVtable {
    pub destroy: unsafe fn(*mut __back_ref),
    pub delete: unsafe fn(*mut __back_ref),
    pub __exec: unsafe fn(*const __back_ref, *mut __state),
    pub __exec_split: unsafe fn(*const __back_ref, bool, *mut __state),
}

pub static BACK_REF_VTABLE: rt::Const<(rt::VTable<BackRefVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackRefVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __back_ref_icase

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __back_ref_icase {
    pub base: __owns_one_state,
    pub __traits: regex_traits,
    pub __mexp: u32,
}

rt::derives!(__back_ref_icase, base: __owns_one_state);

impl __back_ref_icase {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BACK_REF_ICASE_VTABLE));
        self.__traits.destroy();
        __owns_one_state::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, __traits: Ptr<regex_traits>, __mexp: u32, __s: Ptr<__node>) {
        *self.p().cast::<__owns_one_state>().m() = __owns_one_state::new(__s);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BACK_REF_ICASE_VTABLE));
        self.__traits.construct_copy(__traits);
        self.m().__mexp = __mexp;
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        let mut jump: i32 = 0;
        let sm = __s.__sub_matches.index_mut(self.__mexp.wrapping_sub(1) as usize);
        'case: loop {
            if jump == 0 && sm.matched {
                let len: isize = rt::ptr_diff(sm.second, sm.first);
                if rt::ptr_diff(__s.__last, __s.__current) >= len {
                    for __i in 0..len {
                        if self.__traits.translate_nocase(*sm.first.offset(__i))
                            != self.__traits.translate_nocase(*__s.__current.offset(__i))
                        {
                            jump = 1;
                            continue 'case;
                        }
                    }
                    __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
                    __s.m().__current = __s.__current.offset(len);
                    __s.m().__node = self.first();
                } else {
                    __s.m().__do = __state::REJECT;
                    __s.m().__node = Ptr::null();
                }
            } else {
                jump = 0;
                __s.m().__do = __state::REJECT;
                __s.m().__node = Ptr::null();
            }
            break;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackRefIcaseVtable {
    pub destroy: unsafe fn(*mut __back_ref_icase),
    pub delete: unsafe fn(*mut __back_ref_icase),
    pub __exec: unsafe fn(*const __back_ref_icase, *mut __state),
    pub __exec_split: unsafe fn(*const __back_ref_icase, bool, *mut __state),
}

pub static BACK_REF_ICASE_VTABLE: rt::Const<(rt::VTable<BackRefIcaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackRefIcaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __back_ref_collate

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __back_ref_collate {
    pub base: __owns_one_state,
    pub __traits: regex_traits,
    pub __mexp: u32,
}

rt::derives!(__back_ref_collate, base: __owns_one_state);

impl __back_ref_collate {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BACK_REF_COLLATE_VTABLE));
        self.__traits.destroy();
        __owns_one_state::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, __traits: Ptr<regex_traits>, __mexp: u32, __s: Ptr<__node>) {
        *self.p().cast::<__owns_one_state>().m() = __owns_one_state::new(__s);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BACK_REF_COLLATE_VTABLE));
        self.__traits.construct_copy(__traits);
        self.m().__mexp = __mexp;
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        let mut jump: i32 = 0;
        let sm = __s.__sub_matches.index_mut(self.__mexp.wrapping_sub(1) as usize);
        'case: loop {
            if jump == 0 && sm.matched {
                let len: isize = rt::ptr_diff(sm.second, sm.first);
                if rt::ptr_diff(__s.__last, __s.__current) >= len {
                    for __i in 0..len {
                        if self.__traits.translate(*sm.first.offset(__i))
                            != self.__traits.translate(*__s.__current.offset(__i))
                        {
                            jump = 1;
                            continue 'case;
                        }
                    }
                    __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
                    __s.m().__current = __s.__current.offset(len);
                    __s.m().__node = self.first();
                } else {
                    __s.m().__do = __state::REJECT;
                    __s.m().__node = Ptr::null();
                }
            } else {
                jump = 0;
                __s.m().__do = __state::REJECT;
                __s.m().__node = Ptr::null();
            }
            break;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackRefCollateVtable {
    pub destroy: unsafe fn(*mut __back_ref_collate),
    pub delete: unsafe fn(*mut __back_ref_collate),
    pub __exec: unsafe fn(*const __back_ref_collate, *mut __state),
    pub __exec_split: unsafe fn(*const __back_ref_collate, bool, *mut __state),
}

pub static BACK_REF_COLLATE_VTABLE: rt::Const<(rt::VTable<BackRefCollateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackRefCollateVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __word_boundary

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __word_boundary {
    pub base: __owns_one_state,
    pub __traits: regex_traits,
    pub __invert: bool,
}

rt::derives!(__word_boundary, base: __owns_one_state);

impl __word_boundary {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WORD_BOUNDARY_VTABLE));
        self.__traits.destroy();
        __owns_one_state::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, __traits: Ptr<regex_traits>, __invert: bool, __s: Ptr<__node>) {
        *self.p().cast::<__owns_one_state>().m() = __owns_one_state::new(__s);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WORD_BOUNDARY_VTABLE));
        self.__traits.construct_copy(__traits);
        self.m().__invert = __invert;
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        let mut is_word_b = false;
        if __s.__first != __s.__last {
            if __s.__current == __s.__last {
                if bitand_match_flag_type(__s.__flags, MATCH_NOT_EOW) == 0 {
                    let c = *__s.__current.offset(-1);
                    is_word_b = c as u8 == b'_' || self.__traits.isctype(c, ctype_base::ALNUM);
                }
            } else if __s.__current == __s.__first && bitand_match_flag_type(__s.__flags, MATCH_PREV_AVAIL) == 0 {
                if bitand_match_flag_type(__s.__flags, MATCH_NOT_BOW) == 0 {
                    let c = *__s.__current;
                    is_word_b = c as u8 == b'_' || self.__traits.isctype(c, ctype_base::ALNUM);
                }
            } else {
                let c1 = *__s.__current.offset(-1);
                let c2 = *__s.__current;
                let is_c1_b = c1 as u8 == b'_' || self.__traits.isctype(c1, ctype_base::ALNUM);
                let is_c2_b = c2 as u8 == b'_' || self.__traits.isctype(c2, ctype_base::ALNUM);
                is_word_b = is_c1_b != is_c2_b;
            }
        }
        if is_word_b != self.__invert {
            __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
            __s.m().__node = self.first();
        } else {
            __s.m().__do = __state::REJECT;
            __s.m().__node = Ptr::null();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordBoundaryVtable {
    pub destroy: unsafe fn(*mut __word_boundary),
    pub delete: unsafe fn(*mut __word_boundary),
    pub __exec: unsafe fn(*const __word_boundary, *mut __state),
    pub __exec_split: unsafe fn(*const __word_boundary, bool, *mut __state),
}

pub static WORD_BOUNDARY_VTABLE: rt::Const<(rt::VTable<WordBoundaryVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WordBoundaryVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __l_anchor

#[inline]
pub unsafe fn __is_eol(__c: i8) -> bool { __c == 13 || __c as u8 == b'\n' }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __l_anchor_multiline {
    pub base: __owns_one_state,
    pub __multiline: bool,
}

rt::derives!(__l_anchor_multiline, base: __owns_one_state);

impl __l_anchor_multiline {
    #[inline]
    pub unsafe fn destroy(&self) { __owns_one_state::destroy(self); }

    #[inline]
    pub unsafe fn new(__multiline: bool, __s: Ptr<__node>) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s), __multiline };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(L_ANCHOR_MULTILINE_VTABLE));
        this
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        if __s.__at_first && __s.__current == __s.__first && bitand_match_flag_type(__s.__flags, MATCH_NOT_BOL) == 0 {
            __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
            __s.m().__node = self.first();
        } else if self.__multiline && !__s.__at_first && __is_eol(*prev(__s.__current)) {
            __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
            __s.m().__node = self.first();
        } else {
            __s.m().__do = __state::REJECT;
            __s.m().__node = Ptr::null();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LAnchorMultilineVtable {
    pub destroy: unsafe fn(*mut __l_anchor_multiline),
    pub delete: unsafe fn(*mut __l_anchor_multiline),
    pub __exec: unsafe fn(*const __l_anchor_multiline, *mut __state),
    pub __exec_split: unsafe fn(*const __l_anchor_multiline, bool, *mut __state),
}

pub static L_ANCHOR_MULTILINE_VTABLE: rt::Const<(rt::VTable<LAnchorMultilineVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LAnchorMultilineVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __r_anchor

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __r_anchor_multiline {
    pub base: __owns_one_state,
    pub __multiline: bool,
}

rt::derives!(__r_anchor_multiline, base: __owns_one_state);

impl __r_anchor_multiline {
    #[inline]
    pub unsafe fn destroy(&self) { __owns_one_state::destroy(self); }

    #[inline]
    pub unsafe fn new(__multiline: bool, __s: Ptr<__node>) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s), __multiline };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(R_ANCHOR_MULTILINE_VTABLE));
        this
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        if __s.__current == __s.__last && bitand_match_flag_type(__s.__flags, MATCH_NOT_EOL) == 0 {
            __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
            __s.m().__node = self.first();
        } else if self.__multiline && __is_eol(*__s.__current) {
            __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
            __s.m().__node = self.first();
        } else {
            __s.m().__do = __state::REJECT;
            __s.m().__node = Ptr::null();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAnchorMultilineVtable {
    pub destroy: unsafe fn(*mut __r_anchor_multiline),
    pub delete: unsafe fn(*mut __r_anchor_multiline),
    pub __exec: unsafe fn(*const __r_anchor_multiline, *mut __state),
    pub __exec_split: unsafe fn(*const __r_anchor_multiline, bool, *mut __state),
}

pub static R_ANCHOR_MULTILINE_VTABLE: rt::Const<(rt::VTable<RAnchorMultilineVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RAnchorMultilineVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __match_any

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_any {
    pub base: __owns_one_state,
}

rt::derives!(__match_any, base: __owns_one_state);

impl __match_any {
    #[inline]
    pub unsafe fn destroy(&self) { __owns_one_state::destroy(self); }

    #[inline]
    pub unsafe fn new(__s: Ptr<__node>) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MATCH_ANY_VTABLE));
        this
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        if __s.__current != __s.__last && *__s.__current != 0 {
            __s.m().__do = __state::ACCEPT_AND_CONSUME;
            __s.m().__current = __s.__current.add(1);
            __s.m().__node = self.first();
        } else {
            __s.m().__do = __state::REJECT;
            __s.m().__node = Ptr::null();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchAnyVtable {
    pub destroy: unsafe fn(*mut __match_any),
    pub delete: unsafe fn(*mut __match_any),
    pub __exec: unsafe fn(*const __match_any, *mut __state),
    pub __exec_split: unsafe fn(*const __match_any, bool, *mut __state),
}

pub static MATCH_ANY_VTABLE: rt::Const<(rt::VTable<MatchAnyVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatchAnyVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __match_any_but_newline

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_any_but_newline {
    pub base: __owns_one_state,
}

rt::derives!(__match_any_but_newline, base: __owns_one_state);

impl __match_any_but_newline {
    #[inline]
    pub unsafe fn destroy(&self) { __owns_one_state::destroy(self); }

    #[inline]
    pub unsafe fn new(__s: Ptr<__node>) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MATCH_ANY_BUT_NEWLINE_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchAnyButNewlineVtable {
    pub destroy: unsafe fn(*mut __match_any_but_newline),
    pub delete: unsafe fn(*mut __match_any_but_newline),
    pub __exec: unsafe fn(*const __match_any_but_newline, *mut __state),
    pub __exec_split: unsafe fn(*const __match_any_but_newline, bool, *mut __state),
}

pub static MATCH_ANY_BUT_NEWLINE_VTABLE: rt::Const<(rt::VTable<MatchAnyButNewlineVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatchAnyButNewlineVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            __exec: |p0, p1| unsafe { __exec(p0, p1) },
            __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
        },
    },));

// __match_char

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_char {
    pub base: __owns_one_state,
    pub __c: i8,
}

rt::derives!(__match_char, base: __owns_one_state);

impl __match_char {
    #[inline]
    pub unsafe fn destroy(&self) { __owns_one_state::destroy(self); }

    #[inline]
    pub unsafe fn new(__c: i8, __s: Ptr<__node>) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s), __c };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MATCH_CHAR_VTABLE));
        this
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        if __s.__current != __s.__last && *__s.__current == self.__c {
            __s.m().__do = __state::ACCEPT_AND_CONSUME;
            __s.m().__current = __s.__current.add(1);
            __s.m().__node = self.first();
        } else {
            __s.m().__do = __state::REJECT;
            __s.m().__node = Ptr::null();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCharVtable {
    pub destroy: unsafe fn(*mut __match_char),
    pub delete: unsafe fn(*mut __match_char),
    pub __exec: unsafe fn(*const __match_char, *mut __state),
    pub __exec_split: unsafe fn(*const __match_char, bool, *mut __state),
}

pub static MATCH_CHAR_VTABLE: rt::Const<(rt::VTable<MatchCharVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatchCharVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __match_char_icase

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_char_icase {
    pub base: __owns_one_state,
    pub __traits: regex_traits,
    pub __c: i8,
}

rt::derives!(__match_char_icase, base: __owns_one_state);

impl __match_char_icase {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MATCH_CHAR_ICASE_VTABLE));
        self.__traits.destroy();
        __owns_one_state::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, __traits: Ptr<regex_traits>, __c: i8, __s: Ptr<__node>) {
        *self.p().cast::<__owns_one_state>().m() = __owns_one_state::new(__s);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MATCH_CHAR_ICASE_VTABLE));
        self.__traits.construct_copy(__traits);
        self.m().__c = __traits.translate_nocase(__c);
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        if __s.__current != __s.__last && self.__traits.translate_nocase(*__s.__current) == self.__c {
            __s.m().__do = __state::ACCEPT_AND_CONSUME;
            __s.m().__current = __s.__current.add(1);
            __s.m().__node = self.first();
        } else {
            __s.m().__do = __state::REJECT;
            __s.m().__node = Ptr::null();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCharIcaseVtable {
    pub destroy: unsafe fn(*mut __match_char_icase),
    pub delete: unsafe fn(*mut __match_char_icase),
    pub __exec: unsafe fn(*const __match_char_icase, *mut __state),
    pub __exec_split: unsafe fn(*const __match_char_icase, bool, *mut __state),
}

pub static MATCH_CHAR_ICASE_VTABLE: rt::Const<(rt::VTable<MatchCharIcaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatchCharIcaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __match_char_collate

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_char_collate {
    pub base: __owns_one_state,
    pub __traits: regex_traits,
    pub __c: i8,
}

rt::derives!(__match_char_collate, base: __owns_one_state);

impl __match_char_collate {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MATCH_CHAR_COLLATE_VTABLE));
        self.__traits.destroy();
        __owns_one_state::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, __traits: Ptr<regex_traits>, __c: i8, __s: Ptr<__node>) {
        *self.p().cast::<__owns_one_state>().m() = __owns_one_state::new(__s);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MATCH_CHAR_COLLATE_VTABLE));
        self.__traits.construct_copy(__traits);
        self.m().__c = __traits.translate(__c);
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        if __s.__current != __s.__last && self.__traits.translate(*__s.__current) == self.__c {
            __s.m().__do = __state::ACCEPT_AND_CONSUME;
            __s.m().__current = __s.__current.add(1);
            __s.m().__node = self.first();
        } else {
            __s.m().__do = __state::REJECT;
            __s.m().__node = Ptr::null();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCharCollateVtable {
    pub destroy: unsafe fn(*mut __match_char_collate),
    pub delete: unsafe fn(*mut __match_char_collate),
    pub __exec: unsafe fn(*const __match_char_collate, *mut __state),
    pub __exec_split: unsafe fn(*const __match_char_collate, bool, *mut __state),
}

pub static MATCH_CHAR_COLLATE_VTABLE: rt::Const<(rt::VTable<MatchCharCollateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatchCharCollateVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

// __bracket_expression

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bracket_expression {
    pub base: __owns_one_state,
    pub __traits: regex_traits,
    pub __chars: vector<i8, allocator<i8>>,
    pub __neg_chars: vector<i8, allocator<i8>>,
    pub __ranges: VectorStringPairString,
    pub __digraphs: VectorI8Pair,
    pub __equivalences: vector<string, allocator<string>>,
    pub __mask: u16,
    pub __neg_mask: u16,
    pub __negate: bool,
    pub __icase: bool,
    pub __collate: bool,
    pub __might_have_digraph: bool,
}

rt::derives!(__bracket_expression, base: __owns_one_state);

impl __bracket_expression {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BRACKET_EXPRESSION_VTABLE));
        self.__equivalences.destroy_2();
        self.__digraphs.destroy();
        self.__ranges.destroy_2();
        self.__neg_chars.destroy();
        self.__chars.destroy();
        self.__traits.destroy();
        __owns_one_state::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        __traits: Ptr<regex_traits>,
        __s: Ptr<__node>,
        __negate: bool,
        __icase: bool,
        __collate: bool,
    ) {
        *self.p().cast::<__owns_one_state>().m() = __owns_one_state::new(__s);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BRACKET_EXPRESSION_VTABLE));
        self.__traits.construct_copy(__traits);
        self.m().__chars = vector::<i8, allocator<i8>>::new();
        self.m().__neg_chars = vector::<i8, allocator<i8>>::new();
        self.m().__ranges = VectorStringPairString::new();
        self.m().__digraphs = VectorI8Pair::new();
        self.m().__equivalences = vector::<string, allocator<string>>::new();
        self.m().__mask = 0;
        self.m().__neg_mask = 0;
        self.m().__negate = __negate;
        self.m().__icase = __icase;
        self.m().__collate = __collate;
        self.m().__might_have_digraph = {
            rt::object!(locale, t = self.__traits.getloc());
            rt::temp!(t_2, string);
            name_2(t_2.p().raw(), t.raw());
            !eq_str(t_2.live(), c"C".p())
        };
    }

    #[inline]
    pub unsafe fn __add_char(&self, __c: i8) {
        if self.__icase {
            self.__chars.push_back_move(self.__traits.translate_nocase(__c));
        } else if self.__collate {
            self.__chars.push_back_move(self.__traits.translate(__c));
        } else {
            self.__chars.push_back_copy(__c);
        }
    }

    #[inline]
    pub unsafe fn __add_neg_char(&self, __c: i8) {
        if self.__icase {
            self.__neg_chars.push_back_move(self.__traits.translate_nocase(__c));
        } else if self.__collate {
            self.__neg_chars.push_back_move(self.__traits.translate(__c));
        } else {
            self.__neg_chars.push_back_copy(__c);
        }
    }

    #[inline]
    pub unsafe fn __add_range(&self, __b: Ptr<string>, __e: Ptr<string>) {
        if self.__collate {
            if self.__icase {
                let mut i: usize = 0;
                while i < __b.size() {
                    *__b.index_mut(i).m() = self.__traits.translate_nocase(*__b.index_mut(i));
                    i += 1;
                }
                let mut i_2: usize = 0;
                while i_2 < __e.size() {
                    *__e.index_mut(i_2).m() = self.__traits.translate_nocase(*__e.index_mut(i_2));
                    i_2 += 1;
                }
            } else {
                let mut i: usize = 0;
                while i < __b.size() {
                    *__b.index_mut(i).m() = self.__traits.translate(*__b.index_mut(i));
                    i += 1;
                }
                let mut i_2: usize = 0;
                while i_2 < __e.size() {
                    *__e.index_mut(i_2).m() = self.__traits.translate(*__e.index_mut(i_2));
                    i_2 += 1;
                }
            }
            rt::object!(string, t = self.__traits.transform::<__wrap_iter<Ptr<i8>>>(__b.begin_mut(), __b.end_mut()));
            rt::object!(string, t_2 = self.__traits.transform::<__wrap_iter<Ptr<i8>>>(__e.begin_mut(), __e.end_mut()));
            rt::object!(pair<string, string>, t_3 = make_pair_2::<string, string, string, string, Ptr<string>>(t, t_2));
            self.__ranges.push_back_string(t_3);
        } else {
            if __b.size() != 1 || __e.size() != 1 || CharTraitsI8::lt(*__e.index_mut(0), *__b.index_mut(0)) {
                __throw_regex_error();
            }
            if self.__icase {
                *__b.index_mut(0).m() = self.__traits.translate_nocase(*__b.index_mut(0));
                *__e.index_mut(0).m() = self.__traits.translate_nocase(*__e.index_mut(0));
            }
            rt::object!(pair<string, string>, t = make_pair_2::<string, string, string, string, Ptr<string>>(__b, __e));
            self.__ranges.push_back_string(t);
        }
    }

    #[inline]
    pub unsafe fn __add_digraph(&self, __c1: i8, __c2: i8) {
        if self.__icase {
            self.__digraphs.push_back_move(make_pair::<i8, i8, _, _, i8, i8>(
                self.__traits.translate_nocase(__c1),
                self.__traits.translate_nocase(__c2),
            ));
        } else if self.__collate {
            self.__digraphs.push_back_move(make_pair::<i8, i8, _, _, i8, i8>(
                self.__traits.translate(__c1),
                self.__traits.translate(__c2),
            ));
        } else {
            self.__digraphs.push_back_move(make_pair::<Ptr<i8>, Ptr<i8>, _, _, i8, i8>(__c1, __c2));
        }
    }

    #[inline]
    pub unsafe fn __add_equivalence(&self, __s: Ptr<string>) { self.__equivalences.push_back_copy_3(__s); }

    #[inline]
    pub unsafe fn __add_class(&self, __mask: u16) { self.m().__mask |= __mask; }

    #[inline]
    pub unsafe fn __add_neg_class(&self, __mask: u16) { self.m().__neg_mask |= __mask; }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        let mut found = false;
        let mut consumed: u32 = 0;
        '__exit: {
            if __s.__current != __s.__last {
                consumed = consumed.wrapping_add(1);
                if self.__might_have_digraph {
                    let next = iterator::next(__s.__current, 1);
                    if next != __s.__last {
                        let mut ch2 = pair::with_t1(*__s.__current, *next);
                        if self.__icase {
                            ch2.first = self.__traits.translate_nocase(ch2.first);
                            ch2.second = self.__traits.translate_nocase(ch2.second);
                        } else if self.__collate {
                            ch2.first = self.__traits.translate(ch2.first);
                            ch2.second = self.__traits.translate(ch2.second);
                        }
                        if {
                            rt::object!(
                                string,
                                t = self.__traits.lookup_collatename::<Ptr<i8>>(ch2.first.p(), ch2.first.p().add(2))
                            );
                            !t.empty()
                        } {
                            // __ch2 is a digraph in this locale
                            consumed = consumed.wrapping_add(1);
                            for __i in 0..self.__digraphs.size() {
                                if eq_i8(ch2, *self.__digraphs.index(__i)) {
                                    found = true;
                                    break '__exit;
                                }
                            }
                            if self.__collate && !self.__ranges.empty() {
                                rt::object!(string, mut s2 = self.__traits.transform::<Ptr<i8>>(ch2.first.p(), ch2.first.p().add(2)));
                                for __i in 0..self.__ranges.size() {
                                    if le_2(
                                        cmp(self.__ranges.index(__i).first.p(), s2.p()),
                                        CmpUnspecifiedParam { _empty: 0 },
                                    ) && le_2(
                                        cmp(s2.p(), self.__ranges.index(__i).second.p()),
                                        CmpUnspecifiedParam { _empty: 0 },
                                    ) {
                                        found = true;
                                        break '__exit;
                                    }
                                }
                            }
                            if !self.__equivalences.empty() {
                                rt::object!(string, mut s2 = self.__traits.transform_primary::<Ptr<i8>>(ch2.first.p(), ch2.first.p().add(2)));
                                for __i in 0..self.__equivalences.size() {
                                    if crate::lib::string::eq(s2.p(), self.__equivalences.index(__i)) {
                                        found = true;
                                        break '__exit;
                                    }
                                }
                            }
                            if self.__traits.isctype(ch2.first, self.__mask)
                                && self.__traits.isctype(ch2.second, self.__mask)
                            {
                                found = true;
                                break '__exit;
                            }
                            if !self.__traits.isctype(ch2.first, self.__neg_mask)
                                && !self.__traits.isctype(ch2.second, self.__neg_mask)
                            {
                                found = true;
                                break '__exit;
                            }
                            break '__exit;
                        }
                    }
                }
                // test *__s.__current_ as not a digraph
                let mut ch = *__s.__current;
                if self.__icase {
                    ch = self.__traits.translate_nocase(ch);
                } else if self.__collate {
                    ch = self.__traits.translate(ch);
                }
                for __i in 0..self.__chars.size() {
                    if ch == *self.__chars.index(__i) {
                        found = true;
                        break '__exit;
                    }
                }
                // When there's at least one of __neg_chars_ and __neg_mask_, the set
                // of "__found" chars is
                //   union(complement(union(__neg_chars_, __neg_mask_)),
                //         other cases...)
                //
                // It doesn't make sense to check this when there are no __neg_chars_
                // and no __neg_mask_.
                if !(self.__neg_mask == 0 && self.__neg_chars.empty()) {
                    let in_neg_mask = self.__traits.isctype(ch, self.__neg_mask);
                    let in_neg_chars = !eq_wrap_iter(
                        find_wrap_iter(self.__neg_chars.begin(), self.__neg_chars.end(), ch),
                        self.__neg_chars.end(),
                    );
                    if !(in_neg_mask || in_neg_chars) {
                        found = true;
                        break '__exit;
                    }
                }
                if !self.__ranges.empty() {
                    let mut s2 = rt::room!(string);
                    if self.__collate {
                        self.__traits.transform(s2.p(), ch.p(), ch.p().add(1));
                    } else {
                        s2 = string::with_n(1, ch, rt::zeroed!(allocator<i8>));
                    }
                    let _s2 = rt::guard(s2.p());
                    for __i in 0..self.__ranges.size() {
                        if le_2(cmp(self.__ranges.index(__i).first.p(), s2.p()), CmpUnspecifiedParam { _empty: 0 })
                            && le_2(cmp(s2.p(), self.__ranges.index(__i).second.p()), CmpUnspecifiedParam { _empty: 0 })
                        {
                            found = true;
                            break '__exit;
                        }
                    }
                }
                if !self.__equivalences.empty() {
                    rt::object!(string, mut s2 = self.__traits.transform_primary::<Ptr<i8>>(ch.p(), ch.p().add(1)));
                    for __i in 0..self.__equivalences.size() {
                        if crate::lib::string::eq(s2.p(), self.__equivalences.index(__i)) {
                            found = true;
                            break '__exit;
                        }
                    }
                }
                if self.__traits.isctype(ch, self.__mask) {
                    found = true;
                }
            } else {
                found = self.__negate; // force reject
            }
        }
        if found != self.__negate {
            __s.m().__do = __state::ACCEPT_AND_CONSUME;
            __s.m().__current = __s.__current.offset(consumed as isize);
            __s.m().__node = self.first();
        } else {
            __s.m().__do = __state::REJECT;
            __s.m().__node = Ptr::null();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BracketExpressionVtable {
    pub destroy: unsafe fn(*mut __bracket_expression),
    pub delete: unsafe fn(*mut __bracket_expression),
    pub __exec: unsafe fn(*const __bracket_expression, *mut __state),
    pub __exec_split: unsafe fn(*const __bracket_expression, bool, *mut __state),
}

pub static BRACKET_EXPRESSION_VTABLE: rt::Const<(rt::VTable<BracketExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BracketExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
            __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct regex {
    pub __traits: regex_traits,
    pub __flags: syntax_option_type,
    pub __marked_count: u32,
    pub __loop_count: u32,
    pub __open_count: i32,
    pub __start: shared_ptr<__empty_state>,
    pub __end: Ptr<__owns_one_state>,
}

impl regex {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.__traits.construct_copy(other.__traits.p());
        self.m().__flags = other.__flags;
        self.m().__marked_count = other.__marked_count;
        self.m().__loop_count = other.__loop_count;
        self.m().__open_count = other.__open_count;
        self.m().__start = shared_ptr::new_copy(other.__start);
        self.m().__end = other.__end;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.__start.destroy();
        self.__traits.destroy();
    }

    pub const ECMA_SCRIPT: syntax_option_type = ECMA_SCRIPT;

    pub const BASIC: syntax_option_type = BASIC;

    pub const EXTENDED: syntax_option_type = EXTENDED;

    pub const AWK: syntax_option_type = AWK;

    pub const GREP: syntax_option_type = GREP;

    pub const EGREP: syntax_option_type = EGREP;

    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn construct(&self) {
        self.__traits.construct();
        self.m().__flags = ECMA_SCRIPT;
        self.m().__marked_count = 0;
        self.m().__loop_count = 0;
        self.m().__open_count = 0;
        self.m().__start = <shared_ptr<__empty_state>>::new();
        self.m().__end = Ptr::null();
    }

    #[inline]
    pub unsafe fn construct_with_c_str(&self, __p: Ptr<i8>, __f: syntax_option_type) {
        self.__traits.construct();
        self.m().__flags = __f;
        self.m().__marked_count = 0;
        self.m().__loop_count = 0;
        self.m().__open_count = 0;
        self.m().__start = <shared_ptr<__empty_state>>::new();
        self.m().__end = Ptr::null();
        self.__init(__p, __p.add(regex_traits::length(__p)));
    }

    /// const operations:
    #[inline]
    pub unsafe fn mark_count(&self) -> u32 { self.__marked_count }

    #[inline]
    pub unsafe fn flags(&self) -> syntax_option_type { self.__flags }

    #[inline]
    pub unsafe fn __loop_count(&self) -> u32 { self.__loop_count }

    #[inline]
    pub unsafe fn __use_multiline(&self) -> bool {
        __get_grammar(self.__flags) == 512 && bitand(self.__flags, 1024) != 0
    }

    #[inline]
    pub unsafe fn __push_greedy_inf_repeat(
        &self,
        __min: usize,
        __s: Ptr<__owns_one_state>,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) {
        self.__push_loop(__min, usize::MAX, __s, __mexp_begin as usize, __mexp_end as usize, true);
    }

    #[inline]
    pub unsafe fn __push_nongreedy_inf_repeat(
        &self,
        __min: usize,
        __s: Ptr<__owns_one_state>,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) {
        self.__push_loop(__min, usize::MAX, __s, __mexp_begin as usize, __mexp_end as usize, false);
    }

    pub unsafe fn __init(&self, __first: Ptr<i8>, __last: Ptr<i8>) {
        if __get_grammar(self.__flags) == 0 {
            bitor_assign(self.__flags.p(), ECMA_SCRIPT);
        }
        let temp = self.__parse(__first, __last);
        if temp != __last {
            __throw_regex_error();
        }
    }

    pub unsafe fn __parse<_ForwardIterator: Copy>(
        &self,
        mut __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> _ForwardIterator
    where
        Self: ParseEcmaExp<_ForwardIterator>
            + ParseBasicRegexp<_ForwardIterator>
            + ParseExtendedRegexp<_ForwardIterator>
            + ParseGrep<_ForwardIterator>
            + ParseEgrep<_ForwardIterator>,
    {
        {
            rt::scoped!(unique_ptr<__node, default_delete<__node>>, h = unique_ptr::<__node, default_delete<__node>>::with_ptr(rt::new_at(rt::operator_new(size_of::<__end_state>()).cast::<__end_state>(), __end_state::new()).cast()));
            self.__start.reset_with_ptr(rt::new_at(
                rt::operator_new(size_of::<__empty_state>()).cast::<__empty_state>(),
                __empty_state::new(h.get()),
            ));
            h.release();
            self.m().__end = self.__start.get().cast();
        }
        match __get_grammar(self.__flags) {
            Self::ECMA_SCRIPT => {
                __first = <Self as ParseEcmaExp<_ForwardIterator>>::__parse_ecma_exp(self, __first, __last);
            }
            Self::BASIC => {
                __first = <Self as ParseBasicRegexp<_ForwardIterator>>::__parse_basic_reg_exp(self, __first, __last);
            }
            Self::EXTENDED | Self::AWK => {
                __first =
                    <Self as ParseExtendedRegexp<_ForwardIterator>>::__parse_extended_reg_exp(self, __first, __last);
            }
            Self::GREP => {
                __first = <Self as ParseGrep<_ForwardIterator>>::__parse_grep(self, __first, __last);
            }
            Self::EGREP => {
                __first = <Self as ParseEgrep<_ForwardIterator>>::__parse_egrep(self, __first, __last);
            }
            _ => {
                __throw_regex_error();
            }
        }
        __first
    }

    pub unsafe fn __parse_basic_reg_exp(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            if *__first as u8 == b'^' {
                self.__push_l_anchor();
                __first = __first.add(1);
            }
            if __first != __last {
                __first = self.__parse_re_expression(__first, __last);
                if __first != __last {
                    let temp = next(__first, 1);
                    if temp == __last && *__first as u8 == b'$' {
                        self.__push_r_anchor();
                        __first = __first.add(1);
                    }
                }
            }
            if __first != __last {
                __throw_regex_error();
            }
        }
        __first
    }

    pub unsafe fn __parse_extended_reg_exp(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        let sa = self.__end;
        let mut temp = self.__parse_ere_branch(__first, __last);
        if temp == __first {
            __throw_regex_error();
        }
        __first = temp;
        while __first != __last && *__first as u8 == b'|' {
            let sb = self.__end;
            __first = __first.add(1);
            temp = self.__parse_ere_branch(__first, __last);
            if temp == __first {
                __throw_regex_error();
            }
            self.__push_alternation(sa, sb);
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_ere_branch(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        let mut temp = self.__parse_ere_expression(__first, __last);
        if temp == __first {
            __throw_regex_error();
        }
        loop {
            __first = temp;
            temp = self.__parse_ere_expression(__first, __last);
            if temp == __first {
                break;
            }
        }
        __first
    }

    pub unsafe fn __parse_ere_expression(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        let e = self.__end;
        let mexp_begin = self.__marked_count;
        let mut temp = self.__parse_one_char_or_coll_elem_ere(__first, __last);
        if temp == __first && temp != __last {
            match *temp as u8 {
                b'^' => {
                    self.__push_l_anchor();
                    temp = temp.add(1);
                }
                b'$' => {
                    self.__push_r_anchor();
                    temp = temp.add(1);
                }
                b'(' => {
                    self.__push_begin_marked_subexpression();
                    let temp_count = self.__marked_count;
                    self.m().__open_count = self.__open_count.wrapping_add(1);
                    temp = self.__parse_extended_reg_exp(
                        {
                            temp = temp.add(1);
                            temp
                        },
                        __last,
                    );
                    if temp == __last || *temp as u8 != b')' {
                        __throw_regex_error();
                    }
                    self.__push_end_marked_subexpression(temp_count);
                    self.m().__open_count = self.__open_count.wrapping_sub(1);
                    temp = temp.add(1);
                }
                _ => {}
            }
        }
        if temp != __first {
            temp = self.__parse_ere_dupl_symbol(
                temp,
                __last,
                e,
                mexp_begin.wrapping_add(1),
                self.__marked_count.wrapping_add(1),
            );
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_re_expression(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        loop {
            let temp = self.__parse_simple_re(__first, __last);
            if temp == __first {
                break;
            }
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_simple_re(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            let e = self.__end;
            let mexp_begin = self.__marked_count;
            let temp = self.__parse_nondupl_re(__first, __last);
            if temp != __first {
                __first = self.__parse_re_dupl_symbol(
                    temp,
                    __last,
                    e,
                    mexp_begin.wrapping_add(1),
                    self.__marked_count.wrapping_add(1),
                );
            }
        }
        __first
    }

    pub unsafe fn __parse_nondupl_re(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        let mut temp = __first;
        __first = self.__parse_one_char_or_coll_elem_re(__first, __last);
        if temp == __first {
            temp = self.__parse_back_open_paren(__first, __last);
            if temp != __first {
                self.__push_begin_marked_subexpression();
                let temp_count = self.__marked_count;
                __first = self.__parse_re_expression(temp, __last);
                temp = self.__parse_back_close_paren(__first, __last);
                if temp == __first {
                    __throw_regex_error();
                }
                self.__push_end_marked_subexpression(temp_count);
                __first = temp;
            } else {
                __first = self.__parse_backref(__first, __last);
            }
        }
        __first
    }

    pub unsafe fn __parse_one_char_or_coll_elem_re(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        let mut temp = self.__parse_ord_char(__first, __last);
        if temp == __first {
            temp = self.__parse_quoted_char(__first, __last);
            if temp == __first {
                if temp != __last && *temp as u8 == b'.' {
                    self.__push_match_any();
                    temp = temp.add(1);
                } else {
                    temp = self.__parse_bracket_expression(__first, __last);
                }
            }
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_one_char_or_coll_elem_ere(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        let mut temp = self.__parse_ord_char_ere(__first, __last);
        if temp == __first {
            temp = self.__parse_quoted_char_ere(__first, __last);
            if temp == __first {
                if temp != __last && *temp as u8 == b'.' {
                    self.__push_match_any();
                    temp = temp.add(1);
                } else {
                    temp = self.__parse_bracket_expression(__first, __last);
                }
            }
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_back_open_paren(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            let mut temp = next(__first, 1);
            if temp != __last {
                if *__first == 92 && *temp as u8 == b'(' {
                    temp = temp.add(1);
                    __first = temp;
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_back_close_paren(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            let mut temp = next(__first, 1);
            if temp != __last {
                if *__first == 92 && *temp as u8 == b')' {
                    temp = temp.add(1);
                    __first = temp;
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_back_open_brace(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            let mut temp = next(__first, 1);
            if temp != __last {
                if *__first == 92 && *temp as u8 == b'{' {
                    temp = temp.add(1);
                    __first = temp;
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_back_close_brace(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            let mut temp = next(__first, 1);
            if temp != __last {
                if *__first == 92 && *temp as u8 == b'}' {
                    temp = temp.add(1);
                    __first = temp;
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_backref(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            let mut temp = next(__first, 1);
            if temp != __last && *__first == 92 && self.__test_back_ref(*temp) {
                temp = temp.add(1);
                __first = temp;
            }
        }
        __first
    }

    pub unsafe fn __parse_ord_char(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            let temp = next(__first, 1);
            if temp == __last && *__first as u8 == b'$' {
                return __first;
            }
            // Not called inside a bracket
            if *__first as u8 == b'.' || *__first == 92 || *__first as u8 == b'[' {
                return __first;
            }
            self.__push_char(*__first);
            __first = __first.add(1);
        }
        __first
    }

    pub unsafe fn __parse_ord_char_ere(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            match *__first as u8 {
                b'^' | b'.' | b'[' | b'$' | b'(' | b'|' | b'*' | b'+' | b'?' | b'{' | b'\\' => {}
                b')' => {
                    if self.__open_count == 0 {
                        self.__push_char(*__first);
                        __first = __first.add(1);
                    }
                }
                _ => {
                    self.__push_char(*__first);
                    __first = __first.add(1);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_quoted_char(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            let mut temp = next(__first, 1);
            if temp != __last {
                if *__first == 92 {
                    match *temp as u8 {
                        b'^' | b'.' | b'*' | b'[' | b'$' | b'\\' => {
                            self.__push_char(*temp);
                            temp = temp.add(1);
                            __first = temp;
                        }
                        _ => {}
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_quoted_char_ere(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            let mut temp = next(__first, 1);
            if temp != __last {
                if *__first == 92 {
                    match *temp as u8 {
                        b'^' | b'.' | b'*' | b'[' | b'$' | b'\\' | b'(' | b')' | b'|' | b'+' | b'?' | b'{' | b'}' => {
                            self.__push_char(*temp);
                            temp = temp.add(1);
                            __first = temp;
                        }
                        _ => {
                            if __get_grammar(self.__flags) == 64 {
                                __first = self.__parse_awk_escape(
                                    {
                                        __first = __first.add(1);
                                        __first
                                    },
                                    __last,
                                    Ptr::null(),
                                );
                            } else if self.__test_back_ref(*temp) {
                                temp = temp.add(1);
                                __first = temp;
                            }
                        }
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_re_dupl_symbol(
        &self,
        mut __first: Ptr<i8>,
        __last: Ptr<i8>,
        __s: Ptr<__owns_one_state>,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) -> Ptr<i8> {
        if __first != __last {
            if *__first as u8 == b'*' {
                self.__push_greedy_inf_repeat(0, __s, __mexp_begin, __mexp_end);
                __first = __first.add(1);
            } else {
                let mut temp = self.__parse_back_open_brace(__first, __last);
                if temp != __first {
                    let mut min: i32 = 0;
                    __first = temp;
                    temp = self.__parse_dup_count(__first, __last, min.p());
                    if temp == __first {
                        __throw_regex_error();
                    }
                    __first = temp;
                    if __first == __last {
                        __throw_regex_error();
                    }
                    if *__first as u8 != b',' {
                        temp = self.__parse_back_close_brace(__first, __last);
                        if temp == __first {
                            __throw_regex_error();
                        }
                        self.__push_loop(
                            min as usize,
                            min as usize,
                            __s,
                            __mexp_begin as usize,
                            __mexp_end as usize,
                            true,
                        );
                        __first = temp;
                    } else {
                        __first = __first.add(1); // consume ','
                        let mut max: i32 = -1;
                        __first = self.__parse_dup_count(__first, __last, max.p());
                        temp = self.__parse_back_close_brace(__first, __last);
                        if temp == __first {
                            __throw_regex_error();
                        }
                        if max == -1 {
                            self.__push_greedy_inf_repeat(min as usize, __s, __mexp_begin, __mexp_end);
                        } else {
                            if max < min {
                                __throw_regex_error();
                            }
                            self.__push_loop(
                                min as usize,
                                max as usize,
                                __s,
                                __mexp_begin as usize,
                                __mexp_end as usize,
                                true,
                            );
                        }
                        __first = temp;
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_ere_dupl_symbol(
        &self,
        mut __first: Ptr<i8>,
        __last: Ptr<i8>,
        __s: Ptr<__owns_one_state>,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) -> Ptr<i8> {
        if __first != __last {
            let grammar = __get_grammar(self.__flags);
            match *__first as u8 {
                b'*' => {
                    __first = __first.add(1);
                    if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                        __first = __first.add(1);
                        self.__push_nongreedy_inf_repeat(0, __s, __mexp_begin, __mexp_end);
                    } else {
                        self.__push_greedy_inf_repeat(0, __s, __mexp_begin, __mexp_end);
                    }
                }
                b'+' => {
                    __first = __first.add(1);
                    if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                        __first = __first.add(1);
                        self.__push_nongreedy_inf_repeat(1, __s, __mexp_begin, __mexp_end);
                    } else {
                        self.__push_greedy_inf_repeat(1, __s, __mexp_begin, __mexp_end);
                    }
                }
                b'?' => {
                    __first = __first.add(1);
                    if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                        __first = __first.add(1);
                        self.__push_loop(0, 1, __s, __mexp_begin as usize, __mexp_end as usize, false);
                    } else {
                        self.__push_loop(0, 1, __s, __mexp_begin as usize, __mexp_end as usize, true);
                    }
                }
                b'{' => {
                    let mut min: i32 = 0;
                    __first = __first.add(1);
                    let mut temp = self.__parse_dup_count(__first, __last, min.p());
                    if temp == __first {
                        __throw_regex_error();
                    }
                    __first = temp;
                    if __first == __last {
                        __throw_regex_error();
                    }
                    match *__first as u8 {
                        b'}' => {
                            __first = __first.add(1);
                            if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                                __first = __first.add(1);
                                self.__push_loop(
                                    min as usize,
                                    min as usize,
                                    __s,
                                    __mexp_begin as usize,
                                    __mexp_end as usize,
                                    false,
                                );
                            } else {
                                self.__push_loop(
                                    min as usize,
                                    min as usize,
                                    __s,
                                    __mexp_begin as usize,
                                    __mexp_end as usize,
                                    true,
                                );
                            }
                        }
                        b',' => {
                            __first = __first.add(1);
                            if __first == __last {
                                __throw_regex_error();
                            }
                            if *__first as u8 == b'}' {
                                __first = __first.add(1);
                                if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                                    __first = __first.add(1);
                                    self.__push_nongreedy_inf_repeat(min as usize, __s, __mexp_begin, __mexp_end);
                                } else {
                                    self.__push_greedy_inf_repeat(min as usize, __s, __mexp_begin, __mexp_end);
                                }
                            } else {
                                let mut max: i32 = -1;
                                temp = self.__parse_dup_count(__first, __last, max.p());
                                if temp == __first {
                                    __throw_regex_error();
                                }
                                __first = temp;
                                if __first == __last || *__first as u8 != b'}' {
                                    __throw_regex_error();
                                }
                                __first = __first.add(1);
                                if max < min {
                                    __throw_regex_error();
                                }
                                if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                                    __first = __first.add(1);
                                    self.__push_loop(
                                        min as usize,
                                        max as usize,
                                        __s,
                                        __mexp_begin as usize,
                                        __mexp_end as usize,
                                        false,
                                    );
                                } else {
                                    self.__push_loop(
                                        min as usize,
                                        max as usize,
                                        __s,
                                        __mexp_begin as usize,
                                        __mexp_end as usize,
                                        true,
                                    );
                                }
                            }
                        }
                        _ => {
                            __throw_regex_error();
                        }
                    }
                }
                _ => {}
            }
        }
        __first
    }

    pub unsafe fn __parse_bracket_expression(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last && *__first as u8 == b'[' {
            __first = __first.add(1);
            if __first == __last {
                __throw_regex_error();
            }
            let mut negate = false;
            if *__first as u8 == b'^' {
                __first = __first.add(1);
                negate = true;
            }
            let ml = self.__start_matching_list(negate);
            // __ml owned by *this
            if __first == __last {
                __throw_regex_error();
            }
            if __get_grammar(self.__flags) != 512 && *__first as u8 == b']' {
                ml.__add_char(b']' as i8);
                __first = __first.add(1);
            }
            __first = self.__parse_follow_list(__first, __last, ml);
            if __first == __last {
                __throw_regex_error();
            }
            if *__first as u8 == b'-' {
                ml.__add_char(b'-' as i8);
                __first = __first.add(1);
            }
            if __first == __last || *__first as u8 != b']' {
                __throw_regex_error();
            }
            __first = __first.add(1);
        }
        __first
    }

    pub unsafe fn __parse_follow_list(
        &self,
        mut __first: Ptr<i8>,
        __last: Ptr<i8>,
        __ml: Ptr<__bracket_expression>,
    ) -> Ptr<i8> {
        if __first != __last {
            loop {
                let temp = self.__parse_expression_term(__first, __last, __ml);
                if temp == __first {
                    break;
                }
                __first = temp;
            }
        }
        __first
    }

    pub unsafe fn __parse_expression_term(
        &self,
        mut __first: Ptr<i8>,
        __last: Ptr<i8>,
        __ml: Ptr<__bracket_expression>,
    ) -> Ptr<i8> {
        if __first != __last && *__first as u8 != b']' {
            let mut temp = next(__first, 1);
            rt::scoped!(string, start_range = string::new());
            if temp != __last && *__first as u8 == b'[' {
                if *temp as u8 == b'=' {
                    temp = temp.add(1);
                    return self.__parse_equivalence_class(temp, __last, __ml);
                } else if *temp as u8 == b':' {
                    temp = temp.add(1);
                    return self.__parse_character_class(temp, __last, __ml);
                } else if *temp as u8 == b'.' {
                    temp = temp.add(1);
                    __first = self.__parse_collating_symbol(temp, __last, start_range.p());
                }
            }
            let grammar = __get_grammar(self.__flags);
            if start_range.empty() {
                if (grammar == 512 || grammar == 64) && *__first == 92 {
                    if grammar == 512 {
                        __first = self.__parse_class_escape(
                            {
                                __first = __first.add(1);
                                __first
                            },
                            __last,
                            start_range.p(),
                            __ml,
                        );
                    } else {
                        __first = self.__parse_awk_escape(
                            {
                                __first = __first.add(1);
                                __first
                            },
                            __last,
                            start_range.p(),
                        );
                    }
                } else {
                    start_range.assign_value_2(*__first);
                    __first = __first.add(1);
                }
            }
            if __first != __last && *__first as u8 != b']' {
                temp = next(__first, 1);
                if temp != __last && *__first as u8 == b'-' && *temp as u8 != b']' {
                    // parse a range
                    rt::scoped!(string, end_range = string::new());
                    __first = temp;
                    temp = temp.add(1);
                    if temp != __last && *__first as u8 == b'[' && *temp as u8 == b'.' {
                        temp = temp.add(1);
                        __first = self.__parse_collating_symbol(temp, __last, end_range.p());
                    } else if (grammar == 512 || grammar == 64) && *__first == 92 {
                        if grammar == 512 {
                            __first = self.__parse_class_escape(
                                {
                                    __first = __first.add(1);
                                    __first
                                },
                                __last,
                                end_range.p(),
                                __ml,
                            );
                        } else {
                            __first = self.__parse_awk_escape(
                                {
                                    __first = __first.add(1);
                                    __first
                                },
                                __last,
                                end_range.p(),
                            );
                        }
                    } else {
                        end_range.assign_value_2(*__first);
                        __first = __first.add(1);
                    }
                    __ml.__add_range(
                        Ptr::to(&mut rt::scoped(string::new_move(start_range.p())).0),
                        Ptr::to(&mut rt::scoped(string::new_move(end_range.p())).0),
                    );
                } else if !start_range.empty() {
                    if start_range.size() == 1 {
                        __ml.__add_char(*start_range.index_mut(0));
                    } else {
                        __ml.__add_digraph(*start_range.index_mut(0), *start_range.index_mut(1));
                    }
                }
            } else if !start_range.empty() {
                if start_range.size() == 1 {
                    __ml.__add_char(*start_range.index_mut(0));
                } else {
                    __ml.__add_digraph(*start_range.index_mut(0), *start_range.index_mut(1));
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_class_escape(
        &self,
        mut __first: Ptr<i8>,
        __last: Ptr<i8>,
        __str: Ptr<string>,
        __ml: Ptr<__bracket_expression>,
    ) -> Ptr<i8> {
        if __first == __last {
            __throw_regex_error();
        }
        match *__first as u8 {
            0 => {
                __str.assign_value_2(*__first);
                __first = __first.add(1);
                return __first;
            }
            b'b' => {
                __str.assign_value_2(8);
                __first = __first.add(1);
                return __first;
            }
            b'd' => {
                __ml.__add_class(ctype_base::DIGIT);
                __first = __first.add(1);
                return __first;
            }
            b'D' => {
                __ml.__add_neg_class(ctype_base::DIGIT);
                __first = __first.add(1);
                return __first;
            }
            b's' => {
                __ml.__add_class(ctype_base::SPACE);
                __first = __first.add(1);
                return __first;
            }
            b'S' => {
                __ml.__add_neg_class(ctype_base::SPACE);
                __first = __first.add(1);
                return __first;
            }
            b'w' => {
                __ml.__add_class(ctype_base::ALNUM);
                __ml.__add_char(b'_' as i8);
                __first = __first.add(1);
                return __first;
            }
            b'W' => {
                __ml.__add_neg_class(ctype_base::ALNUM);
                __ml.__add_neg_char(b'_' as i8);
                __first = __first.add(1);
                return __first;
            }
            _ => {}
        }
        __first = self.__parse_character_escape(__first, __last, __str);
        __first
    }

    pub unsafe fn __parse_awk_escape(&self, mut __first: Ptr<i8>, __last: Ptr<i8>, __str: Ptr<string>) -> Ptr<i8> {
        if __first == __last {
            __throw_regex_error();
        }
        match *__first as u8 {
            b'\\' | b'"' | b'/' => {
                if !__str.is_null() {
                    __str.assign_value_2(*__first);
                } else {
                    self.__push_char(*__first);
                }
                __first = __first.add(1);
                return __first;
            }
            b'a' => {
                if !__str.is_null() {
                    __str.assign_value_2(7);
                } else {
                    self.__push_char(7);
                }
                __first = __first.add(1);
                return __first;
            }
            b'b' => {
                if !__str.is_null() {
                    __str.assign_value_2(8);
                } else {
                    self.__push_char(8);
                }
                __first = __first.add(1);
                return __first;
            }
            b'f' => {
                if !__str.is_null() {
                    __str.assign_value_2(0xC);
                } else {
                    self.__push_char(0xC);
                }
                __first = __first.add(1);
                return __first;
            }
            b'n' => {
                if !__str.is_null() {
                    __str.assign_value_2(0xA);
                } else {
                    self.__push_char(0xA);
                }
                __first = __first.add(1);
                return __first;
            }
            b'r' => {
                if !__str.is_null() {
                    __str.assign_value_2(0xD);
                } else {
                    self.__push_char(0xD);
                }
                __first = __first.add(1);
                return __first;
            }
            b't' => {
                if !__str.is_null() {
                    __str.assign_value_2(9);
                } else {
                    self.__push_char(9);
                }
                __first = __first.add(1);
                return __first;
            }
            b'v' => {
                if !__str.is_null() {
                    __str.assign_value_2(0xB);
                } else {
                    self.__push_char(0xB);
                }
                __first = __first.add(1);
                return __first;
            }
            _ => {}
        }
        if b'0' as i8 <= *__first && *__first <= b'7' as i8 {
            let mut val = (*__first as u32).wrapping_sub(b'0' as u32);
            __first = __first.add(1);
            if __first != __last && (b'0' as i8 <= *__first && *__first <= b'7' as i8) {
                val = 8u32.wrapping_mul(val).wrapping_add(*__first as u32).wrapping_sub(b'0' as u32);
                __first = __first.add(1);
                if __first != __last && (b'0' as i8 <= *__first && *__first <= b'7' as i8) {
                    val = 8u32.wrapping_mul(val).wrapping_add(*__first as u32).wrapping_sub(b'0' as u32);
                    __first = __first.add(1);
                }
            }
            if !__str.is_null() {
                __str.assign_value_2(val as i8);
            } else {
                self.__push_char(val as i8);
            }
        } else {
            __throw_regex_error();
        }
        __first
    }

    pub unsafe fn __parse_equivalence_class(
        &self,
        mut __first: Ptr<i8>,
        __last: Ptr<i8>,
        __ml: Ptr<__bracket_expression>,
    ) -> Ptr<i8> {
        // Found [=
        //   This means =] must exist
        let mut equal_close: [i8; 2] = [b'=' as i8, b']' as i8];
        let temp = search::<_, Ptr<i8>>(__first, __last, equal_close.p().cast(), equal_close.p().cast::<i8>().add(2));
        if temp == __last {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [= ... =]
        rt::object!(string, mut collate_name = self.__traits.lookup_collatename_str(__first, temp));
        if collate_name.empty() {
            __throw_regex_error();
        }
        rt::object!(string, mut equiv_name = self.__traits.transform_primary::<__wrap_iter<Ptr<i8>>>(collate_name.begin_mut(), collate_name.end_mut()));
        if !equiv_name.empty() {
            __ml.__add_equivalence(equiv_name.p());
        } else {
            match collate_name.size() {
                1 => {
                    __ml.__add_char(*collate_name.index_mut(0));
                }
                2 => {
                    __ml.__add_digraph(*collate_name.index_mut(0), *collate_name.index_mut(1));
                }
                _ => {
                    __throw_regex_error();
                }
            }
        }
        __first = next(temp, 2);
        __first
    }

    pub unsafe fn __parse_character_class(
        &self,
        mut __first: Ptr<i8>,
        __last: Ptr<i8>,
        __ml: Ptr<__bracket_expression>,
    ) -> Ptr<i8> {
        // Found [:
        //   This means :] must exist
        let mut colon_close: [i8; 2] = [b':' as i8, b']' as i8];
        let temp = search::<_, Ptr<i8>>(__first, __last, colon_close.p().cast(), colon_close.p().cast::<i8>().add(2));
        if temp == __last {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [: ... :]
        let class_type = self.__traits.lookup_classname(__first, temp, bitand(self.__flags, 1) != 0);
        if class_type == 0 {
            __throw_regex_error();
        }
        __ml.__add_class(class_type);
        __first = next(temp, 2);
        __first
    }

    pub unsafe fn __parse_collating_symbol(
        &self,
        mut __first: Ptr<i8>,
        __last: Ptr<i8>,
        __col_sym: Ptr<string>,
    ) -> Ptr<i8> {
        // Found [.
        //   This means .] must exist
        let mut dot_close: [i8; 2] = [b'.' as i8, b']' as i8];
        let temp = search::<_, Ptr<i8>>(__first, __last, dot_close.p().cast(), dot_close.p().cast::<i8>().add(2));
        if temp == __last {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [. ... .]
        {
            rt::object!(string, t = self.__traits.lookup_collatename_str(__first, temp));
            __col_sym.assign_move(t);
        }
        match __col_sym.size() {
            1 | 2 => {}
            _ => {
                __throw_regex_error();
            }
        }
        __first = next(temp, 2);
        __first
    }

    pub unsafe fn __parse_dup_count(&self, mut __first: Ptr<i8>, __last: Ptr<i8>, __c: Ptr<i32>) -> Ptr<i8> {
        if __first != __last {
            let mut val = self.__traits.value(*__first, 10);
            if val != -1 {
                *__c.m() = val;
                __first = __first.add(1);
                while __first != __last && {
                    val = self.__traits.value(*__first, 10);
                    val
                } != -1
                {
                    if *__c >= i32::MAX / 10 {
                        __throw_regex_error();
                    }
                    *__c.m() = (*__c).wrapping_mul(10);
                    *__c.m() = (*__c).wrapping_add(val);
                    __first = __first.add(1);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_ecma_exp(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        let sa = self.__end;
        let mut temp = self.__parse_alternative(__first, __last);
        if temp == __first {
            self.__push_empty();
        }
        __first = temp;
        while __first != __last && *__first as u8 == b'|' {
            let sb = self.__end;
            __first = __first.add(1);
            temp = self.__parse_alternative(__first, __last);
            if temp == __first {
                self.__push_empty();
            }
            self.__push_alternation(sa, sb);
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_alternative(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        loop {
            let temp = self.__parse_term(__first, __last);
            if temp == __first {
                break;
            }
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_term(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        let mut temp = self.__parse_assertion(__first, __last);
        if temp == __first {
            let e = self.__end;
            let mexp_begin = self.__marked_count;
            temp = self.__parse_atom(__first, __last);
            if temp != __first {
                __first = self.__parse_ere_dupl_symbol(
                    temp,
                    __last,
                    e,
                    mexp_begin.wrapping_add(1),
                    self.__marked_count.wrapping_add(1),
                );
            }
        } else {
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_assertion(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            match *__first as u8 {
                b'^' => {
                    self.__push_l_anchor();
                    __first = __first.add(1);
                }
                b'$' => {
                    self.__push_r_anchor();
                    __first = __first.add(1);
                }
                b'\\' => {
                    let mut temp = next(__first, 1);
                    if temp != __last {
                        if *temp as u8 == b'b' {
                            self.__push_word_boundary(false);
                            temp = temp.add(1);
                            __first = temp;
                        } else if *temp as u8 == b'B' {
                            self.__push_word_boundary(true);
                            temp = temp.add(1);
                            __first = temp;
                        }
                    }
                }
                b'(' => {
                    let mut temp = next(__first, 1);
                    if temp != __last && *temp as u8 == b'?' {
                        temp = temp.add(1);
                        if temp != __last {
                            match *temp as u8 {
                                b'=' => {
                                    rt::object!(exp = Self::construct());
                                    exp.m().__flags = self.__flags;
                                    temp = exp.__parse::<Ptr<i8>>(
                                        {
                                            temp = temp.add(1);
                                            temp
                                        },
                                        __last,
                                    );
                                    let mexp = exp.__marked_count;
                                    self.__push_lookahead(exp, false, self.__marked_count);
                                    self.m().__marked_count = self.__marked_count.wrapping_add(mexp);
                                    if temp == __last || *temp as u8 != b')' {
                                        __throw_regex_error();
                                    }
                                    temp = temp.add(1);
                                    __first = temp;
                                }
                                b'!' => {
                                    rt::object!(exp = Self::construct());
                                    exp.m().__flags = self.__flags;
                                    temp = exp.__parse::<Ptr<i8>>(
                                        {
                                            temp = temp.add(1);
                                            temp
                                        },
                                        __last,
                                    );
                                    let mexp = exp.__marked_count;
                                    self.__push_lookahead(exp, true, self.__marked_count);
                                    self.m().__marked_count = self.__marked_count.wrapping_add(mexp);
                                    if temp == __last || *temp as u8 != b')' {
                                        __throw_regex_error();
                                    }
                                    temp = temp.add(1);
                                    __first = temp;
                                }
                                _ => {}
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        __first
    }

    pub unsafe fn __parse_atom(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            match *__first as u8 {
                b'.' => {
                    self.__push_match_any_but_newline();
                    __first = __first.add(1);
                }
                b'\\' => {
                    __first = self.__parse_atom_escape(__first, __last);
                }
                b'[' => {
                    __first = self.__parse_bracket_expression(__first, __last);
                }
                b'(' => {
                    __first = __first.add(1);
                    if __first == __last {
                        __throw_regex_error();
                    }
                    let mut temp = next(__first, 1);
                    if temp != __last && *__first as u8 == b'?' && *temp as u8 == b':' {
                        self.m().__open_count = self.__open_count.wrapping_add(1);
                        temp = temp.add(1);
                        __first = self.__parse_ecma_exp(temp, __last);
                        if __first == __last || *__first as u8 != b')' {
                            __throw_regex_error();
                        }
                        self.m().__open_count = self.__open_count.wrapping_sub(1);
                        __first = __first.add(1);
                    } else {
                        self.__push_begin_marked_subexpression();
                        let temp_count = self.__marked_count;
                        self.m().__open_count = self.__open_count.wrapping_add(1);
                        __first = self.__parse_ecma_exp(__first, __last);
                        if __first == __last || *__first as u8 != b')' {
                            __throw_regex_error();
                        }
                        self.__push_end_marked_subexpression(temp_count);
                        self.m().__open_count = self.__open_count.wrapping_sub(1);
                        __first = __first.add(1);
                    }
                }
                b'*' | b'+' | b'?' | b'{' => {
                    __throw_regex_error();
                }
                _ => {
                    __first = self.__parse_pattern_character(__first, __last);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_atom_escape(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last && *__first == 92 {
            let t1 = next(__first, 1);
            if t1 == __last {
                __throw_regex_error();
            }
            let mut t2 = self.__parse_decimal_escape(t1, __last);
            if t2 != t1 {
                __first = t2;
            } else {
                t2 = self.__parse_character_class_escape(t1, __last);
                if t2 != t1 {
                    __first = t2;
                } else {
                    t2 = self.__parse_character_escape(t1, __last, Ptr::null());
                    if t2 != t1 {
                        __first = t2;
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_decimal_escape(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            if *__first as u8 == b'0' {
                self.__push_char(0);
                __first = __first.add(1);
            } else if b'1' as i8 <= *__first && *__first <= b'9' as i8 {
                let mut v = (*__first as u32).wrapping_sub(b'0' as u32);
                __first = __first.add(1);
                while __first != __last && b'0' as i8 <= *__first && *__first <= b'9' as i8 {
                    if v >= u32::MAX / 10 {
                        __throw_regex_error();
                    }
                    v = 10u32.wrapping_mul(v).wrapping_add(*__first as u32).wrapping_sub(b'0' as u32);
                    __first = __first.add(1);
                }
                if v == 0 || v > self.mark_count() {
                    __throw_regex_error();
                }
                self.__push_back_ref(v as i32);
            }
        }
        __first
    }

    pub unsafe fn __parse_character_class_escape(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            let mut ml = Ptr::<__bracket_expression>::null();
            match *__first as u8 {
                b'd' => {
                    ml = self.__start_matching_list(false);
                    ml.__add_class(ctype_base::DIGIT);
                    __first = __first.add(1);
                }
                b'D' => {
                    ml = self.__start_matching_list(true);
                    ml.__add_class(ctype_base::DIGIT);
                    __first = __first.add(1);
                }
                b's' => {
                    ml = self.__start_matching_list(false);
                    ml.__add_class(ctype_base::SPACE);
                    __first = __first.add(1);
                }
                b'S' => {
                    ml = self.__start_matching_list(true);
                    ml.__add_class(ctype_base::SPACE);
                    __first = __first.add(1);
                }
                b'w' => {
                    ml = self.__start_matching_list(false);
                    ml.__add_class(ctype_base::ALNUM);
                    ml.__add_char(b'_' as i8);
                    __first = __first.add(1);
                }
                b'W' => {
                    ml = self.__start_matching_list(true);
                    ml.__add_class(ctype_base::ALNUM);
                    ml.__add_char(b'_' as i8);
                    __first = __first.add(1);
                }
                _ => {}
            }
        }
        __first
    }

    pub unsafe fn __parse_character_escape(
        &self,
        mut __first: Ptr<i8>,
        __last: Ptr<i8>,
        __str: Ptr<string>,
    ) -> Ptr<i8> {
        if __first != __last {
            let mut t = Ptr::<i8>::null();
            let mut sum: u32 = 0;
            let mut hd: i32 = 0;
            let on = *__first as u8;
            match on {
                b'f' => {
                    if !__str.is_null() {
                        __str.assign_value_2(0xC);
                    } else {
                        self.__push_char(0xC);
                    }
                    __first = __first.add(1);
                }
                b'n' => {
                    if !__str.is_null() {
                        __str.assign_value_2(0xA);
                    } else {
                        self.__push_char(0xA);
                    }
                    __first = __first.add(1);
                }
                b'r' => {
                    if !__str.is_null() {
                        __str.assign_value_2(0xD);
                    } else {
                        self.__push_char(0xD);
                    }
                    __first = __first.add(1);
                }
                b't' => {
                    if !__str.is_null() {
                        __str.assign_value_2(9);
                    } else {
                        self.__push_char(9);
                    }
                    __first = __first.add(1);
                }
                b'v' => {
                    if !__str.is_null() {
                        __str.assign_value_2(0xB);
                    } else {
                        self.__push_char(0xB);
                    }
                    __first = __first.add(1);
                }
                b'c' => {
                    t = next(__first, 1);
                    if t != __last {
                        if (b'A' as i8 <= *t && *t <= b'Z' as i8) || (b'a' as i8 <= *t && *t <= b'z' as i8) {
                            if !__str.is_null() {
                                __str.assign_value_2((*t as i32 % 32) as i8);
                            } else {
                                self.__push_char((*t as i32 % 32) as i8);
                            }
                            t = t.add(1);
                            __first = t;
                        } else {
                            __throw_regex_error();
                        }
                    } else {
                        __throw_regex_error();
                    }
                }
                b'u' | b'x' => {
                    if on == b'u' {
                        __first = __first.add(1);
                        if __first == __last {
                            __throw_regex_error();
                        }
                        hd = self.__traits.value(*__first, 16);
                        if hd == -1 {
                            __throw_regex_error();
                        }
                        sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                        __first = __first.add(1);
                        if __first == __last {
                            __throw_regex_error();
                        }
                        hd = self.__traits.value(*__first, 16);
                        if hd == -1 {
                            __throw_regex_error();
                        }
                        sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    }
                    __first = __first.add(1);
                    if __first == __last {
                        __throw_regex_error();
                    }
                    hd = self.__traits.value(*__first, 16);
                    if hd == -1 {
                        __throw_regex_error();
                    }
                    sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    __first = __first.add(1);
                    if __first == __last {
                        __throw_regex_error();
                    }
                    hd = self.__traits.value(*__first, 16);
                    if hd == -1 {
                        __throw_regex_error();
                    }
                    sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    if !__str.is_null() {
                        __str.assign_value_2(sum as i8);
                    } else {
                        self.__push_char(sum as i8);
                    }
                    __first = __first.add(1);
                }
                b'0' => {
                    if !__str.is_null() {
                        __str.assign_value_2(0);
                    } else {
                        self.__push_char(0);
                    }
                    __first = __first.add(1);
                }
                _ => {
                    if !self.__traits.isctype(*__first, ctype_base::ALNUM) {
                        if !__str.is_null() {
                            __str.assign_value_2(*__first);
                        } else {
                            self.__push_char(*__first);
                        }
                        __first = __first.add(1);
                    } else {
                        __throw_regex_error();
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_pattern_character(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        if __first != __last {
            match *__first as u8 {
                b'^' | b'$' | b'\\' | b'.' | b'*' | b'+' | b'?' | b'(' | b')' | b'[' | b']' | b'{' | b'}' | b'|' => {}
                _ => {
                    self.__push_char(*__first);
                    __first = __first.add(1);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_grep(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        let sa = self.__end;
        let mut t1 = find(__first, __last, b'\n' as i8);
        if t1 != __first {
            self.__parse_basic_reg_exp(__first, t1);
        } else {
            self.__push_empty();
        }
        __first = t1;
        if __first != __last {
            __first = __first.add(1);
        }
        while __first != __last {
            t1 = find(__first, __last, b'\n' as i8);
            let sb = self.__end;
            if t1 != __first {
                self.__parse_basic_reg_exp(__first, t1);
            } else {
                self.__push_empty();
            }
            self.__push_alternation(sa, sb);
            __first = t1;
            if __first != __last {
                __first = __first.add(1);
            }
        }
        __first
    }

    pub unsafe fn __parse_egrep(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> {
        let sa = self.__end;
        let mut t1 = find(__first, __last, b'\n' as i8);
        if t1 != __first {
            self.__parse_extended_reg_exp(__first, t1);
        } else {
            self.__push_empty();
        }
        __first = t1;
        if __first != __last {
            __first = __first.add(1);
        }
        while __first != __last {
            t1 = find(__first, __last, b'\n' as i8);
            let sb = self.__end;
            if t1 != __first {
                self.__parse_extended_reg_exp(__first, t1);
            } else {
                self.__push_empty();
            }
            self.__push_alternation(sa, sb);
            __first = t1;
            if __first != __last {
                __first = __first.add(1);
            }
        }
        __first
    }

    pub unsafe fn __test_back_ref(&self, __c: i8) -> bool {
        let val = self.__traits.value(__c, 10) as u32;
        if val >= 1 && val <= 9 {
            if val > self.mark_count() {
                __throw_regex_error();
            }
            self.__push_back_ref(val as i32);
            return true;
        }
        false
    }

    pub unsafe fn __push_loop(
        &self,
        __min: usize,
        __max: usize,
        __s: Ptr<__owns_one_state>,
        __mexp_begin: usize,
        __mexp_end: usize,
        __greedy: bool,
    ) {
        rt::scoped!(unique_ptr<__empty_state, default_delete<__empty_state>>, e1 = unique_ptr::<__empty_state, default_delete<__empty_state>>::with_ptr(rt::new_at(rt::operator_new(size_of::<__empty_state>()).cast::<__empty_state>(), __empty_state::new(*self.__end.first_mut()))));
        *self.__end.first_mut().m() = Ptr::null();
        rt::scoped!(unique_ptr<__loop, default_delete<__loop>>, e2 = unique_ptr::<__loop, default_delete<__loop>>::with_ptr(rt::new_at(rt::operator_new(size_of::<__loop>()).cast::<__loop>(), __loop::new(self.__loop_count, *__s.first_mut(), e1.get().cast(), __mexp_begin as u32, __mexp_end as u32, __greedy, __min, __max))));
        *__s.first_mut().m() = Ptr::null();
        e1.release();
        *self.__end.first_mut().m() = rt::new_at(
            rt::operator_new(size_of::<__repeat_one_loop>()).cast::<__repeat_one_loop>(),
            __repeat_one_loop::new(e2.get().base.base.base.base.p()),
        )
        .base
        .base
        .p();
        self.m().__end = *e2.second_mut();
        *__s.first_mut().m() = e2.release().base.base.base.base.p();
        self.m().__loop_count = self.__loop_count.wrapping_add(1);
    }

    pub unsafe fn __push_char(&self, __c: i8) {
        if bitand(self.flags(), 1) != 0 {
            let p = rt::operator_new(size_of::<__match_char_icase>()).cast::<__match_char_icase>();
            p.construct(self.__traits.p(), __c, *self.__end.first_mut());
            *self.__end.first_mut().m() = p.base.base.base.p();
        } else if bitand(self.flags(), 8) != 0 {
            let p = rt::operator_new(size_of::<__match_char_collate>()).cast::<__match_char_collate>();
            p.construct(self.__traits.p(), __c, *self.__end.first_mut());
            *self.__end.first_mut().m() = p.base.base.base.p();
        } else {
            *self.__end.first_mut().m() = rt::new_at(
                rt::operator_new(size_of::<__match_char>()).cast::<__match_char>(),
                __match_char::new(__c, *self.__end.first_mut()),
            )
            .base
            .base
            .base
            .p();
        }
        self.m().__end = (*self.__end.first_mut()).cast();
    }

    pub unsafe fn __push_begin_marked_subexpression(&self) {
        if bitand(self.__flags, 2) == 0 {
            *self.__end.first_mut().m() = rt::new_at(
                rt::operator_new(size_of::<__begin_marked_subexpression>()).cast::<__begin_marked_subexpression>(),
                __begin_marked_subexpression::new(
                    {
                        self.m().__marked_count = self.__marked_count.wrapping_add(1);
                        self.__marked_count
                    },
                    *self.__end.first_mut(),
                ),
            )
            .base
            .base
            .base
            .p();
            self.m().__end = (*self.__end.first_mut()).cast();
        }
    }

    pub unsafe fn __push_end_marked_subexpression(&self, __sub: u32) {
        if bitand(self.__flags, 2) == 0 {
            *self.__end.first_mut().m() = rt::new_at(
                rt::operator_new(size_of::<__end_marked_subexpression>()).cast::<__end_marked_subexpression>(),
                __end_marked_subexpression::new(__sub, *self.__end.first_mut()),
            )
            .base
            .base
            .base
            .p();
            self.m().__end = (*self.__end.first_mut()).cast();
        }
    }

    pub unsafe fn __push_l_anchor(&self) {
        *self.__end.first_mut().m() = rt::new_at(
            rt::operator_new(size_of::<__l_anchor_multiline>()).cast::<__l_anchor_multiline>(),
            __l_anchor_multiline::new(self.__use_multiline(), *self.__end.first_mut()),
        )
        .base
        .base
        .base
        .p();
        self.m().__end = (*self.__end.first_mut()).cast();
    }

    pub unsafe fn __push_r_anchor(&self) {
        *self.__end.first_mut().m() = rt::new_at(
            rt::operator_new(size_of::<__r_anchor_multiline>()).cast::<__r_anchor_multiline>(),
            __r_anchor_multiline::new(self.__use_multiline(), *self.__end.first_mut()),
        )
        .base
        .base
        .base
        .p();
        self.m().__end = (*self.__end.first_mut()).cast();
    }

    pub unsafe fn __push_match_any(&self) {
        *self.__end.first_mut().m() = rt::new_at(
            rt::operator_new(size_of::<__match_any>()).cast::<__match_any>(),
            __match_any::new(*self.__end.first_mut()),
        )
        .base
        .base
        .base
        .p();
        self.m().__end = (*self.__end.first_mut()).cast();
    }

    pub unsafe fn __push_match_any_but_newline(&self) {
        *self.__end.first_mut().m() = rt::new_at(
            rt::operator_new(size_of::<__match_any_but_newline>()).cast::<__match_any_but_newline>(),
            __match_any_but_newline::new(*self.__end.first_mut()),
        )
        .base
        .base
        .base
        .p();
        self.m().__end = (*self.__end.first_mut()).cast();
    }

    pub unsafe fn __push_empty(&self) {
        *self.__end.first_mut().m() = rt::new_at(
            rt::operator_new(size_of::<__empty_state>()).cast::<__empty_state>(),
            __empty_state::new(*self.__end.first_mut()),
        )
        .base
        .base
        .base
        .p();
        self.m().__end = (*self.__end.first_mut()).cast();
    }

    pub unsafe fn __push_word_boundary(&self, __invert: bool) {
        let p = rt::operator_new(size_of::<__word_boundary>()).cast::<__word_boundary>();
        p.construct(self.__traits.p(), __invert, *self.__end.first_mut());
        *self.__end.first_mut().m() = p.base.base.base.p();
        self.m().__end = (*self.__end.first_mut()).cast();
    }

    pub unsafe fn __push_back_ref(&self, __i: i32) {
        if bitand(self.flags(), 1) != 0 {
            let p = rt::operator_new(size_of::<__back_ref_icase>()).cast::<__back_ref_icase>();
            p.construct(self.__traits.p(), __i as u32, *self.__end.first_mut());
            *self.__end.first_mut().m() = p.base.base.base.p();
        } else if bitand(self.flags(), 8) != 0 {
            let p = rt::operator_new(size_of::<__back_ref_collate>()).cast::<__back_ref_collate>();
            p.construct(self.__traits.p(), __i as u32, *self.__end.first_mut());
            *self.__end.first_mut().m() = p.base.base.base.p();
        } else {
            *self.__end.first_mut().m() = rt::new_at(
                rt::operator_new(size_of::<__back_ref>()).cast::<__back_ref>(),
                __back_ref::new(__i as u32, *self.__end.first_mut()),
            )
            .base
            .base
            .base
            .p();
        }
        self.m().__end = (*self.__end.first_mut()).cast();
    }

    pub unsafe fn __push_alternation(&self, __sa: Ptr<__owns_one_state>, __ea: Ptr<__owns_one_state>) {
        *__sa.first_mut().m() = rt::new_at(
            rt::operator_new(size_of::<__alternate>()).cast::<__alternate>(),
            __alternate::new((*__sa.first_mut()).cast(), (*__ea.first_mut()).cast()),
        )
        .base
        .base
        .base
        .base
        .p();
        *__ea.first_mut().m() = Ptr::null();
        *__ea.first_mut().m() = rt::new_at(
            rt::operator_new(size_of::<__empty_state>()).cast::<__empty_state>(),
            __empty_state::new(*self.__end.first_mut()),
        )
        .base
        .base
        .base
        .p();
        *self.__end.first_mut().m() = Ptr::null();
        *self.__end.first_mut().m() = rt::new_at(
            rt::operator_new(size_of::<__empty_non_own_state>()).cast::<__empty_non_own_state>(),
            __empty_non_own_state::new(*__ea.first_mut()),
        )
        .base
        .base
        .p();
        self.m().__end = (*__ea.first_mut()).cast();
    }

    pub unsafe fn __start_matching_list(&self, __negate: bool) -> Ptr<__bracket_expression> {
        let r = rt::operator_new(size_of::<__bracket_expression>()).cast::<__bracket_expression>();
        r.construct(
            self.__traits.p(),
            *self.__end.first_mut(),
            __negate,
            bitand(self.__flags, 1) != 0,
            bitand(self.__flags, 8) != 0,
        );
        *self.__end.first_mut().m() = r.cast();
        self.m().__end = r.cast();
        r
    }

    pub unsafe fn __push_lookahead(&self, __exp: Ptr<Self>, __invert: bool, __mexp: u32) {
        let p = rt::operator_new(size_of::<__lookahead>()).cast::<__lookahead>();
        p.construct(__exp, __invert, *self.__end.first_mut(), __mexp);
        *self.__end.first_mut().m() = p.cast();
        self.m().__end = (*self.__end.first_mut()).cast();
    }

    pub unsafe fn __match_at_start_ecma(
        &self,
        __first: Ptr<i8>,
        __last: Ptr<i8>,
        __m: Ptr<cmatch>,
        __flags: match_flag_type,
        __at_first: bool,
    ) -> bool {
        rt::scoped!(vector<__state, allocator<__state>>, states = vector::<__state, allocator<__state>>::new());
        let st = self.__start.get().cast::<__node>();
        if !st.is_null() {
            let mut unmatched = csub_match::new();
            unmatched.first = __last;
            unmatched.second = __last;
            unmatched.matched = false;
            states.push_back_move_2(Ptr::to(&mut rt::scoped(__state::new()).0));
            states.back_mut().m().__do = 0;
            states.back_mut().m().__first = __first;
            states.back_mut().m().__current = __first;
            states.back_mut().m().__last = __last;
            states.back_mut().__sub_matches.resize_with_value_csub_match(self.mark_count() as usize, unmatched.p());
            states.back_mut().__loop_data.resize(self.__loop_count() as usize);
            states.back_mut().m().__node = st;
            states.back_mut().m().__flags = __flags;
            states.back_mut().m().__at_first = __at_first;
            let mut counter: i32 = 0;
            let length = rt::ptr_diff(__last, __first) as i32;
            loop {
                counter = counter.wrapping_add(1);
                if counter % 4096 == 0 && counter / 4096 >= length {
                    __throw_regex_error();
                }
                let s = states.back_mut();
                if !s.__node.is_null() {
                    s.__node.dyn___exec(s);
                }
                match s.__do {
                    __state::END_STATE => 'switch: {
                        if bitand_match_flag_type(__flags, MATCH_NOT_NULL) != 0 && s.__current == __first {
                            states.pop_back_2();
                            break 'switch;
                        }
                        if bitand_match_flag_type(__flags, FULL_MATCH) != 0 && s.__current != __last {
                            states.pop_back_2();
                            break 'switch;
                        }
                        __m.__matches.index_mut(0).m().first = __first;
                        __m.__matches.index_mut(0).m().second = next(__first, rt::ptr_diff(s.__current, __first));
                        __m.__matches.index_mut(0).m().matched = true;
                        let mut i: u32 = 0;
                        while (i as usize) < s.__sub_matches.size() {
                            __m.__matches
                                .index_mut(i.wrapping_add(1) as usize)
                                .assign(s.__sub_matches.index_mut(i as usize));
                            i = i.wrapping_add(1);
                        }
                        return true;
                    }
                    __state::ACCEPT_AND_CONSUME | __state::REPEAT | __state::ACCEPT_BUT_NOT_CONSUME => {}
                    __state::SPLIT => {
                        rt::scoped!(__state, snext = __state::new_copy(s));
                        s.__node.dyn___exec_split(true, s);
                        snext.__node.dyn___exec_split(false, snext.p());
                        states.push_back_move_2(snext.p());
                    }
                    __state::REJECT => {
                        states.pop_back_2();
                    }
                    _ => {
                        __throw_regex_error();
                    }
                }
                if states.empty() {
                    break;
                }
            }
        }
        false
    }

    pub unsafe fn __match_at_start_posix_nosubs(
        &self,
        __first: Ptr<i8>,
        __last: Ptr<i8>,
        __m: Ptr<cmatch>,
        __flags: match_flag_type,
        __at_first: bool,
    ) -> bool {
        rt::scoped!(deque<__state>, states = deque::<__state>::new());
        let mut highest_j: isize = 0;
        let np = distance(__first, __last);
        let st = self.__start.get().cast::<__node>();
        if !st.is_null() {
            states.push_back::<5>(Ptr::to(&mut rt::scoped(__state::new()).0));
            states.back_mut::<5>().m().__do = 0;
            states.back_mut::<5>().m().__first = __first;
            states.back_mut::<5>().m().__current = __first;
            states.back_mut::<5>().m().__last = __last;
            states.back_mut::<5>().__loop_data.resize(self.__loop_count() as usize);
            states.back_mut::<5>().m().__node = st;
            states.back_mut::<5>().m().__flags = __flags;
            states.back_mut::<5>().m().__at_first = __at_first;
            let mut matched = false;
            let mut counter: i32 = 0;
            let length = rt::ptr_diff(__last, __first) as i32;
            loop {
                counter = counter.wrapping_add(1);
                if counter % 4096 == 0 && counter / 4096 >= length {
                    __throw_regex_error();
                }
                let s = states.back_mut::<5>();
                if !s.__node.is_null() {
                    s.__node.dyn___exec(s);
                }
                match s.__do {
                    __state::END_STATE => 'switch: {
                        if bitand_match_flag_type(__flags, MATCH_NOT_NULL) != 0 && s.__current == __first {
                            states.pop_back_i8();
                            break 'switch;
                        }
                        if bitand_match_flag_type(__flags, FULL_MATCH) != 0 && s.__current != __last {
                            states.pop_back_i8();
                            break 'switch;
                        }
                        if !matched || highest_j < rt::ptr_diff(s.__current, s.__first) {
                            highest_j = rt::ptr_diff(s.__current, s.__first);
                        }
                        matched = true;
                        if highest_j == np {
                            states.clear::<5, 5>();
                        } else {
                            states.pop_back_i8();
                        }
                    }
                    __state::CONSUME_INPUT => {}
                    __state::ACCEPT_AND_CONSUME => {
                        states.push_front(s);
                        states.pop_back_i8();
                    }
                    __state::REPEAT | __state::ACCEPT_BUT_NOT_CONSUME => {}
                    __state::SPLIT => {
                        rt::scoped!(__state, snext = __state::new_copy(s));
                        s.__node.dyn___exec_split(true, s);
                        snext.__node.dyn___exec_split(false, snext.p());
                        states.push_back::<5>(snext.p());
                    }
                    __state::REJECT => {
                        states.pop_back_i8();
                    }
                    _ => {
                        __throw_regex_error();
                    }
                }
                if states.empty() {
                    break;
                }
            }
            if matched {
                __m.__matches.index_mut(0).m().first = __first;
                __m.__matches.index_mut(0).m().second = next(__first, highest_j);
                __m.__matches.index_mut(0).m().matched = true;
                return true;
            }
        }
        false
    }

    pub unsafe fn __match_at_start_posix_subs(
        &self,
        __first: Ptr<i8>,
        __last: Ptr<i8>,
        __m: Ptr<cmatch>,
        __flags: match_flag_type,
        __at_first: bool,
    ) -> bool {
        rt::scoped!(vector<__state, allocator<__state>>, states = vector::<__state, allocator<__state>>::new());
        rt::scoped!(__state, best_state = __state::new());
        let mut highest_j: isize = 0;
        let np = distance(__first, __last);
        let st = self.__start.get().cast::<__node>();
        if !st.is_null() {
            let mut unmatched = csub_match::new();
            unmatched.first = __last;
            unmatched.second = __last;
            unmatched.matched = false;
            states.push_back_move_2(Ptr::to(&mut rt::scoped(__state::new()).0));
            states.back_mut().m().__do = 0;
            states.back_mut().m().__first = __first;
            states.back_mut().m().__current = __first;
            states.back_mut().m().__last = __last;
            states.back_mut().__sub_matches.resize_with_value_csub_match(self.mark_count() as usize, unmatched.p());
            states.back_mut().__loop_data.resize(self.__loop_count() as usize);
            states.back_mut().m().__node = st;
            states.back_mut().m().__flags = __flags;
            states.back_mut().m().__at_first = __at_first;
            let mut matched = false;
            let mut counter: i32 = 0;
            let length = rt::ptr_diff(__last, __first) as i32;
            loop {
                counter = counter.wrapping_add(1);
                if counter % 4096 == 0 && counter / 4096 >= length {
                    __throw_regex_error();
                }
                let s = states.back_mut();
                if !s.__node.is_null() {
                    s.__node.dyn___exec(s);
                }
                match s.__do {
                    __state::END_STATE => 'switch: {
                        if bitand_match_flag_type(__flags, MATCH_NOT_NULL) != 0 && s.__current == __first {
                            states.pop_back_2();
                            break 'switch;
                        }
                        if bitand_match_flag_type(__flags, FULL_MATCH) != 0 && s.__current != __last {
                            states.pop_back_2();
                            break 'switch;
                        }
                        if !matched || highest_j < rt::ptr_diff(s.__current, s.__first) {
                            highest_j = rt::ptr_diff(s.__current, s.__first);
                            best_state.assign(s);
                        }
                        matched = true;
                        if highest_j == np {
                            states.clear_2();
                        } else {
                            states.pop_back_2();
                        }
                    }
                    __state::ACCEPT_AND_CONSUME | __state::REPEAT | __state::ACCEPT_BUT_NOT_CONSUME => {}
                    __state::SPLIT => {
                        rt::scoped!(__state, snext = __state::new_copy(s));
                        s.__node.dyn___exec_split(true, s);
                        snext.__node.dyn___exec_split(false, snext.p());
                        states.push_back_move_2(snext.p());
                    }
                    __state::REJECT => {
                        states.pop_back_2();
                    }
                    _ => {
                        __throw_regex_error();
                    }
                }
                if states.empty() {
                    break;
                }
            }
            if matched {
                __m.__matches.index_mut(0).m().first = __first;
                __m.__matches.index_mut(0).m().second = next(__first, highest_j);
                __m.__matches.index_mut(0).m().matched = true;
                let mut i: u32 = 0;
                while (i as usize) < best_state.__sub_matches.size() {
                    __m.__matches
                        .index_mut(i.wrapping_add(1) as usize)
                        .assign(best_state.__sub_matches.index_mut(i as usize));
                    i = i.wrapping_add(1);
                }
                return true;
            }
        }
        false
    }

    pub unsafe fn __match_at_start(
        &self,
        __first: Ptr<i8>,
        __last: Ptr<i8>,
        __m: Ptr<cmatch>,
        __flags: match_flag_type,
        __at_first: bool,
    ) -> bool {
        if __get_grammar(self.__flags) == 512 {
            return self.__match_at_start_ecma(__first, __last, __m, __flags, __at_first);
        }
        if self.mark_count() == 0 {
            return self.__match_at_start_posix_nosubs(__first, __last, __m, __flags, __at_first);
        }
        self.__match_at_start_posix_subs(__first, __last, __m, __flags, __at_first)
    }

    pub unsafe fn __search(
        &self,
        mut __first: Ptr<i8>,
        __last: Ptr<i8>,
        __m: Ptr<cmatch>,
        mut __flags: match_flag_type,
    ) -> bool {
        if bitand_match_flag_type(__flags, MATCH_PREV_AVAIL) != 0 {
            bitand_assign(__flags.p(), bitnot(bitor_match_flag_type(MATCH_NOT_BOL, MATCH_NOT_BOW)));
        }
        __m.__init(
            1u32.wrapping_add(self.mark_count()),
            __first,
            __last,
            bitand_match_flag_type(__flags, NO_UPDATE_POS) != 0,
        );
        if self.__match_at_start(__first, __last, __m, __flags, bitand_match_flag_type(__flags, NO_UPDATE_POS) == 0) {
            __m.m().__prefix.second = __m.index(0).first;
            __m.m().__prefix.matched = __m.__prefix.first != __m.__prefix.second;
            __m.m().__suffix.first = __m.index(0).second;
            __m.m().__suffix.matched = __m.__suffix.first != __m.__suffix.second;
            return true;
        }
        if __first != __last && bitand_match_flag_type(__flags, MATCH_CONTINUOUS) == 0 {
            bitor_assign_match_flag_type(__flags.p(), MATCH_PREV_AVAIL);
            __first = __first.add(1);
            while __first != __last {
                __m.__matches.assign_usize_csub_match(__m.size(), __m.__unmatched.p());
                if self.__match_at_start(__first, __last, __m, __flags, false) {
                    __m.m().__prefix.second = __m.index(0).first;
                    __m.m().__prefix.matched = __m.__prefix.first != __m.__prefix.second;
                    __m.m().__suffix.first = __m.index(0).second;
                    __m.m().__suffix.matched = __m.__suffix.first != __m.__suffix.second;
                    return true;
                }
                __m.__matches.assign_usize_csub_match(__m.size(), __m.__unmatched.p());
                __first = __first.add(1);
            }
            __m.__matches.assign_usize_csub_match(__m.size(), __m.__unmatched.p());
            if self.__match_at_start(__first, __last, __m, __flags, false) {
                __m.m().__prefix.second = __m.index(0).first;
                __m.m().__prefix.matched = __m.__prefix.first != __m.__prefix.second;
                __m.m().__suffix.first = __m.index(0).second;
                __m.m().__suffix.matched = __m.__suffix.first != __m.__suffix.second;
                return true;
            }
        }
        __m.__matches.clear();
        false
    }
}

impl rt::Destroy for regex {
    #[inline(always)]
    unsafe fn destroy(this: *mut regex) { regex::destroy(&*this) }
}

// __lookahead

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lookahead {
    pub base: __owns_one_state,
    pub __exp: regex,
    pub __mexp: u32,
    pub __invert: bool,
}

rt::derives!(__lookahead, base: __owns_one_state);

impl __lookahead {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOKAHEAD_VTABLE));
        self.__exp.destroy();
        __owns_one_state::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, __exp: Ptr<regex>, __invert: bool, __s: Ptr<__node>, __mexp: u32) {
        *self.p().cast::<__owns_one_state>().m() = __owns_one_state::new(__s);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOKAHEAD_VTABLE));
        self.__exp.construct_copy(__exp);
        self.m().__mexp = __mexp;
        self.m().__invert = __invert;
    }

    pub unsafe fn __exec(&self, __s: Ptr<__state>) {
        rt::scoped!(cmatch, m = cmatch::new());
        m.__init(1u32.wrapping_add(self.__exp.mark_count()), __s.__current, __s.__last, false);
        let matched = self.__exp.__match_at_start_ecma(
            __s.__current,
            __s.__last,
            m.p(),
            bitand_match_flag_type(bitor_match_flag_type(__s.__flags, MATCH_CONTINUOUS), bitnot(FULL_MATCH)),
            __s.__at_first && __s.__current == __s.__first,
        );
        if matched != self.__invert {
            __s.m().__do = __state::ACCEPT_BUT_NOT_CONSUME;
            __s.m().__node = self.first();
            let mut i: u32 = 1;
            while (i as usize) < m.size() {
                __s.__sub_matches
                    .index_mut(self.__mexp.wrapping_add(i).wrapping_sub(1) as usize)
                    .assign(m.__matches.index_mut(i as usize));
                i = i.wrapping_add(1);
            }
        } else {
            __s.m().__do = __state::REJECT;
            __s.m().__node = Ptr::null();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookaheadVtable {
    pub destroy: unsafe fn(*mut __lookahead),
    pub delete: unsafe fn(*mut __lookahead),
    pub __exec: unsafe fn(*const __lookahead, *mut __state),
    pub __exec_split: unsafe fn(*const __lookahead, bool, *mut __state),
}

pub static LOOKAHEAD_VTABLE: rt::Const<(rt::VTable<LookaheadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LookaheadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        __exec: |p0, p1| unsafe { (*p0).__exec(Ptr::new(p1)) },
        __exec_split: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut __node).__exec_split(p1, Ptr::new(p2)) },
    },
},));

pub trait ParseBasicRegexp<_ForwardIterator>: Sized {
    unsafe fn __parse_basic_reg_exp(&self, __first: _ForwardIterator, __last: _ForwardIterator) -> _ForwardIterator;
}

pub trait ParseExtendedRegexp<_ForwardIterator>: Sized {
    unsafe fn __parse_extended_reg_exp(&self, __first: _ForwardIterator, __last: _ForwardIterator) -> _ForwardIterator;
}

pub trait ParseEcmaExp<_ForwardIterator>: Sized {
    unsafe fn __parse_ecma_exp(&self, __first: _ForwardIterator, __last: _ForwardIterator) -> _ForwardIterator;
}

pub trait ParseGrep<_ForwardIterator>: Sized {
    unsafe fn __parse_grep(&self, __first: _ForwardIterator, __last: _ForwardIterator) -> _ForwardIterator;
}

pub trait ParseEgrep<_ForwardIterator>: Sized {
    unsafe fn __parse_egrep(&self, __first: _ForwardIterator, __last: _ForwardIterator) -> _ForwardIterator;
}

rt::forward!(regex as ParseBasicRegexp<Ptr<i8>>: __parse_basic_reg_exp(&self, __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> = Self::__parse_basic_reg_exp);
#[cfg(feature = "testing")]
rt::forward!(regex as ParseBasicRegexp<__wrap_iter<Ptr<i8>>>: __parse_basic_reg_exp(&self, __first: __wrap_iter<Ptr<i8>>, __last: __wrap_iter<Ptr<i8>>) -> __wrap_iter<Ptr<i8>> = Self::__parse_basic_reg_exp_wrap_iter);
rt::forward!(regex as ParseExtendedRegexp<Ptr<i8>>: __parse_extended_reg_exp(&self, __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> = Self::__parse_extended_reg_exp);
#[cfg(feature = "testing")]
rt::forward!(regex as ParseExtendedRegexp<__wrap_iter<Ptr<i8>>>: __parse_extended_reg_exp(&self, __first: __wrap_iter<Ptr<i8>>, __last: __wrap_iter<Ptr<i8>>) -> __wrap_iter<Ptr<i8>> = Self::__parse_extended_reg_exp_wrap_iter);
rt::forward!(regex as ParseEcmaExp<Ptr<i8>>: __parse_ecma_exp(&self, __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> = Self::__parse_ecma_exp);
#[cfg(feature = "testing")]
rt::forward!(regex as ParseEcmaExp<__wrap_iter<Ptr<i8>>>: __parse_ecma_exp(&self, __first: __wrap_iter<Ptr<i8>>, __last: __wrap_iter<Ptr<i8>>) -> __wrap_iter<Ptr<i8>> = Self::__parse_ecma_exp_wrap_iter);
rt::forward!(regex as ParseGrep<Ptr<i8>>: __parse_grep(&self, __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> = Self::__parse_grep);
#[cfg(feature = "testing")]
rt::forward!(regex as ParseGrep<__wrap_iter<Ptr<i8>>>: __parse_grep(&self, __first: __wrap_iter<Ptr<i8>>, __last: __wrap_iter<Ptr<i8>>) -> __wrap_iter<Ptr<i8>> = Self::__parse_grep_wrap_iter);
rt::forward!(regex as ParseEgrep<Ptr<i8>>: __parse_egrep(&self, __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<i8> = Self::__parse_egrep);
#[cfg(feature = "testing")]
rt::forward!(regex as ParseEgrep<__wrap_iter<Ptr<i8>>>: __parse_egrep(&self, __first: __wrap_iter<Ptr<i8>>, __last: __wrap_iter<Ptr<i8>>) -> __wrap_iter<Ptr<i8>> = Self::__parse_egrep_wrap_iter);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sub_match<_BidirectionalIterator> {
    pub base: pair<_BidirectionalIterator, _BidirectionalIterator>,
    pub matched: bool,
}

rt::derives!([_BidirectionalIterator: Copy] sub_match<_BidirectionalIterator>, base: pair<_BidirectionalIterator, _BidirectionalIterator>);

pub type csub_match = sub_match<Ptr<i8>>;

impl<_BidirectionalIterator: Copy> sub_match<_BidirectionalIterator> {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        pair::<_BidirectionalIterator, _BidirectionalIterator>::assign(self, other.cast());
        self.m().matched = other.matched;
        self.p()
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        pair<_BidirectionalIterator, _BidirectionalIterator>: v8_maybe::New,
    {
        Self { base: <pair<_BidirectionalIterator, _BidirectionalIterator> as v8_maybe::New>::new(), matched: false }
    }
}

pub type ssub_match = sub_match<__wrap_iter<Ptr<i8>>>;

impl ssub_match {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        pair::<__wrap_iter<Ptr<i8>>, __wrap_iter<Ptr<i8>>>::assign_move(self, other.cast());
        self.m().matched = other.matched;
        self.p()
    }

    #[inline]
    pub unsafe fn str(&self, ret: Ptr<string>) {
        *ret.m() = if self.matched {
            string::with_first(self.first, self.second, rt::zeroed!(allocator<i8>))
        } else {
            string::new()
        };
    }

    #[inline]
    pub unsafe fn compare(&self, __s: Ptr<Self>) -> i32 {
        rt::object!(string, t = self.str());
        rt::temp!(t_2, string);
        t.compare({
            __s.str(t_2.p());
            t_2.live()
        })
    }
}

impl<_BidirectionalIterator: Copy> v8_maybe::New for sub_match<_BidirectionalIterator>
where
    pair<_BidirectionalIterator, _BidirectionalIterator>: v8_maybe::New,
{
    #[inline(always)]
    unsafe fn new() -> Self { sub_match::<_BidirectionalIterator>::new() }
}

#[inline]
pub unsafe fn eq(__x: Ptr<ssub_match>, __y: Ptr<ssub_match>) -> bool { __x.compare(__y) == 0 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct match_results<_BidirectionalIterator> {
    pub __matches: vector<sub_match<_BidirectionalIterator>, allocator<sub_match<_BidirectionalIterator>>>,
    pub __unmatched: sub_match<_BidirectionalIterator>,
    pub __prefix: sub_match<_BidirectionalIterator>,
    pub __suffix: sub_match<_BidirectionalIterator>,
    pub __ready: bool,
    pub __position_start: _BidirectionalIterator,
}

pub type cmatch = match_results<Ptr<i8>>;

impl<_BidirectionalIterator: Copy> match_results<_BidirectionalIterator> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__matches.destroy(); }

    // construct/copy/destroy:

    #[inline]
    pub unsafe fn new() -> Self
    where
        Self: New<_BidirectionalIterator>,
    {
        <Self as New<_BidirectionalIterator>>::new(rt::zeroed::<allocator<sub_match<_BidirectionalIterator>>>())
    }

    //    match_results(const match_results&) = default;
    //    match_results& operator=(const match_results&) = default;
    //    match_results(match_results&& __m) = default;
    //    match_results& operator=(match_results&& __m) = default;
    //    ~match_results() = default;

    #[inline]
    pub unsafe fn ready(&self) -> bool { self.__ready }

    /// size:
    #[inline]
    pub unsafe fn size(&self) -> usize { self.__matches.size() }

    #[inline]
    pub unsafe fn index(&self, __n: usize) -> Ptr<sub_match<_BidirectionalIterator>> {
        // If the match results are not ready, this call will be equivalent to calling this function with `__n >= size()`,
        // returning an empty subrange.
        rt::check!(self.ready(), __libcpp_verbose_abort(c"%s".as_ptr(), c"regex:4645: libc++ Hardening assertion ready() failed: match_results::operator[]() called when not ready\n".as_ptr() as *mut i8));
        if __n < self.__matches.size() { self.__matches.index(__n) } else { self.__unmatched.p() }
    }

    #[inline]
    pub unsafe fn prefix(&self) -> Ptr<sub_match<_BidirectionalIterator>> {
        // If the match results are not ready, this will return a default-constructed empty `__suffix_`.
        rt::check!(self.ready(), __libcpp_verbose_abort(c"%s".as_ptr(), c"regex:4651: libc++ Hardening assertion ready() failed: match_results::prefix() called when not ready\n".as_ptr() as *mut i8));
        self.__prefix.p()
    }

    #[inline]
    pub unsafe fn suffix(&self) -> Ptr<sub_match<_BidirectionalIterator>> {
        // If the match results are not ready, this will return a default-constructed empty `__suffix_`.
        rt::check!(self.ready(), __libcpp_verbose_abort(c"%s".as_ptr(), c"regex:4656: libc++ Hardening assertion ready() failed: match_results::suffix() called when not ready\n".as_ptr() as *mut i8));
        self.__suffix.p()
    }
}

pub type smatch = match_results<__wrap_iter<Ptr<i8>>>;

impl smatch {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.__matches.assign_move(other.__matches.p());
        self.__unmatched.assign_move(other.__unmatched.p());
        self.__prefix.assign_move(other.__prefix.p());
        self.__suffix.assign_move(other.__suffix.p());
        self.m().__ready = other.__ready;
        self.m().__position_start = other.__position_start;
        self.p()
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size() == 0 }

    #[inline]
    pub unsafe fn __assign(
        &self,
        __f: __wrap_iter<Ptr<i8>>,
        __l: __wrap_iter<Ptr<i8>>,
        __m: Ptr<cmatch>,
        __no_update_pos: bool,
    ) {
        let mf = __m.prefix().first;
        self.__matches.resize_ssub_match(__m.size());
        let mut i: usize = 0;
        while i < self.__matches.size() {
            self.__matches.index_mut(i).m().first = next(__f, distance(mf, __m.index(i).first));
            self.__matches.index_mut(i).m().second = next(__f, distance(mf, __m.index(i).second));
            self.__matches.index_mut(i).m().matched = __m.index(i).matched;
            i += 1;
        }
        self.m().__unmatched.first = __l;
        self.m().__unmatched.second = __l;
        self.m().__unmatched.matched = false;
        self.m().__prefix.first = next(__f, distance(mf, __m.prefix().first));
        self.m().__prefix.second = next(__f, distance(mf, __m.prefix().second));
        self.m().__prefix.matched = __m.prefix().matched;
        self.m().__suffix.first = next(__f, distance(mf, __m.suffix().first));
        self.m().__suffix.second = next(__f, distance(mf, __m.suffix().second));
        self.m().__suffix.matched = __m.suffix().matched;
        if !__no_update_pos {
            self.m().__position_start = self.__prefix.first;
        }
        self.m().__ready = __m.ready();
    }

    pub unsafe fn with_allocator(__a: allocator<ssub_match>) -> Self {
        Self {
            __matches: vector::with_allocator(__a),
            __unmatched: ssub_match::new(),
            __prefix: ssub_match::new(),
            __suffix: ssub_match::new(),
            __ready: false,
            __position_start: __wrap_iter::<Ptr<i8>>::new(),
        }
    }

    /// format:
    pub unsafe fn format(
        &self,
        mut __output_iter: back_insert_iterator<string>,
        mut __fmt_first: Ptr<i8>,
        __fmt_last: Ptr<i8>,
        __flags: match_flag_type,
    ) -> back_insert_iterator<string> {
        // Note: this duplicates a check in `vector::operator[]` but provides a better error message.
        rt::check!(self.ready(), __libcpp_verbose_abort(c"%s".as_ptr(), c"regex:4778: libc++ Hardening assertion ready() failed: match_results::format() called when not ready\n".as_ptr() as *mut i8));
        if bitand_match_flag_type(__flags, FORMAT_SED) != 0 {
            while __fmt_first != __fmt_last {
                if *__fmt_first as u8 == b'&' {
                    __output_iter =
                        copy_2(self.__matches.index(0).first, self.__matches.index(0).second, __output_iter);
                } else if *__fmt_first == 92 && __fmt_first.add(1) != __fmt_last {
                    __fmt_first = __fmt_first.add(1);
                    if b'0' as i8 <= *__fmt_first && *__fmt_first <= b'9' as i8 {
                        let i = (*__fmt_first as i32 - b'0' as i32) as usize;
                        __output_iter = copy_2(self.index(i).first, self.index(i).second, __output_iter);
                    } else {
                        __output_iter.deref().assign_copy(*__fmt_first);
                    }
                } else {
                    __output_iter.deref().assign_copy(*__fmt_first);
                }
                __fmt_first = __fmt_first.add(1);
            }
        } else {
            while __fmt_first != __fmt_last {
                if *__fmt_first as u8 == b'$' && __fmt_first.add(1) != __fmt_last {
                    match *__fmt_first.add(1) as u8 {
                        b'$' => {
                            __fmt_first = __fmt_first.add(1);
                            __output_iter.deref().assign_copy(*__fmt_first);
                        }
                        b'&' => {
                            __fmt_first = __fmt_first.add(1);
                            __output_iter =
                                copy_2(self.__matches.index(0).first, self.__matches.index(0).second, __output_iter);
                        }
                        b'`' => {
                            __fmt_first = __fmt_first.add(1);
                            __output_iter = copy_2(self.__prefix.first, self.__prefix.second, __output_iter);
                        }
                        b'\'' => {
                            __fmt_first = __fmt_first.add(1);
                            __output_iter = copy_2(self.__suffix.first, self.__suffix.second, __output_iter);
                        }
                        _ => {
                            if b'0' as i8 <= *__fmt_first.add(1) && *__fmt_first.add(1) <= b'9' as i8 {
                                __fmt_first = __fmt_first.add(1);
                                let mut idx = (*__fmt_first as i32 - b'0' as i32) as usize;
                                if __fmt_first.add(1) != __fmt_last
                                    && b'0' as i8 <= *__fmt_first.add(1)
                                    && *__fmt_first.add(1) <= b'9' as i8
                                {
                                    __fmt_first = __fmt_first.add(1);
                                    if idx >= usize::MAX / 10 {
                                        __throw_regex_error();
                                    }
                                    idx = 10usize
                                        .wrapping_mul(idx)
                                        .wrapping_add(*__fmt_first as usize)
                                        .wrapping_sub(b'0' as usize);
                                }
                                __output_iter = copy_2(self.index(idx).first, self.index(idx).second, __output_iter);
                            } else {
                                __output_iter.deref().assign_copy(*__fmt_first);
                            }
                        }
                    }
                } else {
                    __output_iter.deref().assign_copy(*__fmt_first);
                }
                __fmt_first = __fmt_first.add(1);
            }
        }
        __output_iter
    }
}

impl<_BidirectionalIterator: Copy> rt::Destroy for match_results<_BidirectionalIterator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut match_results<_BidirectionalIterator>) {
        match_results::<_BidirectionalIterator>::destroy(&*this)
    }
}

pub trait New<_BidirectionalIterator>: Sized {
    unsafe fn new(__a: allocator<sub_match<_BidirectionalIterator>>) -> Self;
}

impl cmatch {
    pub unsafe fn with_allocator(__a: allocator<csub_match>) -> Self {
        Self {
            __matches: vector::with_allocator(__a),
            __unmatched: csub_match::new(),
            __prefix: csub_match::new(),
            __suffix: csub_match::new(),
            __ready: false,
            __position_start: Ptr::null(),
        }
    }

    pub unsafe fn __init(&self, __s: u32, __f: Ptr<i8>, __l: Ptr<i8>, __no_update_pos: bool) {
        self.m().__unmatched.first = __l;
        self.m().__unmatched.second = __l;
        self.m().__unmatched.matched = false;
        self.__matches.assign_usize_csub_match(__s as usize, self.__unmatched.p());
        self.m().__prefix.first = __f;
        self.m().__prefix.second = __f;
        self.m().__prefix.matched = false;
        self.__suffix.assign(self.__unmatched.p());
        if !__no_update_pos {
            self.m().__position_start = self.__prefix.first;
        }
        self.m().__ready = true;
    }
}

rt::forward!(cmatch as New<Ptr<i8>>: new(__a: allocator<csub_match>) -> Self = Self::with_allocator);
rt::forward!(smatch as New<__wrap_iter<Ptr<i8>>>: new(__a: allocator<ssub_match>) -> Self = Self::with_allocator);

#[inline]
pub unsafe fn regex_search(
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __m: Ptr<smatch>,
    __e: Ptr<regex>,
    __flags: match_flag_type,
) -> bool {
    rt::scoped!(cmatch, mc = cmatch::new());
    let r = __e.__search(__to_address(__first), __to_address(__last), mc.p(), __flags);
    __m.__assign(__first, __last, mc.p(), bitand_match_flag_type(__flags, NO_UPDATE_POS) != 0);
    r
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sregex_iterator {
    pub __begin: __wrap_iter<Ptr<i8>>,
    pub __end: __wrap_iter<Ptr<i8>>,
    pub __pregex: Ptr<regex>,
    pub __flags: match_flag_type,
    pub __match: smatch,
}

impl sregex_iterator {
    #[inline]
    pub unsafe fn destroy(&self) { self.__match.destroy(); }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<smatch> { self.__match.p() }

    pub unsafe fn construct(&self) {
        self.m().__begin = __wrap_iter::<Ptr<i8>>::new();
        self.m().__end = __wrap_iter::<Ptr<i8>>::new();
        self.m().__pregex = Ptr::null();
        self.m().__flags = 0;
        self.m().__match = smatch::new();
    }

    pub unsafe fn construct_with_c_str(
        &self,
        __a: __wrap_iter<Ptr<i8>>,
        __b: __wrap_iter<Ptr<i8>>,
        __re: Ptr<regex>,
        __m: match_flag_type,
    ) {
        self.m().__begin = __a;
        self.m().__end = __b;
        self.m().__pregex = __re;
        self.m().__flags = __m;
        self.m().__match = smatch::new();
        regex_search(self.__begin, self.__end, self.__match.p(), self.__pregex, self.__flags);
    }

    pub unsafe fn eq(&self, __x: Ptr<Self>) -> bool {
        if self.__match.empty() && __x.__match.empty() {
            return true;
        }
        if self.__match.empty() || __x.__match.empty() {
            return false;
        }
        eq_wrap_iter(self.__begin, __x.__begin)
            && eq_wrap_iter(self.__end, __x.__end)
            && self.__pregex == __x.__pregex
            && self.__flags == __x.__flags
            && eq(self.__match.index(0), __x.__match.index(0))
    }

    pub unsafe fn inc(&self) -> Ptr<Self> {
        bitor_assign_match_flag_type(self.__flags.p(), NO_UPDATE_POS);
        let start = self.__match.index(0).second;
        let prefix_start = start;
        if eq_wrap_iter(self.__match.index(0).first, self.__match.index(0).second) {
            if eq_wrap_iter(start, self.__end) {
                self.__match.assign_move(Ptr::to(&mut rt::scoped(smatch::new()).0));
                return self.p();
            } else if regex_search(
                start,
                self.__end,
                self.__match.p(),
                self.__pregex,
                bitor_match_flag_type(bitor_match_flag_type(self.__flags, MATCH_NOT_NULL), MATCH_CONTINUOUS),
            ) {
                return self.p();
            } else {
                start.inc();
            }
        }
        bitor_assign_match_flag_type(self.__flags.p(), MATCH_PREV_AVAIL);
        if !regex_search(start, self.__end, self.__match.p(), self.__pregex, self.__flags) {
            self.__match.assign_move(Ptr::to(&mut rt::scoped(smatch::new()).0));
        } else {
            // The Standard mandates that if `regex_search` returns true ([re.regiter.incr]), "`match.prefix().first` shall be
            // equal to the previous value of `match[0].second`... It is unspecified how the implementation makes these
            // adjustments." The adjustment is necessary if we incremented `__start` above (the branch that deals with
            // zero-length matches).
            let prefix = self.__match.__prefix.p();
            prefix.m().first = prefix_start;
            prefix.m().matched = !eq_wrap_iter(prefix.first, prefix.second);
        }
        self.p()
    }
}

impl rt::Destroy for sregex_iterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut sregex_iterator) { sregex_iterator::destroy(&*this) }
}

rt::leads!(sregex_iterator => smatch, |this| this.arrow());

// regex_replace

pub unsafe fn regex_replace_back_insert_iterator(
    mut __output_iter: back_insert_iterator<string>,
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __e: Ptr<regex>,
    __fmt: Ptr<i8>,
    __flags: match_flag_type,
) -> back_insert_iterator<string> {
    rt::object!(i = sregex_iterator::construct_with_c_str(__first, __last, __e, __flags));
    rt::object!(eof = sregex_iterator::construct());
    if (*i).eq(eof) {
        if bitand_match_flag_type(__flags, FORMAT_NO_COPY) == 0 {
            __output_iter = copy_2(__first, __last, __output_iter);
        }
    } else {
        let lm = ssub_match::new();
        let len = CharTraitsI8::length_2(__fmt);
        while !(*i).eq(eof) {
            if bitand_match_flag_type(__flags, FORMAT_NO_COPY) == 0 {
                __output_iter = copy_2(i.prefix().first, i.prefix().second, __output_iter);
            }
            __output_iter = i.format(__output_iter, __fmt, __fmt.add(len), __flags);
            lm.assign(i.suffix());
            if bitand_match_flag_type(__flags, FORMAT_FIRST_ONLY) != 0 {
                break;
            }
            i.inc();
        }
        if bitand_match_flag_type(__flags, FORMAT_NO_COPY) == 0 {
            __output_iter = copy_2(lm.first, lm.second, __output_iter);
        }
    }
    __output_iter
}

#[inline]
pub unsafe fn regex_replace(
    ret: Ptr<string>,
    __s: Ptr<string>,
    __e: Ptr<regex>,
    __fmt: Ptr<i8>,
    __flags: match_flag_type,
) {
    *ret.m() = string::new();
    let _r = rt::guard(ret);
    regex_replace_back_insert_iterator(back_inserter(ret), __s.begin(), __s.end(), __e, __fmt, __flags);
    core::mem::forget(_r);
}
