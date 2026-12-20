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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::fast::scope;
use crate::imports::{
    __exec, __get_classname, __get_collation_name, __libcpp_verbose_abort, __libcpp_verbose_abort_2, construct_12,
    construct_copy_locale, destroy_40, name_2,
};
use crate::lib::{iterator, string};
use crate::lib::algorithm::{copy, equal_2, search};
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
use crate::lib::deque::deque;
use crate::lib::iterator::{
    Distance, __wrap_iter, back_insert_iterator, back_inserter, distance, eq_wrap_iter_wrap_iter, next, prev,
};
use crate::lib::locale_dir::{ctype, ctype_base, locale, use_facet_i8_ctype};
use crate::lib::memory::{
    AllocatorSsubMatch, UniquePtrI8EmptyState, UniquePtrI8Loop, UniquePtrI8Node, __to_address, allocator, shared_ptr,
};
use crate::lib::string::{
    BasicStringInitWithSizeClosure, CharTraitsI8, Construct, CopyNonOverlappingRange, basic_string, cmp, eq_str,
};
use crate::lib::utility::{
    PairStrWrapIter, PairStringBasicStringConstStringBasicStringConst, __exception_guard_exceptions, make_pair,
    make_pair_move_2, pair,
};
use crate::lib::vector::{
    VectorCsubMatch, VectorI8Allocator, VectorI8PairAllocator, VectorI8StateAllocator, VectorSsubMatch,
    VectorStringAllocator, VectorStringPairAllocatorString, VectorUsizePairAllocatorStr, vector,
};
use crate::src::copies::lib::algorithm::{find_str, find_str___wrap_iter};
use crate::src::copies::lib::locale_dir::{collate, use_facet};
use crate::src::copies::lib::utility::eq_i8;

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
/// 1 << 9 may be used by ECMA_SCRIPT
pub const MULTILINE: syntax_option_type = 1 << 10;

#[inline]
pub unsafe fn __get_grammar(__g: syntax_option_type) -> syntax_option_type { __g & 0x3F0 }

#[inline]
pub unsafe fn bitand(__x: syntax_option_type, __y: syntax_option_type) -> syntax_option_type { __x & __y }

#[inline]
pub unsafe fn bitor(__x: syntax_option_type, __y: syntax_option_type) -> syntax_option_type { __x | __y }

#[inline]
pub unsafe fn bitor_assign(__x: *mut syntax_option_type, __y: syntax_option_type) -> *mut syntax_option_type {
    *__x = bitor(*__x, __y);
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
pub unsafe fn bitand_assign(__x: *mut match_flag_type, __y: match_flag_type) -> *mut match_flag_type {
    *__x = bitand_match_flag_type(*__x, __y);
    __x
}

#[inline]
pub unsafe fn bitor_assign_match_flag_type(__x: *mut match_flag_type, __y: match_flag_type) -> *mut match_flag_type {
    *__x = bitor_match_flag_type(*__x, __y);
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
    pub __ct: *const ctype,
    pub __col: *const collate,
}

impl regex_traits {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        construct_copy_locale(&raw mut (*this).__loc, &raw const (*p1).__loc);
        (*this).__ct = (*p1).__ct;
        (*this).__col = (*p1).__col;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { destroy_40(&raw mut (*this).__loc); }

    #[inline]
    pub unsafe fn length(__p: *const i8) -> usize { CharTraitsI8::length_2(__p) }

    #[inline]
    pub unsafe fn translate(this: *const Self, __c: i8) -> i8 { __c }

    #[inline]
    pub unsafe fn transform_primary<_ForwardIterator: Copy, T: Copy>(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: _ForwardIterator,
        __l: _ForwardIterator,
    ) where
        __exception_guard_exceptions<BasicStringInitWithSizeClosure<i8, CharTraitsI8, _ForwardIterator>>: rt::Destroy,
        _ForwardIterator: Distance,
        basic_string<i8>: CopyNonOverlappingRange<_ForwardIterator, i8, T>,
    {
        Self::__transform_primary::<_ForwardIterator, T>(ret, this, __f, __l, 0);
    }

    #[inline]
    pub unsafe fn lookup_collatename<_ForwardIterator: Copy>(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: _ForwardIterator,
        __l: _ForwardIterator,
    ) where
        basic_string<i8>: Construct<_ForwardIterator, i8, ()>,
    {
        Self::__lookup_collatename::<_ForwardIterator>(ret, this, __f, __l, 0);
    }

    #[inline]
    pub unsafe fn lookup_classname<_ForwardIterator: Copy>(
        this: *const Self,
        __f: _ForwardIterator,
        __l: _ForwardIterator,
        __icase: bool,
    ) -> u16
    where
        basic_string<i8>: Construct<_ForwardIterator, i8, ()>,
    {
        Self::__lookup_classname::<_ForwardIterator>(this, __f, __l, __icase, 0)
    }

    #[inline]
    pub unsafe fn value(this: *const Self, __ch: i8, __radix: i32) -> i32 {
        Self::__regex_traits_value(this, __ch, __radix)
    }

    #[inline]
    pub unsafe fn getloc(ret: *mut locale, this: *const Self) { construct_copy_locale(ret, &raw const (*this).__loc); }

    #[inline]
    pub unsafe fn __regex_traits_value(this: *const Self, __ch: i8, __radix: i32) -> i32 {
        Self::__regex_traits_value_u8(__ch as u8, __radix)
    }

    pub unsafe fn construct(this: *mut Self) {
        construct_12(&raw mut (*this).__loc);
        Self::__init(this);
    }

    pub unsafe fn translate_nocase(this: *const Self, __c: i8) -> i8 { ctype::tolower((*this).__ct, __c) }

    pub unsafe fn transform<_ForwardIterator: Copy, T: Copy>(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: _ForwardIterator,
        __l: _ForwardIterator,
    ) where
        __exception_guard_exceptions<BasicStringInitWithSizeClosure<i8, CharTraitsI8, _ForwardIterator>>: rt::Destroy,
        _ForwardIterator: Distance,
        basic_string<i8>: CopyNonOverlappingRange<_ForwardIterator, i8, T>,
    {
        rt::object!(
            basic_string<i8>,
            s = <basic_string<i8>>::construct_with_first_i8::<_ForwardIterator, T>(
                __f,
                __l,
                rt::zeroed!(allocator<i8>)
            )
        );
        collate::transform(
            ret,
            (*this).__col,
            <basic_string<i8>>::data_mut(s),
            <basic_string<i8>>::data_mut(s).add(<basic_string<i8>>::size(s)),
        );
    }

    pub unsafe fn __init(this: *mut Self) {
        (*this).__ct = use_facet_i8_ctype(&raw const (*this).__loc);
        (*this).__col = use_facet(&raw const (*this).__loc);
    }

    pub unsafe fn __transform_primary<_ForwardIterator: Copy, T: Copy>(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: _ForwardIterator,
        __l: _ForwardIterator,
        p3: i8,
    ) where
        __exception_guard_exceptions<BasicStringInitWithSizeClosure<i8, CharTraitsI8, _ForwardIterator>>: rt::Destroy,
        _ForwardIterator: Distance,
        basic_string<i8>: CopyNonOverlappingRange<_ForwardIterator, i8, T>,
    {
        rt::object!(
            basic_string<i8>,
            s = <basic_string<i8>>::construct_with_first_i8::<_ForwardIterator, T>(
                __f,
                __l,
                rt::zeroed!(allocator<i8>)
            )
        );
        collate::transform(
            ret,
            (*this).__col,
            <basic_string<i8>>::data(s),
            <basic_string<i8>>::data(s).add(<basic_string<i8>>::size(s)),
        );
        let _d = rt::guard(ret);
        // glibc's strxfrm() likewise writes the whole primary level first, then a
        // '\1' level separator (and a trailing '\0' after the last level); real
        // weight bytes are always >= 2.  Keep only the primary level, as above.
        let sep = <basic_string<i8>>::find_2(ret, 1, 0);
        if sep != usize::MAX {
            <basic_string<i8>>::erase_usize(ret, sep, usize::MAX);
        }
        core::mem::forget(_d);
    }

    pub unsafe fn __lookup_collatename<_ForwardIterator: Copy>(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: _ForwardIterator,
        __l: _ForwardIterator,
        p3: i8,
    ) where
        basic_string<i8>: Construct<_ForwardIterator, i8, ()>,
    {
        rt::object!(
            basic_string<i8>,
            s = <basic_string<i8> as Construct<_ForwardIterator, i8, ()>>::construct(
                __f,
                __l,
                rt::zeroed!(allocator<i8>)
            )
        );
        <basic_string<i8>>::construct(ret);
        let _r = rt::guard(ret);
        if !<basic_string<i8>>::empty(s) {
            {
                rt::temp!(t, basic_string<i8>);
                __get_collation_name(t.p(), <basic_string<i8>>::c_str(s));
                <basic_string<i8>>::assign_move(ret, t.live());
            }
            if <basic_string<i8>>::empty(ret) && <basic_string<i8>>::size(s) <= 2 {
                {
                    rt::temp!(t, basic_string<i8>);
                    collate::transform(
                        t.p(),
                        (*this).__col,
                        <basic_string<i8>>::data_mut(s),
                        <basic_string<i8>>::data_mut(s).add(<basic_string<i8>>::size(s)),
                    );
                    <basic_string<i8>>::assign_move(ret, t.live());
                }
                if <basic_string<i8>>::size(ret) == 1 || <basic_string<i8>>::size(ret) == 12 {
                    <basic_string<i8>>::assign_str_str_2(ret, s);
                } else {
                    <basic_string<i8>>::clear(ret);
                }
            }
        }
        core::mem::forget(_r);
    }

    pub unsafe fn __lookup_classname<_ForwardIterator: Copy>(
        this: *const Self,
        __f: _ForwardIterator,
        __l: _ForwardIterator,
        __icase: bool,
        p4: i8,
    ) -> u16
    where
        basic_string<i8>: Construct<_ForwardIterator, i8, ()>,
    {
        rt::object!(
            basic_string<i8>,
            s = <basic_string<i8> as Construct<_ForwardIterator, i8, ()>>::construct(
                __f,
                __l,
                rt::zeroed!(allocator<i8>)
            )
        );
        ctype::tolower_ptr(
            (*this).__ct,
            <basic_string<i8>>::index_mut(s, 0),
            <basic_string<i8>>::index_mut(s, 0).add(<basic_string<i8>>::size(s)),
        );
        __get_classname(<basic_string<i8>>::c_str(s), __icase)
    }

    pub unsafe fn isctype(this: *const Self, __c: i8, __m: u16) -> bool {
        if ctype::is((*this).__ct, __m, __c) {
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
    pub __first: *const i8,
    pub __current: *const i8,
    pub __last: *const i8,
    pub __sub_matches: VectorCsubMatch,
    pub __loop_data: VectorUsizePairAllocatorStr,
    pub __node: *const __node,
    pub __flags: match_flag_type,
    pub __at_first: bool,
}

impl __state {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            __do: (*p1).__do,
            __first: (*p1).__first,
            __current: (*p1).__current,
            __last: (*p1).__last,
            __sub_matches: VectorCsubMatch::new_move(&raw mut (*p1).__sub_matches),
            __loop_data: VectorUsizePairAllocatorStr::new_move(&raw mut (*p1).__loop_data),
            __node: (*p1).__node,
            __flags: (*p1).__flags,
            __at_first: (*p1).__at_first,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).__do = (*p1).__do;
        (*this).__first = (*p1).__first;
        (*this).__current = (*p1).__current;
        (*this).__last = (*p1).__last;
        VectorCsubMatch::construct_copy_vector_5(&raw mut (*this).__sub_matches, &raw const (*p1).__sub_matches);
        VectorUsizePairAllocatorStr::construct_copy_vector_6(
            &raw mut (*this).__loop_data,
            &raw const (*p1).__loop_data,
        );
        (*this).__node = (*p1).__node;
        (*this).__flags = (*p1).__flags;
        (*this).__at_first = (*p1).__at_first;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).__do = (*p1).__do;
        (*this).__first = (*p1).__first;
        (*this).__current = (*p1).__current;
        (*this).__last = (*p1).__last;
        VectorCsubMatch::assign_x_csub_match(&raw mut (*this).__sub_matches, &raw const (*p1).__sub_matches);
        VectorUsizePairAllocatorStr::assign_x_pair_vector(&raw mut (*this).__loop_data, &raw const (*p1).__loop_data);
        (*this).__node = (*p1).__node;
        (*this).__flags = (*p1).__flags;
        (*this).__at_first = (*p1).__at_first;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorUsizePairAllocatorStr::destroy(&raw mut (*this).__loop_data);
        VectorCsubMatch::destroy(&raw mut (*this).__sub_matches);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __do: 0,
            __first: std::ptr::null::<i8>(),
            __current: std::ptr::null::<i8>(),
            __last: std::ptr::null::<i8>(),
            __sub_matches: VectorCsubMatch::new(),
            __loop_data: VectorUsizePairAllocatorStr::new(),
            __node: std::ptr::null::<__node>(),
            __flags: 0,
            __at_first: false,
        }
    }
}

impl modules_fuzztest::New<*mut __state, false, (), (), (), false> for __state {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { __state::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for __state {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __state::destroy(this) }
}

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
    unsafe fn destroy(this: *mut __state) { __state::destroy(this) }
}

// __node

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __node {
    pub vptr: *const rt::Table,
}

impl __node {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const NODE_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn __exec(this: *const Self, p1: *mut __state) {}

    #[inline]
    pub unsafe fn __exec_split(this: *const Self, p1: bool, p2: *mut __state) {}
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
    type_info: std::ptr::null(),
    slots: NodeVtable {
        destroy: __node::destroy,
        delete: |p0| unsafe {
            __node::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __node::__exec,
        __exec_split: __node::__exec_split,
    },
},));

// __end_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __end_state {
    pub base: __node,
}

impl __end_state {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __node::destroy(this as *mut __node); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: __node::new() };
        this.base.vptr = &raw const END_STATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) { (*__s).__do = __state::END_STATE; }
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
    type_info: std::ptr::null(),
    slots: EndStateVtable {
        destroy: __end_state::destroy,
        delete: |p0| unsafe {
            __end_state::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __end_state::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
    },
},));

// __has_one_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __has_one_state {
    pub base: __node,
    pub __first: *mut __node,
}

impl __has_one_state {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __node::destroy(this as *mut __node); }

    #[inline]
    pub unsafe fn new(__s: *mut __node) -> Self {
        let mut this = Self { base: __node::new(), __first: __s };
        this.base.vptr = &raw const HAS_ONE_STATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut __node { (*this).__first }

    #[inline]
    pub unsafe fn first_mut(this: *mut Self) -> *mut *mut __node { &raw mut (*this).__first }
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
    type_info: std::ptr::null(),
    slots: HasOneStateVtable {
        destroy: __has_one_state::destroy,
        delete: |p0| unsafe {
            __has_one_state::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: |p0, p1| unsafe { __node::__exec(p0 as *const __node, p1) },
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
    },
},));

// __owns_one_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __owns_one_state {
    pub base: __has_one_state,
}

impl __owns_one_state {
    #[inline]
    pub unsafe fn new(__s: *mut __node) -> Self {
        let mut this = Self { base: __has_one_state::new(__s) };
        this.base.base.vptr = &raw const OWNS_ONE_STATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const OWNS_ONE_STATE_VTABLE.0.0.slots as *const rt::Table;
        let p = *__has_one_state::first_mut(this as *mut __has_one_state);
        if !p.is_null() {
            ((**(p as *const *const NodeVtable)).delete)(p);
        }
        __has_one_state::destroy(this as *mut __has_one_state);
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
    type_info: std::ptr::null(),
    slots: OwnsOneStateVtable {
        destroy: __owns_one_state::destroy,
        delete: |p0| unsafe {
            __owns_one_state::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: |p0, p1| unsafe { __node::__exec(p0 as *const __node, p1) },
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
    },
},));

// __empty_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __empty_state {
    pub base: __owns_one_state,
}

impl __empty_state {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __owns_one_state::destroy(this as *mut __owns_one_state); }

    #[inline]
    pub unsafe fn new(__s: *mut __node) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s) };
        *(&raw mut this as *mut *const rt::Table) = &raw const EMPTY_STATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
        (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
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
    type_info: std::ptr::null(),
    slots: EmptyStateVtable {
        destroy: __empty_state::destroy,
        delete: |p0| unsafe {
            __empty_state::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __empty_state::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
    },
},));

// __empty_non_own_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __empty_non_own_state {
    pub base: __has_one_state,
}

impl __empty_non_own_state {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __has_one_state::destroy(this as *mut __has_one_state); }

    #[inline]
    pub unsafe fn new(__s: *mut __node) -> Self {
        let mut this = Self { base: __has_one_state::new(__s) };
        this.base.base.vptr = &raw const EMPTY_NON_OWN_STATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
        (*__s).__node = __has_one_state::first(this as *const __has_one_state);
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
        type_info: std::ptr::null(),
        slots: EmptyNonOwnStateVtable {
            destroy: __empty_non_own_state::destroy,
            delete: |p0| unsafe {
                __empty_non_own_state::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: __empty_non_own_state::__exec,
            __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
        },
    },));

// __repeat_one_loop

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __repeat_one_loop {
    pub base: __has_one_state,
}

impl __repeat_one_loop {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __has_one_state::destroy(this as *mut __has_one_state); }

    #[inline]
    pub unsafe fn new(__s: *mut __node) -> Self {
        let mut this = Self { base: __has_one_state::new(__s) };
        this.base.base.vptr = &raw const REPEAT_ONE_LOOP_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        (*__s).__do = __state::REPEAT;
        (*__s).__node = __has_one_state::first(this as *const __has_one_state);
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
    type_info: std::ptr::null(),
    slots: RepeatOneLoopVtable {
        destroy: __repeat_one_loop::destroy,
        delete: |p0| unsafe {
            __repeat_one_loop::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __repeat_one_loop::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
    },
},));

// __owns_two_states

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __owns_two_states {
    pub base: __owns_one_state,
    pub __second: *mut __owns_one_state,
}

impl __owns_two_states {
    #[inline]
    pub unsafe fn new(__s1: *mut __node, __s2: *mut __owns_one_state) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s1), __second: __s2 };
        *(&raw mut this as *mut *const rt::Table) = &raw const OWNS_TWO_STATES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn second(this: *const Self) -> *mut __owns_one_state { (*this).__second }

    #[inline]
    pub unsafe fn second_mut(this: *mut Self) -> *mut *mut __owns_one_state { &raw mut (*this).__second }

    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const OWNS_TWO_STATES_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).__second.is_null() {
            ((**((*this).__second as *const *const OwnsOneStateVtable)).delete)((*this).__second);
        }
        __owns_one_state::destroy(this as *mut __owns_one_state);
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
    type_info: std::ptr::null(),
    slots: OwnsTwoStatesVtable {
        destroy: __owns_two_states::destroy,
        delete: |p0| unsafe {
            __owns_two_states::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: |p0, p1| unsafe { __node::__exec(p0 as *const __node, p1) },
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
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

impl __loop {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __owns_two_states::destroy(this as *mut __owns_two_states); }

    #[inline]
    pub unsafe fn new(
        __loop_id: u32,
        __s1: *mut __node,
        __s2: *mut __owns_one_state,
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
        *(&raw mut this as *mut *const rt::Table) = &raw const LOOP_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __init_repeat(this: *const Self, __s: *mut __state) {
        (*VectorUsizePairAllocatorStr::index(&raw mut (*__s).__loop_data, (*this).__loop_id as usize)).second =
            (*__s).__current;
        let mut i = (*this).__mexp_begin.wrapping_sub(1) as usize;
        while i != (*this).__mexp_end.wrapping_sub(1) as usize {
            (*(VectorCsubMatch::index(&raw mut (*__s).__sub_matches, i) as *mut pair<*const i8, *const i8>)).first =
                (*__s).__last;
            (*(VectorCsubMatch::index(&raw mut (*__s).__sub_matches, i) as *mut pair<*const i8, *const i8>)).second =
                (*__s).__last;
            (*VectorCsubMatch::index(&raw mut (*__s).__sub_matches, i)).matched = false;
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        if (*__s).__do == __state::REPEAT {
            let p =
                &raw mut (*VectorUsizePairAllocatorStr::index(&raw mut (*__s).__loop_data, (*this).__loop_id as usize))
                    .first;
            *p = (*p).wrapping_add(1);
            let mut do_repeat = *p < (*this).__max;
            let do_alt = (*VectorUsizePairAllocatorStr::index(&raw mut (*__s).__loop_data, (*this).__loop_id as usize))
                .first
                >= (*this).__min;
            if do_repeat
                && do_alt
                && (*VectorUsizePairAllocatorStr::index(&raw mut (*__s).__loop_data, (*this).__loop_id as usize)).second
                    == (*__s).__current
            {
                do_repeat = false;
            }
            if do_repeat && do_alt {
                (*__s).__do = __state::SPLIT;
            } else if do_repeat {
                (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
                (*__s).__node = __has_one_state::first(&raw const (*this).base.base.base);
                Self::__init_repeat(this, __s);
            } else {
                (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
                (*__s).__node = &raw const (*__owns_two_states::second(this as *const __owns_two_states)).base.base;
            }
        } else {
            (*VectorUsizePairAllocatorStr::index(&raw mut (*__s).__loop_data, (*this).__loop_id as usize)).first = 0;
            let mut do_repeat = 0 < (*this).__max;
            let do_alt = 0 >= (*this).__min;
            if do_repeat && do_alt {
                (*__s).__do = __state::SPLIT;
            } else if do_repeat {
                (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
                (*__s).__node = __has_one_state::first(&raw const (*this).base.base.base);
                Self::__init_repeat(this, __s);
            } else {
                (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
                (*__s).__node = &raw const (*__owns_two_states::second(this as *const __owns_two_states)).base.base;
            }
        }
    }

    pub unsafe fn __exec_split(this: *const Self, __second: bool, __s: *mut __state) {
        (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
        if (*this).__greedy != __second {
            (*__s).__node = __has_one_state::first(&raw const (*this).base.base.base);
            Self::__init_repeat(this, __s);
        } else {
            (*__s).__node = &raw const (*__owns_two_states::second(this as *const __owns_two_states)).base.base;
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
    type_info: std::ptr::null(),
    slots: LoopVtable {
        destroy: __loop::destroy,
        delete: |p0| unsafe {
            __loop::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __loop::__exec,
        __exec_split: __loop::__exec_split,
    },
},));

// __alternate

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alternate {
    pub base: __owns_two_states,
}

impl __alternate {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __owns_two_states::destroy(this as *mut __owns_two_states); }

    #[inline]
    pub unsafe fn new(__s1: *mut __owns_one_state, __s2: *mut __owns_one_state) -> Self {
        let mut this = Self { base: __owns_two_states::new(&raw mut (*__s1).base.base, __s2) };
        *(&raw mut this as *mut *const rt::Table) = &raw const ALTERNATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) { (*__s).__do = __state::SPLIT; }

    pub unsafe fn __exec_split(this: *const Self, __second: bool, __s: *mut __state) {
        (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
        if __second {
            (*__s).__node = &raw const (*__owns_two_states::second(this as *const __owns_two_states)).base.base;
        } else {
            (*__s).__node = __has_one_state::first(&raw const (*this).base.base.base);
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
    type_info: std::ptr::null(),
    slots: AlternateVtable {
        destroy: __alternate::destroy,
        delete: |p0| unsafe {
            __alternate::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __alternate::__exec,
        __exec_split: __alternate::__exec_split,
    },
},));

// __begin_marked_subexpression

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __begin_marked_subexpression {
    pub base: __owns_one_state,
    pub __mexp: u32,
}

impl __begin_marked_subexpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __owns_one_state::destroy(this as *mut __owns_one_state); }

    #[inline]
    pub unsafe fn new(__mexp: u32, __s: *mut __node) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s), __mexp };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const BEGIN_MARKED_SUBEXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
        (*(VectorCsubMatch::index(&raw mut (*__s).__sub_matches, (*this).__mexp.wrapping_sub(1) as usize)
            as *mut pair<*const i8, *const i8>))
            .first = (*__s).__current;
        (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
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
        type_info: std::ptr::null(),
        slots: BeginMarkedSubexpressionVtable {
            destroy: __begin_marked_subexpression::destroy,
            delete: |p0| unsafe {
                __begin_marked_subexpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: __begin_marked_subexpression::__exec,
            __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
        },
    },));

// __end_marked_subexpression

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __end_marked_subexpression {
    pub base: __owns_one_state,
    pub __mexp: u32,
}

impl __end_marked_subexpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __owns_one_state::destroy(this as *mut __owns_one_state); }

    #[inline]
    pub unsafe fn new(__mexp: u32, __s: *mut __node) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s), __mexp };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const END_MARKED_SUBEXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
        (*(VectorCsubMatch::index(&raw mut (*__s).__sub_matches, (*this).__mexp.wrapping_sub(1) as usize)
            as *mut pair<*const i8, *const i8>))
            .second = (*__s).__current;
        (*VectorCsubMatch::index(&raw mut (*__s).__sub_matches, (*this).__mexp.wrapping_sub(1) as usize)).matched =
            true;
        (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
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
        type_info: std::ptr::null(),
        slots: EndMarkedSubexpressionVtable {
            destroy: __end_marked_subexpression::destroy,
            delete: |p0| unsafe {
                __end_marked_subexpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: __end_marked_subexpression::__exec,
            __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
        },
    },));

// __back_ref

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __back_ref {
    pub base: __owns_one_state,
    pub __mexp: u32,
}

impl __back_ref {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __owns_one_state::destroy(this as *mut __owns_one_state); }

    #[inline]
    pub unsafe fn new(__mexp: u32, __s: *mut __node) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s), __mexp };
        *(&raw mut this as *mut *const rt::Table) = &raw const BACK_REF_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        if (*this).__mexp as usize > VectorCsubMatch::size(&raw const (*__s).__sub_matches) {
            __throw_regex_error();
        }
        let sm = VectorCsubMatch::index(&raw mut (*__s).__sub_matches, (*this).__mexp.wrapping_sub(1) as usize);
        if (*sm).matched {
            let len: isize = rt::ptr_diff((*sm).base.second, (*sm).base.first);
            if rt::ptr_diff((*__s).__last, (*__s).__current) >= len
                && equal_2::<i8>((*sm).base.first, (*sm).base.second, (*__s).__current)
            {
                (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
                (*__s).__current = (*__s).__current.offset(len);
                (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
            } else {
                (*__s).__do = __state::REJECT;
                (*__s).__node = std::ptr::null::<__node>();
            }
        } else {
            (*__s).__do = __state::REJECT;
            (*__s).__node = std::ptr::null::<__node>();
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
    type_info: std::ptr::null(),
    slots: BackRefVtable {
        destroy: __back_ref::destroy,
        delete: |p0| unsafe {
            __back_ref::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __back_ref::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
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

impl __back_ref_icase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const BACK_REF_ICASE_VTABLE.0.0.slots as *const rt::Table;
        regex_traits::destroy(&raw mut (*this).__traits);
        __owns_one_state::destroy(this as *mut __owns_one_state);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __traits: *const regex_traits, __mexp: u32, __s: *mut __node) {
        *(this as *mut __owns_one_state) = __owns_one_state::new(__s);
        *(this as *mut *const rt::Table) = &raw const BACK_REF_ICASE_VTABLE.0.0.slots as *const rt::Table;
        regex_traits::construct_copy(&raw mut (*this).__traits, __traits);
        (*this).__mexp = __mexp;
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        let mut jump: i32 = 0;
        let sm = VectorCsubMatch::index(&raw mut (*__s).__sub_matches, (*this).__mexp.wrapping_sub(1) as usize);
        'case: loop {
            if jump == 0 && (*sm).matched {
                let len: isize = rt::ptr_diff((*sm).base.second, (*sm).base.first);
                if rt::ptr_diff((*__s).__last, (*__s).__current) >= len {
                    for __i in 0..len {
                        if regex_traits::translate_nocase(&raw const (*this).__traits, *(*sm).base.first.offset(__i))
                            != regex_traits::translate_nocase(
                                &raw const (*this).__traits,
                                *(*__s).__current.offset(__i),
                            )
                        {
                            jump = 1;
                            continue 'case;
                        }
                    }
                    (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
                    (*__s).__current = (*__s).__current.offset(len);
                    (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
                } else {
                    (*__s).__do = __state::REJECT;
                    (*__s).__node = std::ptr::null::<__node>();
                }
            } else {
                jump = 0;
                (*__s).__do = __state::REJECT;
                (*__s).__node = std::ptr::null::<__node>();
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
    type_info: std::ptr::null(),
    slots: BackRefIcaseVtable {
        destroy: __back_ref_icase::destroy,
        delete: |p0| unsafe {
            __back_ref_icase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __back_ref_icase::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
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

impl __back_ref_collate {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const BACK_REF_COLLATE_VTABLE.0.0.slots as *const rt::Table;
        regex_traits::destroy(&raw mut (*this).__traits);
        __owns_one_state::destroy(this as *mut __owns_one_state);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __traits: *const regex_traits, __mexp: u32, __s: *mut __node) {
        *(this as *mut __owns_one_state) = __owns_one_state::new(__s);
        *(this as *mut *const rt::Table) = &raw const BACK_REF_COLLATE_VTABLE.0.0.slots as *const rt::Table;
        regex_traits::construct_copy(&raw mut (*this).__traits, __traits);
        (*this).__mexp = __mexp;
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        let mut jump: i32 = 0;
        let sm = VectorCsubMatch::index(&raw mut (*__s).__sub_matches, (*this).__mexp.wrapping_sub(1) as usize);
        'case: loop {
            if jump == 0 && (*sm).matched {
                let len: isize = rt::ptr_diff((*sm).base.second, (*sm).base.first);
                if rt::ptr_diff((*__s).__last, (*__s).__current) >= len {
                    for __i in 0..len {
                        if regex_traits::translate(&raw const (*this).__traits, *(*sm).base.first.offset(__i))
                            != regex_traits::translate(&raw const (*this).__traits, *(*__s).__current.offset(__i))
                        {
                            jump = 1;
                            continue 'case;
                        }
                    }
                    (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
                    (*__s).__current = (*__s).__current.offset(len);
                    (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
                } else {
                    (*__s).__do = __state::REJECT;
                    (*__s).__node = std::ptr::null::<__node>();
                }
            } else {
                jump = 0;
                (*__s).__do = __state::REJECT;
                (*__s).__node = std::ptr::null::<__node>();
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
    type_info: std::ptr::null(),
    slots: BackRefCollateVtable {
        destroy: __back_ref_collate::destroy,
        delete: |p0| unsafe {
            __back_ref_collate::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __back_ref_collate::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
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

impl __word_boundary {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WORD_BOUNDARY_VTABLE.0.0.slots as *const rt::Table;
        regex_traits::destroy(&raw mut (*this).__traits);
        __owns_one_state::destroy(this as *mut __owns_one_state);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __traits: *const regex_traits, __invert: bool, __s: *mut __node) {
        *(this as *mut __owns_one_state) = __owns_one_state::new(__s);
        *(this as *mut *const rt::Table) = &raw const WORD_BOUNDARY_VTABLE.0.0.slots as *const rt::Table;
        regex_traits::construct_copy(&raw mut (*this).__traits, __traits);
        (*this).__invert = __invert;
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        let mut is_word_b = false;
        if (*__s).__first != (*__s).__last {
            if (*__s).__current == (*__s).__last {
                if bitand_match_flag_type((*__s).__flags, MATCH_NOT_EOW) == 0 {
                    let c = *(*__s).__current.offset(-1);
                    is_word_b =
                        c as u8 == b'_' || regex_traits::isctype(&raw const (*this).__traits, c, ctype_base::ALNUM);
                }
            } else if (*__s).__current == (*__s).__first
                && bitand_match_flag_type((*__s).__flags, MATCH_PREV_AVAIL) == 0
            {
                if bitand_match_flag_type((*__s).__flags, MATCH_NOT_BOW) == 0 {
                    let c = *(*__s).__current;
                    is_word_b =
                        c as u8 == b'_' || regex_traits::isctype(&raw const (*this).__traits, c, ctype_base::ALNUM);
                }
            } else {
                let c1 = *(*__s).__current.offset(-1);
                let c2 = *(*__s).__current;
                let is_c1_b =
                    c1 as u8 == b'_' || regex_traits::isctype(&raw const (*this).__traits, c1, ctype_base::ALNUM);
                let is_c2_b =
                    c2 as u8 == b'_' || regex_traits::isctype(&raw const (*this).__traits, c2, ctype_base::ALNUM);
                is_word_b = is_c1_b != is_c2_b;
            }
        }
        if is_word_b != (*this).__invert {
            (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
            (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
        } else {
            (*__s).__do = __state::REJECT;
            (*__s).__node = std::ptr::null::<__node>();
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
    type_info: std::ptr::null(),
    slots: WordBoundaryVtable {
        destroy: __word_boundary::destroy,
        delete: |p0| unsafe {
            __word_boundary::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __word_boundary::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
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

impl __l_anchor_multiline {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __owns_one_state::destroy(this as *mut __owns_one_state); }

    #[inline]
    pub unsafe fn new(__multiline: bool, __s: *mut __node) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s), __multiline };
        *(&raw mut this as *mut *const rt::Table) = &raw const L_ANCHOR_MULTILINE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        if (*__s).__at_first
            && (*__s).__current == (*__s).__first
            && bitand_match_flag_type((*__s).__flags, MATCH_NOT_BOL) == 0
        {
            (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
            (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
        } else if (*this).__multiline && !(*__s).__at_first && __is_eol(*prev::<*const i8>((*__s).__current)) {
            (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
            (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
        } else {
            (*__s).__do = __state::REJECT;
            (*__s).__node = std::ptr::null::<__node>();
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
    type_info: std::ptr::null(),
    slots: LAnchorMultilineVtable {
        destroy: __l_anchor_multiline::destroy,
        delete: |p0| unsafe {
            __l_anchor_multiline::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __l_anchor_multiline::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
    },
},));

// __r_anchor

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __r_anchor_multiline {
    pub base: __owns_one_state,
    pub __multiline: bool,
}

impl __r_anchor_multiline {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __owns_one_state::destroy(this as *mut __owns_one_state); }

    #[inline]
    pub unsafe fn new(__multiline: bool, __s: *mut __node) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s), __multiline };
        *(&raw mut this as *mut *const rt::Table) = &raw const R_ANCHOR_MULTILINE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        if (*__s).__current == (*__s).__last && bitand_match_flag_type((*__s).__flags, MATCH_NOT_EOL) == 0 {
            (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
            (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
        } else if (*this).__multiline && __is_eol(*(*__s).__current) {
            (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
            (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
        } else {
            (*__s).__do = __state::REJECT;
            (*__s).__node = std::ptr::null::<__node>();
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
    type_info: std::ptr::null(),
    slots: RAnchorMultilineVtable {
        destroy: __r_anchor_multiline::destroy,
        delete: |p0| unsafe {
            __r_anchor_multiline::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __r_anchor_multiline::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
    },
},));

// __match_any

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_any {
    pub base: __owns_one_state,
}

impl __match_any {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __owns_one_state::destroy(this as *mut __owns_one_state); }

    #[inline]
    pub unsafe fn new(__s: *mut __node) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s) };
        *(&raw mut this as *mut *const rt::Table) = &raw const MATCH_ANY_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        if (*__s).__current != (*__s).__last && *(*__s).__current != 0 {
            (*__s).__do = __state::ACCEPT_AND_CONSUME;
            (*__s).__current = (*__s).__current.add(1);
            (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
        } else {
            (*__s).__do = __state::REJECT;
            (*__s).__node = std::ptr::null::<__node>();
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
    type_info: std::ptr::null(),
    slots: MatchAnyVtable {
        destroy: __match_any::destroy,
        delete: |p0| unsafe {
            __match_any::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __match_any::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
    },
},));

// __match_any_but_newline

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_any_but_newline {
    pub base: __owns_one_state,
}

impl __match_any_but_newline {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __owns_one_state::destroy(this as *mut __owns_one_state); }

    #[inline]
    pub unsafe fn new(__s: *mut __node) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const MATCH_ANY_BUT_NEWLINE_VTABLE.0.0.slots as *const rt::Table;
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
        type_info: std::ptr::null(),
        slots: MatchAnyButNewlineVtable {
            destroy: __match_any_but_newline::destroy,
            delete: |p0| unsafe {
                __match_any_but_newline::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: |p0, p1| unsafe { __exec(p0, p1) },
            __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
        },
    },));

// __match_char

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_char {
    pub base: __owns_one_state,
    pub __c: i8,
}

impl __match_char {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __owns_one_state::destroy(this as *mut __owns_one_state); }

    #[inline]
    pub unsafe fn new(__c: i8, __s: *mut __node) -> Self {
        let mut this = Self { base: __owns_one_state::new(__s), __c };
        *(&raw mut this as *mut *const rt::Table) = &raw const MATCH_CHAR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        if (*__s).__current != (*__s).__last && *(*__s).__current == (*this).__c {
            (*__s).__do = __state::ACCEPT_AND_CONSUME;
            (*__s).__current = (*__s).__current.add(1);
            (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
        } else {
            (*__s).__do = __state::REJECT;
            (*__s).__node = std::ptr::null::<__node>();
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
    type_info: std::ptr::null(),
    slots: MatchCharVtable {
        destroy: __match_char::destroy,
        delete: |p0| unsafe {
            __match_char::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __match_char::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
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

impl __match_char_icase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MATCH_CHAR_ICASE_VTABLE.0.0.slots as *const rt::Table;
        regex_traits::destroy(&raw mut (*this).__traits);
        __owns_one_state::destroy(this as *mut __owns_one_state);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __traits: *const regex_traits, __c: i8, __s: *mut __node) {
        *(this as *mut __owns_one_state) = __owns_one_state::new(__s);
        *(this as *mut *const rt::Table) = &raw const MATCH_CHAR_ICASE_VTABLE.0.0.slots as *const rt::Table;
        regex_traits::construct_copy(&raw mut (*this).__traits, __traits);
        (*this).__c = regex_traits::translate_nocase(__traits, __c);
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        if (*__s).__current != (*__s).__last
            && regex_traits::translate_nocase(&raw const (*this).__traits, *(*__s).__current) == (*this).__c
        {
            (*__s).__do = __state::ACCEPT_AND_CONSUME;
            (*__s).__current = (*__s).__current.add(1);
            (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
        } else {
            (*__s).__do = __state::REJECT;
            (*__s).__node = std::ptr::null::<__node>();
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
    type_info: std::ptr::null(),
    slots: MatchCharIcaseVtable {
        destroy: __match_char_icase::destroy,
        delete: |p0| unsafe {
            __match_char_icase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __match_char_icase::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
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

impl __match_char_collate {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MATCH_CHAR_COLLATE_VTABLE.0.0.slots as *const rt::Table;
        regex_traits::destroy(&raw mut (*this).__traits);
        __owns_one_state::destroy(this as *mut __owns_one_state);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __traits: *const regex_traits, __c: i8, __s: *mut __node) {
        *(this as *mut __owns_one_state) = __owns_one_state::new(__s);
        *(this as *mut *const rt::Table) = &raw const MATCH_CHAR_COLLATE_VTABLE.0.0.slots as *const rt::Table;
        regex_traits::construct_copy(&raw mut (*this).__traits, __traits);
        (*this).__c = regex_traits::translate(__traits, __c);
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        if (*__s).__current != (*__s).__last
            && regex_traits::translate(&raw const (*this).__traits, *(*__s).__current) == (*this).__c
        {
            (*__s).__do = __state::ACCEPT_AND_CONSUME;
            (*__s).__current = (*__s).__current.add(1);
            (*__s).__node = __has_one_state::first(&raw const (*this).base.base);
        } else {
            (*__s).__do = __state::REJECT;
            (*__s).__node = std::ptr::null::<__node>();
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
    type_info: std::ptr::null(),
    slots: MatchCharCollateVtable {
        destroy: __match_char_collate::destroy,
        delete: |p0| unsafe {
            __match_char_collate::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __match_char_collate::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
    },
},));

// __bracket_expression

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bracket_expression {
    pub base: __owns_one_state,
    pub __traits: regex_traits,
    pub __chars: VectorI8Allocator,
    pub __neg_chars: VectorI8Allocator,
    pub __ranges: VectorStringPairAllocatorString,
    pub __digraphs: VectorI8PairAllocator,
    pub __equivalences: VectorStringAllocator,
    pub __mask: u16,
    pub __neg_mask: u16,
    pub __negate: bool,
    pub __icase: bool,
    pub __collate: bool,
    pub __might_have_digraph: bool,
}

impl __bracket_expression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const BRACKET_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        VectorStringAllocator::destroy_2(&raw mut (*this).__equivalences);
        VectorI8PairAllocator::destroy(&raw mut (*this).__digraphs);
        VectorStringPairAllocatorString::destroy_5(&raw mut (*this).__ranges);
        VectorI8Allocator::destroy(&raw mut (*this).__neg_chars);
        VectorI8Allocator::destroy(&raw mut (*this).__chars);
        regex_traits::destroy(&raw mut (*this).__traits);
        __owns_one_state::destroy(this as *mut __owns_one_state);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __traits: *const regex_traits,
        __s: *mut __node,
        __negate: bool,
        __icase: bool,
        __collate: bool,
    ) {
        *(this as *mut __owns_one_state) = __owns_one_state::new(__s);
        *(this as *mut *const rt::Table) = &raw const BRACKET_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        regex_traits::construct_copy(&raw mut (*this).__traits, __traits);
        (*this).__chars = VectorI8Allocator::new();
        (*this).__neg_chars = VectorI8Allocator::new();
        (*this).__ranges = VectorStringPairAllocatorString::new();
        (*this).__digraphs = VectorI8PairAllocator::new();
        (*this).__equivalences = VectorStringAllocator::new();
        (*this).__mask = 0;
        (*this).__neg_mask = 0;
        (*this).__negate = __negate;
        (*this).__icase = __icase;
        (*this).__collate = __collate;
        (*this).__might_have_digraph = {
            rt::temp!(t, locale);
            rt::temp!(t_2, basic_string<i8>);
            name_2(t_2.p(), {
                regex_traits::getloc(t.p(), &raw const (*this).__traits);
                t.live()
            });
            !eq_str(t_2.live(), c"C".as_ptr())
        };
    }

    #[inline]
    pub unsafe fn __add_char(this: *mut Self, __c: i8) {
        if (*this).__icase {
            VectorI8Allocator::push_back_move_move_4(
                &raw mut (*this).__chars,
                regex_traits::translate_nocase(&raw const (*this).__traits, __c),
            );
        } else if (*this).__collate {
            VectorI8Allocator::push_back_move_move_4(
                &raw mut (*this).__chars,
                regex_traits::translate(&raw const (*this).__traits, __c),
            );
        } else {
            VectorI8Allocator::push_back_3(&raw mut (*this).__chars, __c);
        }
    }

    #[inline]
    pub unsafe fn __add_neg_char(this: *mut Self, __c: i8) {
        if (*this).__icase {
            VectorI8Allocator::push_back_move_move_4(
                &raw mut (*this).__neg_chars,
                regex_traits::translate_nocase(&raw const (*this).__traits, __c),
            );
        } else if (*this).__collate {
            VectorI8Allocator::push_back_move_move_4(
                &raw mut (*this).__neg_chars,
                regex_traits::translate(&raw const (*this).__traits, __c),
            );
        } else {
            VectorI8Allocator::push_back_3(&raw mut (*this).__neg_chars, __c);
        }
    }

    #[inline]
    pub unsafe fn __add_range(this: *mut Self, __b: *mut basic_string<i8>, __e: *mut basic_string<i8>) {
        if (*this).__collate {
            if (*this).__icase {
                let mut i: usize = 0;
                while i < <basic_string<i8>>::size(__b) {
                    *<basic_string<i8>>::index_mut(__b, i) = regex_traits::translate_nocase(
                        &raw const (*this).__traits,
                        *<basic_string<i8>>::index_mut(__b, i),
                    );
                    i += 1;
                }
                let mut i_2: usize = 0;
                while i_2 < <basic_string<i8>>::size(__e) {
                    *<basic_string<i8>>::index_mut(__e, i_2) = regex_traits::translate_nocase(
                        &raw const (*this).__traits,
                        *<basic_string<i8>>::index_mut(__e, i_2),
                    );
                    i_2 += 1;
                }
            } else {
                let mut i: usize = 0;
                while i < <basic_string<i8>>::size(__b) {
                    *<basic_string<i8>>::index_mut(__b, i) =
                        regex_traits::translate(&raw const (*this).__traits, *<basic_string<i8>>::index_mut(__b, i));
                    i += 1;
                }
                let mut i_2: usize = 0;
                while i_2 < <basic_string<i8>>::size(__e) {
                    *<basic_string<i8>>::index_mut(__e, i_2) =
                        regex_traits::translate(&raw const (*this).__traits, *<basic_string<i8>>::index_mut(__e, i_2));
                    i_2 += 1;
                }
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, PairStringBasicStringConstStringBasicStringConst);
                make_pair_move_2::<basic_string<i8>, basic_string<i8>, *mut basic_string<i8>>(
                    t_3.p(),
                    {
                        regex_traits::transform::<__wrap_iter<*mut i8>, ()>(
                            t.p(),
                            &raw const (*this).__traits,
                            <basic_string<i8>>::begin(__b),
                            <basic_string<i8>>::end(__b),
                        );
                        t.live()
                    },
                    {
                        regex_traits::transform::<__wrap_iter<*mut i8>, ()>(
                            t_2.p(),
                            &raw const (*this).__traits,
                            <basic_string<i8>>::begin(__e),
                            <basic_string<i8>>::end(__e),
                        );
                        t_2.live()
                    },
                );
                VectorStringPairAllocatorString::push_back_move_move_7(&raw mut (*this).__ranges, t_3.live());
            }
        } else {
            if <basic_string<i8>>::size(__b) != 1
                || <basic_string<i8>>::size(__e) != 1
                || CharTraitsI8::lt(*<basic_string<i8>>::index_mut(__e, 0), *<basic_string<i8>>::index_mut(__b, 0))
            {
                __throw_regex_error();
            }
            if (*this).__icase {
                *<basic_string<i8>>::index_mut(__b, 0) =
                    regex_traits::translate_nocase(&raw const (*this).__traits, *<basic_string<i8>>::index_mut(__b, 0));
                *<basic_string<i8>>::index_mut(__e, 0) =
                    regex_traits::translate_nocase(&raw const (*this).__traits, *<basic_string<i8>>::index_mut(__e, 0));
            }
            {
                rt::temp!(t, PairStringBasicStringConstStringBasicStringConst);
                make_pair_move_2::<basic_string<i8>, basic_string<i8>, *mut basic_string<i8>>(t.p(), __b, __e);
                VectorStringPairAllocatorString::push_back_move_move_7(&raw mut (*this).__ranges, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn __add_digraph(this: *mut Self, __c1: i8, __c2: i8) {
        if (*this).__icase {
            VectorI8PairAllocator::push_back_move_move(
                &raw mut (*this).__digraphs,
                make_pair::<i8, i8>(
                    regex_traits::translate_nocase(&raw const (*this).__traits, __c1),
                    regex_traits::translate_nocase(&raw const (*this).__traits, __c2),
                ),
            );
        } else if (*this).__collate {
            VectorI8PairAllocator::push_back_move_move(
                &raw mut (*this).__digraphs,
                make_pair::<i8, i8>(
                    regex_traits::translate(&raw const (*this).__traits, __c1),
                    regex_traits::translate(&raw const (*this).__traits, __c2),
                ),
            );
        } else {
            VectorI8PairAllocator::push_back_move_move(&raw mut (*this).__digraphs, make_pair::<i8, i8>(__c1, __c2));
        }
    }

    #[inline]
    pub unsafe fn __add_equivalence(this: *mut Self, __s: *const basic_string<i8>) {
        VectorStringAllocator::push_back_string_basic_string_2(&raw mut (*this).__equivalences, __s);
    }

    #[inline]
    pub unsafe fn __add_class(this: *mut Self, __mask: u16) { (*this).__mask |= __mask; }

    #[inline]
    pub unsafe fn __add_neg_class(this: *mut Self, __mask: u16) { (*this).__neg_mask |= __mask; }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        let mut found = false;
        let mut consumed: u32 = 0;
        '__exit: {
            if (*__s).__current != (*__s).__last {
                consumed = consumed.wrapping_add(1);
                if (*this).__might_have_digraph {
                    let next = iterator::next::<*const i8>((*__s).__current, 1);
                    if next != (*__s).__last {
                        let mut ch2 = pair::<i8, i8>::with_t1(*(*__s).__current, *next);
                        if (*this).__icase {
                            ch2.first = regex_traits::translate_nocase(&raw const (*this).__traits, ch2.first);
                            ch2.second = regex_traits::translate_nocase(&raw const (*this).__traits, ch2.second);
                        } else if (*this).__collate {
                            ch2.first = regex_traits::translate(&raw const (*this).__traits, ch2.first);
                            ch2.second = regex_traits::translate(&raw const (*this).__traits, ch2.second);
                        }
                        if {
                            rt::temp!(t, basic_string<i8>);
                            regex_traits::lookup_collatename::<*mut i8>(
                                t.p(),
                                &raw const (*this).__traits,
                                &raw mut ch2.first,
                                (&raw mut ch2.first).add(2),
                            );
                            !<basic_string<i8>>::empty(t.live())
                        } {
                            // __ch2 is a digraph in this locale
                            consumed = consumed.wrapping_add(1);
                            for __i in 0..VectorI8PairAllocator::size(&raw const (*this).__digraphs) {
                                if eq_i8(ch2, *VectorI8PairAllocator::index_const(&raw const (*this).__digraphs, __i)) {
                                    found = true;
                                    break '__exit;
                                }
                            }
                            if (*this).__collate && !VectorStringPairAllocatorString::empty(&raw const (*this).__ranges)
                            {
                                let mut s2 = rt::room!(basic_string<i8>);
                                regex_traits::transform::<*mut i8, CharTraitsI8>(
                                    &raw mut s2,
                                    &raw const (*this).__traits,
                                    &raw mut ch2.first,
                                    (&raw mut ch2.first).add(2),
                                );
                                let _s2 = rt::guard(&raw mut s2);
                                for __i in 0..VectorStringPairAllocatorString::size(&raw const (*this).__ranges) {
                                    if le_2(
                                        cmp(
                                            &raw const (*VectorStringPairAllocatorString::index_const(
                                                &raw const (*this).__ranges,
                                                __i,
                                            ))
                                            .first,
                                            &raw const s2,
                                        ),
                                        CmpUnspecifiedParam { _empty: 0 },
                                    ) && le_2(
                                        cmp(
                                            &raw const s2,
                                            &raw const (*VectorStringPairAllocatorString::index_const(
                                                &raw const (*this).__ranges,
                                                __i,
                                            ))
                                            .second,
                                        ),
                                        CmpUnspecifiedParam { _empty: 0 },
                                    ) {
                                        found = true;
                                        break '__exit;
                                    }
                                }
                            }
                            if !VectorStringAllocator::empty(&raw const (*this).__equivalences) {
                                let mut s2 = rt::room!(basic_string<i8>);
                                regex_traits::transform_primary::<*mut i8, CharTraitsI8>(
                                    &raw mut s2,
                                    &raw const (*this).__traits,
                                    &raw mut ch2.first,
                                    (&raw mut ch2.first).add(2),
                                );
                                let _s2 = rt::guard(&raw mut s2);
                                for __i in 0..VectorStringAllocator::size(&raw const (*this).__equivalences) {
                                    if string::eq(
                                        &raw const s2,
                                        VectorStringAllocator::index_const(&raw const (*this).__equivalences, __i),
                                    ) {
                                        found = true;
                                        break '__exit;
                                    }
                                }
                            }
                            if regex_traits::isctype(&raw const (*this).__traits, ch2.first, (*this).__mask)
                                && regex_traits::isctype(&raw const (*this).__traits, ch2.second, (*this).__mask)
                            {
                                found = true;
                                break '__exit;
                            }
                            if !regex_traits::isctype(&raw const (*this).__traits, ch2.first, (*this).__neg_mask)
                                && !regex_traits::isctype(&raw const (*this).__traits, ch2.second, (*this).__neg_mask)
                            {
                                found = true;
                                break '__exit;
                            }
                            break '__exit;
                        }
                    }
                }
                // test *__s.__current_ as not a digraph
                let mut ch = *(*__s).__current;
                if (*this).__icase {
                    ch = regex_traits::translate_nocase(&raw const (*this).__traits, ch);
                } else if (*this).__collate {
                    ch = regex_traits::translate(&raw const (*this).__traits, ch);
                }
                for __i in 0..VectorI8Allocator::size(&raw const (*this).__chars) {
                    if ch == *VectorI8Allocator::index_const(&raw const (*this).__chars, __i) {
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
                if !((*this).__neg_mask == 0 && VectorI8Allocator::empty(&raw const (*this).__neg_chars)) {
                    let in_neg_mask = regex_traits::isctype(&raw const (*this).__traits, ch, (*this).__neg_mask);
                    let in_neg_chars = !eq_wrap_iter_wrap_iter::<i8>(
                        find_str___wrap_iter(
                            VectorI8Allocator::begin_const(&raw const (*this).__neg_chars),
                            VectorI8Allocator::end_const(&raw const (*this).__neg_chars),
                            ch,
                        ),
                        VectorI8Allocator::end_const(&raw const (*this).__neg_chars),
                    );
                    if !(in_neg_mask || in_neg_chars) {
                        found = true;
                        break '__exit;
                    }
                }
                if !VectorStringPairAllocatorString::empty(&raw const (*this).__ranges) {
                    let mut s2 = rt::room!(basic_string<i8>);
                    if (*this).__collate {
                        regex_traits::transform::<*mut i8, CharTraitsI8>(
                            &raw mut s2,
                            &raw const (*this).__traits,
                            &raw mut ch,
                            (&raw mut ch).add(1),
                        );
                    } else {
                        <basic_string<i8>>::construct_with_n(&raw mut s2, 1, ch, rt::zeroed!(allocator<i8>));
                    }
                    let _s2 = rt::guard(&raw mut s2);
                    for __i in 0..VectorStringPairAllocatorString::size(&raw const (*this).__ranges) {
                        if le_2(
                            cmp(
                                &raw const (*VectorStringPairAllocatorString::index_const(
                                    &raw const (*this).__ranges,
                                    __i,
                                ))
                                .first,
                                &raw const s2,
                            ),
                            CmpUnspecifiedParam { _empty: 0 },
                        ) && le_2(
                            cmp(
                                &raw const s2,
                                &raw const (*VectorStringPairAllocatorString::index_const(
                                    &raw const (*this).__ranges,
                                    __i,
                                ))
                                .second,
                            ),
                            CmpUnspecifiedParam { _empty: 0 },
                        ) {
                            found = true;
                            break '__exit;
                        }
                    }
                }
                if !VectorStringAllocator::empty(&raw const (*this).__equivalences) {
                    let mut s2 = rt::room!(basic_string<i8>);
                    regex_traits::transform_primary::<*mut i8, CharTraitsI8>(
                        &raw mut s2,
                        &raw const (*this).__traits,
                        &raw mut ch,
                        (&raw mut ch).add(1),
                    );
                    let _s2 = rt::guard(&raw mut s2);
                    for __i in 0..VectorStringAllocator::size(&raw const (*this).__equivalences) {
                        if string::eq(
                            &raw const s2,
                            VectorStringAllocator::index_const(&raw const (*this).__equivalences, __i),
                        ) {
                            found = true;
                            break '__exit;
                        }
                    }
                }
                if regex_traits::isctype(&raw const (*this).__traits, ch, (*this).__mask) {
                    found = true;
                }
            } else {
                found = (*this).__negate; // force reject
            }
        }
        if found != (*this).__negate {
            (*__s).__do = __state::ACCEPT_AND_CONSUME;
            (*__s).__current = (*__s).__current.offset(consumed as isize);
            (*__s).__node = __has_one_state::first(this as *const __has_one_state);
        } else {
            (*__s).__do = __state::REJECT;
            (*__s).__node = std::ptr::null::<__node>();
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
        type_info: std::ptr::null(),
        slots: BracketExpressionVtable {
            destroy: __bracket_expression::destroy,
            delete: |p0| unsafe {
                __bracket_expression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: __bracket_expression::__exec,
            __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_regex {
    pub __traits: regex_traits,
    pub __flags: syntax_option_type,
    pub __marked_count: u32,
    pub __loop_count: u32,
    pub __open_count: i32,
    pub __start: shared_ptr<__empty_state>,
    pub __end: *mut __owns_one_state,
}

impl basic_regex {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        regex_traits::construct_copy(&raw mut (*this).__traits, &raw const (*p1).__traits);
        (*this).__flags = (*p1).__flags;
        (*this).__marked_count = (*p1).__marked_count;
        (*this).__loop_count = (*p1).__loop_count;
        (*this).__open_count = (*p1).__open_count;
        (*this).__start = <shared_ptr<__empty_state>>::new_copy((*p1).__start);
        (*this).__end = (*p1).__end;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<__empty_state>>::destroy(&raw mut (*this).__start);
        regex_traits::destroy(&raw mut (*this).__traits);
    }

    pub const ECMA_SCRIPT: syntax_option_type = ECMA_SCRIPT;

    pub const BASIC: syntax_option_type = BASIC;

    pub const EXTENDED: syntax_option_type = EXTENDED;

    pub const AWK: syntax_option_type = AWK;

    pub const GREP: syntax_option_type = GREP;

    pub const EGREP: syntax_option_type = EGREP;

    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        regex_traits::construct(&raw mut (*this).__traits);
        (*this).__flags = ECMA_SCRIPT;
        (*this).__marked_count = 0;
        (*this).__loop_count = 0;
        (*this).__open_count = 0;
        (*this).__start = <shared_ptr<__empty_state>>::new();
        (*this).__end = std::ptr::null_mut::<__owns_one_state>();
    }

    #[inline]
    pub unsafe fn construct_with_p(this: *mut Self, __p: *const i8, __f: syntax_option_type) {
        regex_traits::construct(&raw mut (*this).__traits);
        (*this).__flags = __f;
        (*this).__marked_count = 0;
        (*this).__loop_count = 0;
        (*this).__open_count = 0;
        (*this).__start = <shared_ptr<__empty_state>>::new();
        (*this).__end = std::ptr::null_mut::<__owns_one_state>();
        Self::__init_str(this, __p, __p.add(regex_traits::length(__p)));
    }

    /// const operations:
    #[inline]
    pub unsafe fn mark_count(this: *const Self) -> u32 { (*this).__marked_count }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> syntax_option_type { (*this).__flags }

    #[inline]
    pub unsafe fn __loop_count(this: *const Self) -> u32 { (*this).__loop_count }

    #[inline]
    pub unsafe fn __use_multiline(this: *const Self) -> bool {
        __get_grammar((*this).__flags) == 512 && bitand((*this).__flags, 1024) != 0
    }

    #[inline]
    pub unsafe fn __push_greedy_inf_repeat(
        this: *mut Self,
        __min: usize,
        __s: *mut __owns_one_state,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) {
        Self::__push_loop(this, __min, usize::MAX, __s, __mexp_begin as usize, __mexp_end as usize, true);
    }

    #[inline]
    pub unsafe fn __push_nongreedy_inf_repeat(
        this: *mut Self,
        __min: usize,
        __s: *mut __owns_one_state,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) {
        Self::__push_loop(this, __min, usize::MAX, __s, __mexp_begin as usize, __mexp_end as usize, false);
    }

    pub unsafe fn __init_str(this: *mut Self, __first: *const i8, __last: *const i8) {
        if __get_grammar((*this).__flags) == 0 {
            bitor_assign(&raw mut (*this).__flags, ECMA_SCRIPT);
        }
        let temp = Self::__parse::<*const i8>(this, __first, __last);
        if temp != __last {
            __throw_regex_error();
        }
    }

    pub unsafe fn __parse<_ForwardIterator: Copy>(
        this: *mut Self,
        mut __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> _ForwardIterator
    where
        Self: ParseEcmaExp<_ForwardIterator>
            + ParseBasicRegExp<_ForwardIterator>
            + ParseExtendedRegExp<_ForwardIterator>
            + ParseGrep<_ForwardIterator>
            + ParseEgrep<_ForwardIterator>,
    {
        {
            rt::scoped!(
                UniquePtrI8Node,
                h = UniquePtrI8Node::with_p(rt::new_at(
                    rt::operator_new(size_of::<__end_state>()) as *mut __end_state,
                    __end_state::new()
                ) as *mut __node)
            );
            <shared_ptr<__empty_state>>::reset_with_p(
                &raw mut (*this).__start,
                rt::new_at(
                    rt::operator_new(size_of::<__empty_state>()) as *mut __empty_state,
                    __empty_state::new(h.get()),
                ),
            );
            UniquePtrI8Node::release(&raw mut h);
            (*this).__end = (*this).__start.get() as *mut __owns_one_state;
        }
        match __get_grammar((*this).__flags) {
            Self::ECMA_SCRIPT => {
                __first = <Self as ParseEcmaExp<_ForwardIterator>>::__parse_ecma_exp(this, __first, __last);
            }
            Self::BASIC => {
                __first = <Self as ParseBasicRegExp<_ForwardIterator>>::__parse_basic_reg_exp(this, __first, __last);
            }
            Self::EXTENDED | Self::AWK => {
                __first =
                    <Self as ParseExtendedRegExp<_ForwardIterator>>::__parse_extended_reg_exp(this, __first, __last);
            }
            Self::GREP => {
                __first = <Self as ParseGrep<_ForwardIterator>>::__parse_grep(this, __first, __last);
            }
            Self::EGREP => {
                __first = <Self as ParseEgrep<_ForwardIterator>>::__parse_egrep(this, __first, __last);
            }
            _ => {
                __throw_regex_error();
            }
        }
        __first
    }

    pub unsafe fn __parse_basic_reg_exp_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last {
            if *__first as u8 == b'^' {
                Self::__push_l_anchor(this);
                __first = __first.add(1);
            }
            if __first != __last {
                __first = Self::__parse_re_expression_str(this, __first, __last);
                if __first != __last {
                    let temp = next::<*const i8>(__first, 1);
                    if temp == __last && *__first as u8 == b'$' {
                        Self::__push_r_anchor(this);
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

    pub unsafe fn __parse_extended_reg_exp_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        let sa = (*this).__end;
        let mut temp = Self::__parse_ere_branch_str(this, __first, __last);
        if temp == __first {
            __throw_regex_error();
        }
        __first = temp;
        while __first != __last && *__first as u8 == b'|' {
            let sb = (*this).__end;
            __first = __first.add(1);
            temp = Self::__parse_ere_branch_str(this, __first, __last);
            if temp == __first {
                __throw_regex_error();
            }
            Self::__push_alternation(this, sa, sb);
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_ere_branch_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        let mut temp = Self::__parse_ere_expression_str(this, __first, __last);
        if temp == __first {
            __throw_regex_error();
        }
        loop {
            __first = temp;
            temp = Self::__parse_ere_expression_str(this, __first, __last);
            if temp == __first {
                break;
            }
        }
        __first
    }

    pub unsafe fn __parse_ere_expression_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        let e = (*this).__end;
        let mexp_begin = (*this).__marked_count;
        let mut temp = Self::__parse_one_char_or_coll_elem_ere_str(this, __first, __last);
        if temp == __first && temp != __last {
            match *temp as u8 {
                b'^' => {
                    Self::__push_l_anchor(this);
                    temp = temp.add(1);
                }
                b'$' => {
                    Self::__push_r_anchor(this);
                    temp = temp.add(1);
                }
                b'(' => {
                    Self::__push_begin_marked_subexpression(this);
                    let temp_count = (*this).__marked_count;
                    (*this).__open_count = (*this).__open_count.wrapping_add(1);
                    temp = temp.add(1);
                    temp = Self::__parse_extended_reg_exp_str(this, temp, __last);
                    if temp == __last || *temp as u8 != b')' {
                        __throw_regex_error();
                    }
                    Self::__push_end_marked_subexpression(this, temp_count);
                    (*this).__open_count = (*this).__open_count.wrapping_sub(1);
                    temp = temp.add(1);
                }
                _ => {}
            }
        }
        if temp != __first {
            temp = Self::__parse_ere_dupl_symbol_str(
                this,
                temp,
                __last,
                e,
                mexp_begin.wrapping_add(1),
                (*this).__marked_count.wrapping_add(1),
            );
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_re_expression_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        loop {
            let temp = Self::__parse_simple_re_str(this, __first, __last);
            if temp == __first {
                break;
            }
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_simple_re_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last {
            let e = (*this).__end;
            let mexp_begin = (*this).__marked_count;
            let temp = Self::__parse_nondupl_re_str(this, __first, __last);
            if temp != __first {
                __first = Self::__parse_re_dupl_symbol_str(
                    this,
                    temp,
                    __last,
                    e,
                    mexp_begin.wrapping_add(1),
                    (*this).__marked_count.wrapping_add(1),
                );
            }
        }
        __first
    }

    pub unsafe fn __parse_nondupl_re_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        let mut temp = __first;
        __first = Self::__parse_one_char_or_coll_elem_re_str(this, __first, __last);
        if temp == __first {
            temp = Self::__parse_back_open_paren_str(this, __first, __last);
            if temp != __first {
                Self::__push_begin_marked_subexpression(this);
                let temp_count = (*this).__marked_count;
                __first = Self::__parse_re_expression_str(this, temp, __last);
                temp = Self::__parse_back_close_paren_str(this, __first, __last);
                if temp == __first {
                    __throw_regex_error();
                }
                Self::__push_end_marked_subexpression(this, temp_count);
                __first = temp;
            } else {
                __first = Self::__parse_backref_str(this, __first, __last);
            }
        }
        __first
    }

    pub unsafe fn __parse_one_char_or_coll_elem_re_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        let mut temp = Self::__parse_ord_char_str(this, __first, __last);
        if temp == __first {
            temp = Self::__parse_quoted_char_str(this, __first, __last);
            if temp == __first {
                if temp != __last && *temp as u8 == b'.' {
                    Self::__push_match_any(this);
                    temp = temp.add(1);
                } else {
                    temp = Self::__parse_bracket_expression_str(this, __first, __last);
                }
            }
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_one_char_or_coll_elem_ere_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        let mut temp = Self::__parse_ord_char_ere_str(this, __first, __last);
        if temp == __first {
            temp = Self::__parse_quoted_char_ere_str(this, __first, __last);
            if temp == __first {
                if temp != __last && *temp as u8 == b'.' {
                    Self::__push_match_any(this);
                    temp = temp.add(1);
                } else {
                    temp = Self::__parse_bracket_expression_str(this, __first, __last);
                }
            }
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_back_open_paren_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last {
            let mut temp = next::<*const i8>(__first, 1);
            if temp != __last {
                if *__first == 92 && *temp as u8 == b'(' {
                    temp = temp.add(1);
                    __first = temp;
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_back_close_paren_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            let mut temp = next::<*const i8>(__first, 1);
            if temp != __last {
                if *__first == 92 && *temp as u8 == b')' {
                    temp = temp.add(1);
                    __first = temp;
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_back_open_brace_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last {
            let mut temp = next::<*const i8>(__first, 1);
            if temp != __last {
                if *__first == 92 && *temp as u8 == b'{' {
                    temp = temp.add(1);
                    __first = temp;
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_back_close_brace_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            let mut temp = next::<*const i8>(__first, 1);
            if temp != __last {
                if *__first == 92 && *temp as u8 == b'}' {
                    temp = temp.add(1);
                    __first = temp;
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_backref_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last {
            let mut temp = next::<*const i8>(__first, 1);
            if temp != __last && *__first == 92 && Self::__test_back_ref(this, *temp) {
                temp = temp.add(1);
                __first = temp;
            }
        }
        __first
    }

    pub unsafe fn __parse_ord_char_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last {
            let temp = next::<*const i8>(__first, 1);
            if temp == __last && *__first as u8 == b'$' {
                return __first;
            }
            // Not called inside a bracket
            if *__first as u8 == b'.' || *__first == 92 || *__first as u8 == b'[' {
                return __first;
            }
            Self::__push_char(this, *__first);
            __first = __first.add(1);
        }
        __first
    }

    pub unsafe fn __parse_ord_char_ere_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last {
            match *__first as u8 {
                b'^' | b'.' | b'[' | b'$' | b'(' | b'|' | b'*' | b'+' | b'?' | b'{' | b'\\' => {}
                b')' => {
                    if (*this).__open_count == 0 {
                        Self::__push_char(this, *__first);
                        __first = __first.add(1);
                    }
                }
                _ => {
                    Self::__push_char(this, *__first);
                    __first = __first.add(1);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_quoted_char_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last {
            let mut temp = next::<*const i8>(__first, 1);
            if temp != __last {
                if *__first == 92 {
                    match *temp as u8 {
                        b'^' | b'.' | b'*' | b'[' | b'$' | b'\\' => {
                            Self::__push_char(this, *temp);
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

    pub unsafe fn __parse_quoted_char_ere_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last {
            let mut temp = next::<*const i8>(__first, 1);
            if temp != __last {
                if *__first == 92 {
                    match *temp as u8 {
                        b'^' | b'.' | b'*' | b'[' | b'$' | b'\\' | b'(' | b')' | b'|' | b'+' | b'?' | b'{' | b'}' => {
                            Self::__push_char(this, *temp);
                            temp = temp.add(1);
                            __first = temp;
                        }
                        _ => {
                            if __get_grammar((*this).__flags) == 64 {
                                __first = __first.add(1);
                                __first = Self::__parse_awk_escape_str(
                                    this,
                                    __first,
                                    __last,
                                    std::ptr::null_mut::<basic_string<i8>>(),
                                );
                            } else if Self::__test_back_ref(this, *temp) {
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

    pub unsafe fn __parse_re_dupl_symbol_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __s: *mut __owns_one_state,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) -> *const i8 {
        if __first != __last {
            if *__first as u8 == b'*' {
                Self::__push_greedy_inf_repeat(this, 0, __s, __mexp_begin, __mexp_end);
                __first = __first.add(1);
            } else {
                let mut temp = Self::__parse_back_open_brace_str(this, __first, __last);
                if temp != __first {
                    let mut min: i32 = 0;
                    __first = temp;
                    temp = Self::__parse_dup_count_str(this, __first, __last, &raw mut min);
                    if temp == __first {
                        __throw_regex_error();
                    }
                    __first = temp;
                    if __first == __last {
                        __throw_regex_error();
                    }
                    if *__first as u8 != b',' {
                        temp = Self::__parse_back_close_brace_str(this, __first, __last);
                        if temp == __first {
                            __throw_regex_error();
                        }
                        Self::__push_loop(
                            this,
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
                        __first = Self::__parse_dup_count_str(this, __first, __last, &raw mut max);
                        temp = Self::__parse_back_close_brace_str(this, __first, __last);
                        if temp == __first {
                            __throw_regex_error();
                        }
                        if max == -1 {
                            Self::__push_greedy_inf_repeat(this, min as usize, __s, __mexp_begin, __mexp_end);
                        } else {
                            if max < min {
                                __throw_regex_error();
                            }
                            Self::__push_loop(
                                this,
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

    pub unsafe fn __parse_ere_dupl_symbol_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __s: *mut __owns_one_state,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) -> *const i8 {
        if __first != __last {
            let grammar = __get_grammar((*this).__flags);
            match *__first as u8 {
                b'*' => {
                    __first = __first.add(1);
                    if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                        __first = __first.add(1);
                        Self::__push_nongreedy_inf_repeat(this, 0, __s, __mexp_begin, __mexp_end);
                    } else {
                        Self::__push_greedy_inf_repeat(this, 0, __s, __mexp_begin, __mexp_end);
                    }
                }
                b'+' => {
                    __first = __first.add(1);
                    if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                        __first = __first.add(1);
                        Self::__push_nongreedy_inf_repeat(this, 1, __s, __mexp_begin, __mexp_end);
                    } else {
                        Self::__push_greedy_inf_repeat(this, 1, __s, __mexp_begin, __mexp_end);
                    }
                }
                b'?' => {
                    __first = __first.add(1);
                    if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                        __first = __first.add(1);
                        Self::__push_loop(this, 0, 1, __s, __mexp_begin as usize, __mexp_end as usize, false);
                    } else {
                        Self::__push_loop(this, 0, 1, __s, __mexp_begin as usize, __mexp_end as usize, true);
                    }
                }
                b'{' => {
                    let mut min: i32 = 0;
                    __first = __first.add(1);
                    let mut temp = Self::__parse_dup_count_str(this, __first, __last, &raw mut min);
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
                                Self::__push_loop(
                                    this,
                                    min as usize,
                                    min as usize,
                                    __s,
                                    __mexp_begin as usize,
                                    __mexp_end as usize,
                                    false,
                                );
                            } else {
                                Self::__push_loop(
                                    this,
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
                                    Self::__push_nongreedy_inf_repeat(
                                        this,
                                        min as usize,
                                        __s,
                                        __mexp_begin,
                                        __mexp_end,
                                    );
                                } else {
                                    Self::__push_greedy_inf_repeat(this, min as usize, __s, __mexp_begin, __mexp_end);
                                }
                            } else {
                                let mut max: i32 = -1;
                                temp = Self::__parse_dup_count_str(this, __first, __last, &raw mut max);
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
                                    Self::__push_loop(
                                        this,
                                        min as usize,
                                        max as usize,
                                        __s,
                                        __mexp_begin as usize,
                                        __mexp_end as usize,
                                        false,
                                    );
                                } else {
                                    Self::__push_loop(
                                        this,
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

    pub unsafe fn __parse_bracket_expression_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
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
            let ml = Self::__start_matching_list(this, negate);
            // __ml owned by *this
            if __first == __last {
                __throw_regex_error();
            }
            if __get_grammar((*this).__flags) != 512 && *__first as u8 == b']' {
                __bracket_expression::__add_char(ml, b']' as i8);
                __first = __first.add(1);
            }
            __first = Self::__parse_follow_list_str(this, __first, __last, ml);
            if __first == __last {
                __throw_regex_error();
            }
            if *__first as u8 == b'-' {
                __bracket_expression::__add_char(ml, b'-' as i8);
                __first = __first.add(1);
            }
            if __first == __last || *__first as u8 != b']' {
                __throw_regex_error();
            }
            __first = __first.add(1);
        }
        __first
    }

    pub unsafe fn __parse_follow_list_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __ml: *mut __bracket_expression,
    ) -> *const i8 {
        if __first != __last {
            loop {
                let temp = Self::__parse_expression_term_str(this, __first, __last, __ml);
                if temp == __first {
                    break;
                }
                __first = temp;
            }
        }
        __first
    }

    pub unsafe fn __parse_expression_term_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __ml: *mut __bracket_expression,
    ) -> *const i8 {
        if __first != __last && *__first as u8 != b']' {
            let mut temp = next::<*const i8>(__first, 1);
            rt::object!(basic_string<i8>, start_range = <basic_string<i8>>::construct());
            if temp != __last && *__first as u8 == b'[' {
                if *temp as u8 == b'=' {
                    temp = temp.add(1);
                    return Self::__parse_equivalence_class_str(this, temp, __last, __ml);
                } else if *temp as u8 == b':' {
                    temp = temp.add(1);
                    return Self::__parse_character_class_str(this, temp, __last, __ml);
                } else if *temp as u8 == b'.' {
                    temp = temp.add(1);
                    __first = Self::__parse_collating_symbol_str(this, temp, __last, start_range);
                }
            }
            let grammar = __get_grammar((*this).__flags);
            if <basic_string<i8>>::empty(start_range) {
                if (grammar == 512 || grammar == 64) && *__first == 92 {
                    if grammar == 512 {
                        __first = __first.add(1);
                        __first = Self::__parse_class_escape_str(this, __first, __last, start_range, __ml);
                    } else {
                        __first = __first.add(1);
                        __first = Self::__parse_awk_escape_str(this, __first, __last, start_range);
                    }
                } else {
                    <basic_string<i8>>::assign_c(start_range, *__first);
                    __first = __first.add(1);
                }
            }
            if __first != __last && *__first as u8 != b']' {
                temp = next::<*const i8>(__first, 1);
                if temp != __last && *__first as u8 == b'-' && *temp as u8 != b']' {
                    // parse a range
                    rt::object!(basic_string<i8>, end_range = <basic_string<i8>>::construct());
                    __first = temp;
                    temp = temp.add(1);
                    if temp != __last && *__first as u8 == b'[' && *temp as u8 == b'.' {
                        temp = temp.add(1);
                        __first = Self::__parse_collating_symbol_str(this, temp, __last, end_range);
                    } else if (grammar == 512 || grammar == 64) && *__first == 92 {
                        if grammar == 512 {
                            __first = __first.add(1);
                            __first = Self::__parse_class_escape_str(this, __first, __last, end_range, __ml);
                        } else {
                            __first = __first.add(1);
                            __first = Self::__parse_awk_escape_str(this, __first, __last, end_range);
                        }
                    } else {
                        <basic_string<i8>>::assign_c(end_range, *__first);
                        __first = __first.add(1);
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        <basic_string<i8>>::construct_move(t.p(), start_range);
                        __bracket_expression::__add_range(__ml, t.live(), {
                            <basic_string<i8>>::construct_move(t_2.p(), end_range);
                            t_2.live()
                        });
                    }
                } else if !<basic_string<i8>>::empty(start_range) {
                    if <basic_string<i8>>::size(start_range) == 1 {
                        __bracket_expression::__add_char(__ml, *<basic_string<i8>>::index_mut(start_range, 0));
                    } else {
                        __bracket_expression::__add_digraph(
                            __ml,
                            *<basic_string<i8>>::index_mut(start_range, 0),
                            *<basic_string<i8>>::index_mut(start_range, 1),
                        );
                    }
                }
            } else if !<basic_string<i8>>::empty(start_range) {
                if <basic_string<i8>>::size(start_range) == 1 {
                    __bracket_expression::__add_char(__ml, *<basic_string<i8>>::index_mut(start_range, 0));
                } else {
                    __bracket_expression::__add_digraph(
                        __ml,
                        *<basic_string<i8>>::index_mut(start_range, 0),
                        *<basic_string<i8>>::index_mut(start_range, 1),
                    );
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_class_escape_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __str: *mut basic_string<i8>,
        __ml: *mut __bracket_expression,
    ) -> *const i8 {
        if __first == __last {
            __throw_regex_error();
        }
        match *__first as u8 {
            0 => {
                <basic_string<i8>>::assign_c(__str, *__first);
                __first = __first.add(1);
                return __first;
            }
            b'b' => {
                <basic_string<i8>>::assign_c(__str, 8);
                __first = __first.add(1);
                return __first;
            }
            b'd' => {
                __bracket_expression::__add_class(__ml, ctype_base::DIGIT);
                __first = __first.add(1);
                return __first;
            }
            b'D' => {
                __bracket_expression::__add_neg_class(__ml, ctype_base::DIGIT);
                __first = __first.add(1);
                return __first;
            }
            b's' => {
                __bracket_expression::__add_class(__ml, ctype_base::SPACE);
                __first = __first.add(1);
                return __first;
            }
            b'S' => {
                __bracket_expression::__add_neg_class(__ml, ctype_base::SPACE);
                __first = __first.add(1);
                return __first;
            }
            b'w' => {
                __bracket_expression::__add_class(__ml, ctype_base::ALNUM);
                __bracket_expression::__add_char(__ml, b'_' as i8);
                __first = __first.add(1);
                return __first;
            }
            b'W' => {
                __bracket_expression::__add_neg_class(__ml, ctype_base::ALNUM);
                __bracket_expression::__add_neg_char(__ml, b'_' as i8);
                __first = __first.add(1);
                return __first;
            }
            _ => {}
        }
        __first = Self::__parse_character_escape_str(this, __first, __last, __str);
        __first
    }

    pub unsafe fn __parse_awk_escape_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __str: *mut basic_string<i8>,
    ) -> *const i8 {
        if __first == __last {
            __throw_regex_error();
        }
        match *__first as u8 {
            b'\\' | b'"' | b'/' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, *__first);
                } else {
                    Self::__push_char(this, *__first);
                }
                __first = __first.add(1);
                return __first;
            }
            b'a' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 7);
                } else {
                    Self::__push_char(this, 7);
                }
                __first = __first.add(1);
                return __first;
            }
            b'b' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 8);
                } else {
                    Self::__push_char(this, 8);
                }
                __first = __first.add(1);
                return __first;
            }
            b'f' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 0xC);
                } else {
                    Self::__push_char(this, 0xC);
                }
                __first = __first.add(1);
                return __first;
            }
            b'n' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 0xA);
                } else {
                    Self::__push_char(this, 0xA);
                }
                __first = __first.add(1);
                return __first;
            }
            b'r' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 0xD);
                } else {
                    Self::__push_char(this, 0xD);
                }
                __first = __first.add(1);
                return __first;
            }
            b't' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 9);
                } else {
                    Self::__push_char(this, 9);
                }
                __first = __first.add(1);
                return __first;
            }
            b'v' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 0xB);
                } else {
                    Self::__push_char(this, 0xB);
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
                <basic_string<i8>>::assign_c(__str, val as i8);
            } else {
                Self::__push_char(this, val as i8);
            }
        } else {
            __throw_regex_error();
        }
        __first
    }

    pub unsafe fn __parse_equivalence_class_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __ml: *mut __bracket_expression,
    ) -> *const i8 {
        // Found [=
        //   This means =] must exist
        let mut equal_close: [i8; 2] = [b'=' as i8, b']' as i8];
        let temp = search::<*const i8, *mut i8>(
            __first,
            __last,
            &raw mut equal_close as *mut i8,
            (&raw mut equal_close as *mut i8).add(2),
        );
        if temp == __last {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [= ... =]
        let mut collate_name = rt::room!(basic_string<i8>);
        regex_traits::lookup_collatename::<*const i8>(
            &raw mut collate_name,
            &raw const (*this).__traits,
            __first,
            temp,
        );
        let _collate_name = rt::guard(&raw mut collate_name);
        if <basic_string<i8>>::empty(&raw const collate_name) {
            __throw_regex_error();
        }
        let mut equiv_name = rt::room!(basic_string<i8>);
        regex_traits::transform_primary::<__wrap_iter<*mut i8>, ()>(
            &raw mut equiv_name,
            &raw const (*this).__traits,
            <basic_string<i8>>::begin(&raw mut collate_name),
            <basic_string<i8>>::end(&raw mut collate_name),
        );
        let _equiv_name = rt::guard(&raw mut equiv_name);
        if !<basic_string<i8>>::empty(&raw const equiv_name) {
            __bracket_expression::__add_equivalence(__ml, &raw const equiv_name);
        } else {
            match <basic_string<i8>>::size(&raw const collate_name) {
                1 => {
                    __bracket_expression::__add_char(__ml, *<basic_string<i8>>::index_mut(&raw mut collate_name, 0));
                }
                2 => {
                    __bracket_expression::__add_digraph(
                        __ml,
                        *<basic_string<i8>>::index_mut(&raw mut collate_name, 0),
                        *<basic_string<i8>>::index_mut(&raw mut collate_name, 1),
                    );
                }
                _ => {
                    __throw_regex_error();
                }
            }
        }
        __first = next::<*const i8>(temp, 2);
        __first
    }

    pub unsafe fn __parse_character_class_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __ml: *mut __bracket_expression,
    ) -> *const i8 {
        // Found [:
        //   This means :] must exist
        let mut colon_close: [i8; 2] = [b':' as i8, b']' as i8];
        let temp = search::<*const i8, *mut i8>(
            __first,
            __last,
            &raw mut colon_close as *mut i8,
            (&raw mut colon_close as *mut i8).add(2),
        );
        if temp == __last {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [: ... :]
        let class_type = regex_traits::lookup_classname::<*const i8>(
            &raw const (*this).__traits,
            __first,
            temp,
            bitand((*this).__flags, 1) != 0,
        );
        if class_type == 0 {
            __throw_regex_error();
        }
        __bracket_expression::__add_class(__ml, class_type);
        __first = next::<*const i8>(temp, 2);
        __first
    }

    pub unsafe fn __parse_collating_symbol_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __col_sym: *mut basic_string<i8>,
    ) -> *const i8 {
        // Found [.
        //   This means .] must exist
        let mut dot_close: [i8; 2] = [b'.' as i8, b']' as i8];
        let temp = search::<*const i8, *mut i8>(
            __first,
            __last,
            &raw mut dot_close as *mut i8,
            (&raw mut dot_close as *mut i8).add(2),
        );
        if temp == __last {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [. ... .]
        {
            rt::temp!(t, basic_string<i8>);
            regex_traits::lookup_collatename::<*const i8>(t.p(), &raw const (*this).__traits, __first, temp);
            <basic_string<i8>>::assign_move(__col_sym, t.live());
        }
        match <basic_string<i8>>::size(__col_sym) {
            1 | 2 => {}
            _ => {
                __throw_regex_error();
            }
        }
        __first = next::<*const i8>(temp, 2);
        __first
    }

    pub unsafe fn __parse_dup_count_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __c: *mut i32,
    ) -> *const i8 {
        if __first != __last {
            let mut val = regex_traits::value(&raw const (*this).__traits, *__first, 10);
            if val != -1 {
                *__c = val;
                __first = __first.add(1);
                while __first != __last && {
                    val = regex_traits::value(&raw const (*this).__traits, *__first, 10);
                    val
                } != -1
                {
                    if *__c >= i32::MAX / 10 {
                        __throw_regex_error();
                    }
                    *__c = (*__c).wrapping_mul(10);
                    *__c = (*__c).wrapping_add(val);
                    __first = __first.add(1);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_ecma_exp_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        let sa = (*this).__end;
        let mut temp = Self::__parse_alternative_str(this, __first, __last);
        if temp == __first {
            Self::__push_empty(this);
        }
        __first = temp;
        while __first != __last && *__first as u8 == b'|' {
            let sb = (*this).__end;
            __first = __first.add(1);
            temp = Self::__parse_alternative_str(this, __first, __last);
            if temp == __first {
                Self::__push_empty(this);
            }
            Self::__push_alternation(this, sa, sb);
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_alternative_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        loop {
            let temp = Self::__parse_term_str(this, __first, __last);
            if temp == __first {
                break;
            }
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_term_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        let mut temp = Self::__parse_assertion_str(this, __first, __last);
        if temp == __first {
            let e = (*this).__end;
            let mexp_begin = (*this).__marked_count;
            temp = Self::__parse_atom_str(this, __first, __last);
            if temp != __first {
                __first = Self::__parse_ere_dupl_symbol_str(
                    this,
                    temp,
                    __last,
                    e,
                    mexp_begin.wrapping_add(1),
                    (*this).__marked_count.wrapping_add(1),
                );
            }
        } else {
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_assertion_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last {
            match *__first as u8 {
                b'^' => {
                    Self::__push_l_anchor(this);
                    __first = __first.add(1);
                }
                b'$' => {
                    Self::__push_r_anchor(this);
                    __first = __first.add(1);
                }
                b'\\' => {
                    let mut temp = next::<*const i8>(__first, 1);
                    if temp != __last {
                        if *temp as u8 == b'b' {
                            Self::__push_word_boundary(this, false);
                            temp = temp.add(1);
                            __first = temp;
                        } else if *temp as u8 == b'B' {
                            Self::__push_word_boundary(this, true);
                            temp = temp.add(1);
                            __first = temp;
                        }
                    }
                }
                b'(' => {
                    let mut temp = next::<*const i8>(__first, 1);
                    if temp != __last && *temp as u8 == b'?' {
                        temp = temp.add(1);
                        if temp != __last {
                            match *temp as u8 {
                                b'=' => {
                                    rt::object!(exp = Self::construct());
                                    (*exp).__flags = (*this).__flags;
                                    temp = temp.add(1);
                                    temp = Self::__parse::<*const i8>(exp, temp, __last);
                                    let mexp = (*exp).__marked_count;
                                    Self::__push_lookahead(this, exp, false, (*this).__marked_count);
                                    (*this).__marked_count = (*this).__marked_count.wrapping_add(mexp);
                                    if temp == __last || *temp as u8 != b')' {
                                        __throw_regex_error();
                                    }
                                    temp = temp.add(1);
                                    __first = temp;
                                }
                                b'!' => {
                                    rt::object!(exp = Self::construct());
                                    (*exp).__flags = (*this).__flags;
                                    temp = temp.add(1);
                                    temp = Self::__parse::<*const i8>(exp, temp, __last);
                                    let mexp = (*exp).__marked_count;
                                    Self::__push_lookahead(this, exp, true, (*this).__marked_count);
                                    (*this).__marked_count = (*this).__marked_count.wrapping_add(mexp);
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

    pub unsafe fn __parse_atom_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last {
            match *__first as u8 {
                b'.' => {
                    Self::__push_match_any_but_newline(this);
                    __first = __first.add(1);
                }
                b'\\' => {
                    __first = Self::__parse_atom_escape_str(this, __first, __last);
                }
                b'[' => {
                    __first = Self::__parse_bracket_expression_str(this, __first, __last);
                }
                b'(' => {
                    __first = __first.add(1);
                    if __first == __last {
                        __throw_regex_error();
                    }
                    let mut temp = next::<*const i8>(__first, 1);
                    if temp != __last && *__first as u8 == b'?' && *temp as u8 == b':' {
                        (*this).__open_count = (*this).__open_count.wrapping_add(1);
                        temp = temp.add(1);
                        __first = Self::__parse_ecma_exp_str(this, temp, __last);
                        if __first == __last || *__first as u8 != b')' {
                            __throw_regex_error();
                        }
                        (*this).__open_count = (*this).__open_count.wrapping_sub(1);
                        __first = __first.add(1);
                    } else {
                        Self::__push_begin_marked_subexpression(this);
                        let temp_count = (*this).__marked_count;
                        (*this).__open_count = (*this).__open_count.wrapping_add(1);
                        __first = Self::__parse_ecma_exp_str(this, __first, __last);
                        if __first == __last || *__first as u8 != b')' {
                            __throw_regex_error();
                        }
                        Self::__push_end_marked_subexpression(this, temp_count);
                        (*this).__open_count = (*this).__open_count.wrapping_sub(1);
                        __first = __first.add(1);
                    }
                }
                b'*' | b'+' | b'?' | b'{' => {
                    __throw_regex_error();
                }
                _ => {
                    __first = Self::__parse_pattern_character_str(this, __first, __last);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_atom_escape_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last && *__first == 92 {
            let t1 = next::<*const i8>(__first, 1);
            if t1 == __last {
                __throw_regex_error();
            }
            let mut t2 = Self::__parse_decimal_escape_str(this, t1, __last);
            if t2 != t1 {
                __first = t2;
            } else {
                t2 = Self::__parse_character_class_escape_str(this, t1, __last);
                if t2 != t1 {
                    __first = t2;
                } else {
                    t2 = Self::__parse_character_escape_str(this, t1, __last, std::ptr::null_mut::<basic_string<i8>>());
                    if t2 != t1 {
                        __first = t2;
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_decimal_escape_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last {
            if *__first as u8 == b'0' {
                Self::__push_char(this, 0);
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
                if v == 0 || v > Self::mark_count(this) {
                    __throw_regex_error();
                }
                Self::__push_back_ref(this, v as i32);
            }
        }
        __first
    }

    pub unsafe fn __parse_character_class_escape_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            let mut ml = std::ptr::null_mut::<__bracket_expression>();
            match *__first as u8 {
                b'd' => {
                    ml = Self::__start_matching_list(this, false);
                    __bracket_expression::__add_class(ml, ctype_base::DIGIT);
                    __first = __first.add(1);
                }
                b'D' => {
                    ml = Self::__start_matching_list(this, true);
                    __bracket_expression::__add_class(ml, ctype_base::DIGIT);
                    __first = __first.add(1);
                }
                b's' => {
                    ml = Self::__start_matching_list(this, false);
                    __bracket_expression::__add_class(ml, ctype_base::SPACE);
                    __first = __first.add(1);
                }
                b'S' => {
                    ml = Self::__start_matching_list(this, true);
                    __bracket_expression::__add_class(ml, ctype_base::SPACE);
                    __first = __first.add(1);
                }
                b'w' => {
                    ml = Self::__start_matching_list(this, false);
                    __bracket_expression::__add_class(ml, ctype_base::ALNUM);
                    __bracket_expression::__add_char(ml, b'_' as i8);
                    __first = __first.add(1);
                }
                b'W' => {
                    ml = Self::__start_matching_list(this, true);
                    __bracket_expression::__add_class(ml, ctype_base::ALNUM);
                    __bracket_expression::__add_char(ml, b'_' as i8);
                    __first = __first.add(1);
                }
                _ => {}
            }
        }
        __first
    }

    pub unsafe fn __parse_character_escape_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __str: *mut basic_string<i8>,
    ) -> *const i8 {
        if __first != __last {
            let mut t = std::ptr::null::<i8>();
            let mut sum: u32 = 0;
            let mut hd: i32 = 0;
            let on = *__first as u8;
            match on {
                b'f' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, 0xC);
                    } else {
                        Self::__push_char(this, 0xC);
                    }
                    __first = __first.add(1);
                }
                b'n' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, 0xA);
                    } else {
                        Self::__push_char(this, 0xA);
                    }
                    __first = __first.add(1);
                }
                b'r' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, 0xD);
                    } else {
                        Self::__push_char(this, 0xD);
                    }
                    __first = __first.add(1);
                }
                b't' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, 9);
                    } else {
                        Self::__push_char(this, 9);
                    }
                    __first = __first.add(1);
                }
                b'v' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, 0xB);
                    } else {
                        Self::__push_char(this, 0xB);
                    }
                    __first = __first.add(1);
                }
                b'c' => {
                    t = next::<*const i8>(__first, 1);
                    if t != __last {
                        if (b'A' as i8 <= *t && *t <= b'Z' as i8) || (b'a' as i8 <= *t && *t <= b'z' as i8) {
                            if !__str.is_null() {
                                <basic_string<i8>>::assign_c(__str, (*t as i32 % 32) as i8);
                            } else {
                                Self::__push_char(this, (*t as i32 % 32) as i8);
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
                        hd = regex_traits::value(&raw const (*this).__traits, *__first, 16);
                        if hd == -1 {
                            __throw_regex_error();
                        }
                        sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                        __first = __first.add(1);
                        if __first == __last {
                            __throw_regex_error();
                        }
                        hd = regex_traits::value(&raw const (*this).__traits, *__first, 16);
                        if hd == -1 {
                            __throw_regex_error();
                        }
                        sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    }
                    __first = __first.add(1);
                    if __first == __last {
                        __throw_regex_error();
                    }
                    hd = regex_traits::value(&raw const (*this).__traits, *__first, 16);
                    if hd == -1 {
                        __throw_regex_error();
                    }
                    sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    __first = __first.add(1);
                    if __first == __last {
                        __throw_regex_error();
                    }
                    hd = regex_traits::value(&raw const (*this).__traits, *__first, 16);
                    if hd == -1 {
                        __throw_regex_error();
                    }
                    sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, sum as i8);
                    } else {
                        Self::__push_char(this, sum as i8);
                    }
                    __first = __first.add(1);
                }
                b'0' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, 0);
                    } else {
                        Self::__push_char(this, 0);
                    }
                    __first = __first.add(1);
                }
                _ => {
                    if !regex_traits::isctype(&raw const (*this).__traits, *__first, ctype_base::ALNUM) {
                        if !__str.is_null() {
                            <basic_string<i8>>::assign_c(__str, *__first);
                        } else {
                            Self::__push_char(this, *__first);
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

    pub unsafe fn __parse_pattern_character_str(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            match *__first as u8 {
                b'^' | b'$' | b'\\' | b'.' | b'*' | b'+' | b'?' | b'(' | b')' | b'[' | b']' | b'{' | b'}' | b'|' => {}
                _ => {
                    Self::__push_char(this, *__first);
                    __first = __first.add(1);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_grep_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        let sa = (*this).__end;
        let mut t1 = find_str(__first, __last, b'\n' as i8);
        if t1 != __first {
            Self::__parse_basic_reg_exp_str(this, __first, t1);
        } else {
            Self::__push_empty(this);
        }
        __first = t1;
        if __first != __last {
            __first = __first.add(1);
        }
        while __first != __last {
            t1 = find_str(__first, __last, b'\n' as i8);
            let sb = (*this).__end;
            if t1 != __first {
                Self::__parse_basic_reg_exp_str(this, __first, t1);
            } else {
                Self::__push_empty(this);
            }
            Self::__push_alternation(this, sa, sb);
            __first = t1;
            if __first != __last {
                __first = __first.add(1);
            }
        }
        __first
    }

    pub unsafe fn __parse_egrep_str(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        let sa = (*this).__end;
        let mut t1 = find_str(__first, __last, b'\n' as i8);
        if t1 != __first {
            Self::__parse_extended_reg_exp_str(this, __first, t1);
        } else {
            Self::__push_empty(this);
        }
        __first = t1;
        if __first != __last {
            __first = __first.add(1);
        }
        while __first != __last {
            t1 = find_str(__first, __last, b'\n' as i8);
            let sb = (*this).__end;
            if t1 != __first {
                Self::__parse_extended_reg_exp_str(this, __first, t1);
            } else {
                Self::__push_empty(this);
            }
            Self::__push_alternation(this, sa, sb);
            __first = t1;
            if __first != __last {
                __first = __first.add(1);
            }
        }
        __first
    }

    pub unsafe fn __test_back_ref(this: *mut Self, __c: i8) -> bool {
        let val = regex_traits::value(&raw const (*this).__traits, __c, 10) as u32;
        if val >= 1 && val <= 9 {
            if val > Self::mark_count(this) {
                __throw_regex_error();
            }
            Self::__push_back_ref(this, val as i32);
            return true;
        }
        false
    }

    pub unsafe fn __push_loop(
        this: *mut Self,
        __min: usize,
        __max: usize,
        __s: *mut __owns_one_state,
        __mexp_begin: usize,
        __mexp_end: usize,
        __greedy: bool,
    ) {
        rt::scoped!(
            UniquePtrI8EmptyState,
            e1 = UniquePtrI8EmptyState::with_p(rt::new_at(
                rt::operator_new(size_of::<__empty_state>()) as *mut __empty_state,
                __empty_state::new(*__has_one_state::first_mut((*this).__end as *mut __has_one_state))
            ))
        );
        *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = std::ptr::null_mut::<__node>();
        rt::scoped!(
            UniquePtrI8Loop,
            e2 = UniquePtrI8Loop::with_p(rt::new_at(
                rt::operator_new(size_of::<__loop>()) as *mut __loop,
                __loop::new(
                    (*this).__loop_count,
                    *__has_one_state::first_mut(__s as *mut __has_one_state),
                    e1.get() as *mut __owns_one_state,
                    __mexp_begin as u32,
                    __mexp_end as u32,
                    __greedy,
                    __min,
                    __max
                )
            ))
        );
        *__has_one_state::first_mut(__s as *mut __has_one_state) = std::ptr::null_mut::<__node>();
        UniquePtrI8EmptyState::release(&raw mut e1);
        *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__repeat_one_loop>()) as *mut __repeat_one_loop,
            __repeat_one_loop::new(&raw mut (*e2.get()).base.base.base.base),
        ))
        .base
        .base;
        (*this).__end = *__owns_two_states::second_mut(e2.arrow() as *mut __owns_two_states);
        *__has_one_state::first_mut(__s as *mut __has_one_state) =
            &raw mut (*UniquePtrI8Loop::release(&raw mut e2)).base.base.base.base;
        (*this).__loop_count = (*this).__loop_count.wrapping_add(1);
    }

    pub unsafe fn __push_char(this: *mut Self, __c: i8) {
        if bitand(Self::flags(this), 1) != 0 {
            let p = rt::operator_new(size_of::<__match_char_icase>()) as *mut __match_char_icase;
            __match_char_icase::construct(
                p,
                &raw const (*this).__traits,
                __c,
                *__has_one_state::first_mut((*this).__end as *mut __has_one_state),
            );
            *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*p).base.base.base;
        } else if bitand(Self::flags(this), 8) != 0 {
            let p = rt::operator_new(size_of::<__match_char_collate>()) as *mut __match_char_collate;
            __match_char_collate::construct(
                p,
                &raw const (*this).__traits,
                __c,
                *__has_one_state::first_mut((*this).__end as *mut __has_one_state),
            );
            *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*p).base.base.base;
        } else {
            *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*rt::new_at(
                rt::operator_new(size_of::<__match_char>()) as *mut __match_char,
                __match_char::new(__c, *__has_one_state::first_mut((*this).__end as *mut __has_one_state)),
            ))
            .base
            .base
            .base;
        }
        (*this).__end = *__has_one_state::first_mut((*this).__end as *mut __has_one_state) as *mut __owns_one_state;
    }

    pub unsafe fn __push_begin_marked_subexpression(this: *mut Self) {
        if bitand((*this).__flags, 2) == 0 {
            *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*rt::new_at(
                rt::operator_new(size_of::<__begin_marked_subexpression>()) as *mut __begin_marked_subexpression,
                __begin_marked_subexpression::new(
                    {
                        (*this).__marked_count = (*this).__marked_count.wrapping_add(1);
                        (*this).__marked_count
                    },
                    *__has_one_state::first_mut((*this).__end as *mut __has_one_state),
                ),
            ))
            .base
            .base
            .base;
            (*this).__end = *__has_one_state::first_mut((*this).__end as *mut __has_one_state) as *mut __owns_one_state;
        }
    }

    pub unsafe fn __push_end_marked_subexpression(this: *mut Self, __sub: u32) {
        if bitand((*this).__flags, 2) == 0 {
            *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*rt::new_at(
                rt::operator_new(size_of::<__end_marked_subexpression>()) as *mut __end_marked_subexpression,
                __end_marked_subexpression::new(
                    __sub,
                    *__has_one_state::first_mut((*this).__end as *mut __has_one_state),
                ),
            ))
            .base
            .base
            .base;
            (*this).__end = *__has_one_state::first_mut((*this).__end as *mut __has_one_state) as *mut __owns_one_state;
        }
    }

    pub unsafe fn __push_l_anchor(this: *mut Self) {
        *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__l_anchor_multiline>()) as *mut __l_anchor_multiline,
            __l_anchor_multiline::new(
                Self::__use_multiline(this),
                *__has_one_state::first_mut((*this).__end as *mut __has_one_state),
            ),
        ))
        .base
        .base
        .base;
        (*this).__end = *__has_one_state::first_mut((*this).__end as *mut __has_one_state) as *mut __owns_one_state;
    }

    pub unsafe fn __push_r_anchor(this: *mut Self) {
        *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__r_anchor_multiline>()) as *mut __r_anchor_multiline,
            __r_anchor_multiline::new(
                Self::__use_multiline(this),
                *__has_one_state::first_mut((*this).__end as *mut __has_one_state),
            ),
        ))
        .base
        .base
        .base;
        (*this).__end = *__has_one_state::first_mut((*this).__end as *mut __has_one_state) as *mut __owns_one_state;
    }

    pub unsafe fn __push_match_any(this: *mut Self) {
        *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__match_any>()) as *mut __match_any,
            __match_any::new(*__has_one_state::first_mut((*this).__end as *mut __has_one_state)),
        ))
        .base
        .base
        .base;
        (*this).__end = *__has_one_state::first_mut((*this).__end as *mut __has_one_state) as *mut __owns_one_state;
    }

    pub unsafe fn __push_match_any_but_newline(this: *mut Self) {
        *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__match_any_but_newline>()) as *mut __match_any_but_newline,
            __match_any_but_newline::new(*__has_one_state::first_mut((*this).__end as *mut __has_one_state)),
        ))
        .base
        .base
        .base;
        (*this).__end = *__has_one_state::first_mut((*this).__end as *mut __has_one_state) as *mut __owns_one_state;
    }

    pub unsafe fn __push_empty(this: *mut Self) {
        *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__empty_state>()) as *mut __empty_state,
            __empty_state::new(*__has_one_state::first_mut((*this).__end as *mut __has_one_state)),
        ))
        .base
        .base
        .base;
        (*this).__end = *__has_one_state::first_mut((*this).__end as *mut __has_one_state) as *mut __owns_one_state;
    }

    pub unsafe fn __push_word_boundary(this: *mut Self, __invert: bool) {
        let p = rt::operator_new(size_of::<__word_boundary>()) as *mut __word_boundary;
        __word_boundary::construct(
            p,
            &raw const (*this).__traits,
            __invert,
            *__has_one_state::first_mut((*this).__end as *mut __has_one_state),
        );
        *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*p).base.base.base;
        (*this).__end = *__has_one_state::first_mut((*this).__end as *mut __has_one_state) as *mut __owns_one_state;
    }

    pub unsafe fn __push_back_ref(this: *mut Self, __i: i32) {
        if bitand(Self::flags(this), 1) != 0 {
            let p = rt::operator_new(size_of::<__back_ref_icase>()) as *mut __back_ref_icase;
            __back_ref_icase::construct(
                p,
                &raw const (*this).__traits,
                __i as u32,
                *__has_one_state::first_mut((*this).__end as *mut __has_one_state),
            );
            *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*p).base.base.base;
        } else if bitand(Self::flags(this), 8) != 0 {
            let p = rt::operator_new(size_of::<__back_ref_collate>()) as *mut __back_ref_collate;
            __back_ref_collate::construct(
                p,
                &raw const (*this).__traits,
                __i as u32,
                *__has_one_state::first_mut((*this).__end as *mut __has_one_state),
            );
            *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*p).base.base.base;
        } else {
            *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*rt::new_at(
                rt::operator_new(size_of::<__back_ref>()) as *mut __back_ref,
                __back_ref::new(__i as u32, *__has_one_state::first_mut((*this).__end as *mut __has_one_state)),
            ))
            .base
            .base
            .base;
        }
        (*this).__end = *__has_one_state::first_mut((*this).__end as *mut __has_one_state) as *mut __owns_one_state;
    }

    pub unsafe fn __push_alternation(this: *mut Self, __sa: *mut __owns_one_state, __ea: *mut __owns_one_state) {
        *__has_one_state::first_mut(__sa as *mut __has_one_state) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__alternate>()) as *mut __alternate,
            __alternate::new(
                *__has_one_state::first_mut(__sa as *mut __has_one_state) as *mut __owns_one_state,
                *__has_one_state::first_mut(__ea as *mut __has_one_state) as *mut __owns_one_state,
            ),
        ))
        .base
        .base
        .base
        .base;
        *__has_one_state::first_mut(__ea as *mut __has_one_state) = std::ptr::null_mut::<__node>();
        *__has_one_state::first_mut(__ea as *mut __has_one_state) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__empty_state>()) as *mut __empty_state,
            __empty_state::new(*__has_one_state::first_mut((*this).__end as *mut __has_one_state)),
        ))
        .base
        .base
        .base;
        *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = std::ptr::null_mut::<__node>();
        *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__empty_non_own_state>()) as *mut __empty_non_own_state,
            __empty_non_own_state::new(*__has_one_state::first_mut(__ea as *mut __has_one_state)),
        ))
        .base
        .base;
        (*this).__end = *__has_one_state::first_mut(__ea as *mut __has_one_state) as *mut __owns_one_state;
    }

    pub unsafe fn __start_matching_list(this: *mut Self, __negate: bool) -> *mut __bracket_expression {
        let r = rt::operator_new(size_of::<__bracket_expression>()) as *mut __bracket_expression;
        __bracket_expression::construct(
            r,
            &raw const (*this).__traits,
            *__has_one_state::first_mut((*this).__end as *mut __has_one_state),
            __negate,
            bitand((*this).__flags, 1) != 0,
            bitand((*this).__flags, 8) != 0,
        );
        *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = r as *mut __node;
        (*this).__end = r as *mut __owns_one_state;
        r
    }

    pub unsafe fn __push_lookahead(this: *mut Self, __exp: *const Self, __invert: bool, __mexp: u32) {
        let p = rt::operator_new(size_of::<__lookahead>()) as *mut __lookahead;
        __lookahead::construct(
            p,
            __exp,
            __invert,
            *__has_one_state::first_mut((*this).__end as *mut __has_one_state),
            __mexp,
        );
        *__has_one_state::first_mut((*this).__end as *mut __has_one_state) = p as *mut __node;
        (*this).__end = *__has_one_state::first_mut((*this).__end as *mut __has_one_state) as *mut __owns_one_state;
    }

    pub unsafe fn __match_at_start_ecma(
        this: *const Self,
        __first: *const i8,
        __last: *const i8,
        __m: *mut match_results<*const i8>,
        __flags: match_flag_type,
        __at_first: bool,
    ) -> bool {
        rt::scoped!(VectorI8StateAllocator, states = VectorI8StateAllocator::new());
        let st = &raw mut (*(*this).__start.get()).base.base.base;
        if !st.is_null() {
            let mut unmatched = sub_match::<*const i8>::new();
            unmatched.base.first = __last;
            unmatched.base.second = __last;
            unmatched.matched = false;
            VectorI8StateAllocator::push_back_move_move_6(&raw mut states, &mut rt::scoped(__state::new()).0);
            (*VectorI8StateAllocator::back(&raw mut states)).__do = 0;
            (*VectorI8StateAllocator::back(&raw mut states)).__first = __first;
            (*VectorI8StateAllocator::back(&raw mut states)).__current = __first;
            (*VectorI8StateAllocator::back(&raw mut states)).__last = __last;
            VectorCsubMatch::resize_with_x_csub_match(
                &raw mut (*VectorI8StateAllocator::back(&raw mut states)).__sub_matches,
                Self::mark_count(this) as usize,
                &raw const unmatched,
            );
            VectorUsizePairAllocatorStr::resize(
                &raw mut (*VectorI8StateAllocator::back(&raw mut states)).__loop_data,
                Self::__loop_count(this) as usize,
            );
            (*VectorI8StateAllocator::back(&raw mut states)).__node = st;
            (*VectorI8StateAllocator::back(&raw mut states)).__flags = __flags;
            (*VectorI8StateAllocator::back(&raw mut states)).__at_first = __at_first;
            let mut counter: i32 = 0;
            let length = rt::ptr_diff(__last, __first) as i32;
            loop {
                counter = counter.wrapping_add(1);
                if counter % 4096 == 0 && counter / 4096 >= length {
                    __throw_regex_error();
                }
                let s = VectorI8StateAllocator::back(&raw mut states);
                if !(*s).__node.is_null() {
                    ((**((*s).__node as *const *const NodeVtable)).__exec)((*s).__node, s);
                }
                match (*s).__do {
                    __state::END_STATE => 'switch: {
                        if bitand_match_flag_type(__flags, MATCH_NOT_NULL) != 0 && (*s).__current == __first {
                            VectorI8StateAllocator::pop_back_2(&raw mut states);
                            break 'switch;
                        }
                        if bitand_match_flag_type(__flags, FULL_MATCH) != 0 && (*s).__current != __last {
                            VectorI8StateAllocator::pop_back_2(&raw mut states);
                            break 'switch;
                        }
                        (*(VectorCsubMatch::index(&raw mut (*__m).__matches, 0) as *mut pair<*const i8, *const i8>))
                            .first = __first;
                        (*(VectorCsubMatch::index(&raw mut (*__m).__matches, 0) as *mut pair<*const i8, *const i8>))
                            .second = next::<*const i8>(__first, rt::ptr_diff((*s).__current, __first));
                        (*VectorCsubMatch::index(&raw mut (*__m).__matches, 0)).matched = true;
                        let mut i: u32 = 0;
                        while (i as usize) < VectorCsubMatch::size(&raw const (*s).__sub_matches) {
                            sub_match::<*const i8>::assign(
                                VectorCsubMatch::index(&raw mut (*__m).__matches, i.wrapping_add(1) as usize),
                                VectorCsubMatch::index(&raw mut (*s).__sub_matches, i as usize),
                            );
                            i = i.wrapping_add(1);
                        }
                        return true;
                    }
                    __state::ACCEPT_AND_CONSUME | __state::REPEAT | __state::ACCEPT_BUT_NOT_CONSUME => {}
                    __state::SPLIT => {
                        rt::object!(snext = __state::construct_copy(s));
                        ((**((*s).__node as *const *const NodeVtable)).__exec_split)((*s).__node, true, s);
                        ((**((*snext).__node as *const *const NodeVtable)).__exec_split)((*snext).__node, false, snext);
                        VectorI8StateAllocator::push_back_move_move_6(&raw mut states, snext);
                    }
                    __state::REJECT => {
                        VectorI8StateAllocator::pop_back_2(&raw mut states);
                    }
                    _ => {
                        __throw_regex_error();
                    }
                }
                if VectorI8StateAllocator::empty(&raw const states) {
                    break;
                }
            }
        }
        false
    }

    pub unsafe fn __match_at_start_posix_nosubs(
        this: *const Self,
        __first: *const i8,
        __last: *const i8,
        __m: *mut match_results<*const i8>,
        __flags: match_flag_type,
        __at_first: bool,
    ) -> bool {
        rt::scoped!(deque<__state>, states = deque::<__state>::new());
        let mut highest_j: isize = 0;
        let np = distance::<*const i8>(__first, __last);
        let st = &raw mut (*(*this).__start.get()).base.base.base;
        if !st.is_null() {
            deque::<__state>::push_back_move_move::<5>(&raw mut states, &mut rt::scoped(__state::new()).0);
            (*deque::<__state>::back::<5>(&raw mut states)).__do = 0;
            (*deque::<__state>::back::<5>(&raw mut states)).__first = __first;
            (*deque::<__state>::back::<5>(&raw mut states)).__current = __first;
            (*deque::<__state>::back::<5>(&raw mut states)).__last = __last;
            VectorUsizePairAllocatorStr::resize(
                &raw mut (*deque::<__state>::back::<5>(&raw mut states)).__loop_data,
                Self::__loop_count(this) as usize,
            );
            (*deque::<__state>::back::<5>(&raw mut states)).__node = st;
            (*deque::<__state>::back::<5>(&raw mut states)).__flags = __flags;
            (*deque::<__state>::back::<5>(&raw mut states)).__at_first = __at_first;
            let mut matched = false;
            let mut counter: i32 = 0;
            let length = rt::ptr_diff(__last, __first) as i32;
            loop {
                counter = counter.wrapping_add(1);
                if counter % 4096 == 0 && counter / 4096 >= length {
                    __throw_regex_error();
                }
                let s = deque::<__state>::back::<5>(&raw mut states);
                if !(*s).__node.is_null() {
                    ((**((*s).__node as *const *const NodeVtable)).__exec)((*s).__node, s);
                }
                match (*s).__do {
                    __state::END_STATE => 'switch: {
                        if bitand_match_flag_type(__flags, MATCH_NOT_NULL) != 0 && (*s).__current == __first {
                            deque::<__state>::pop_back_i8(&raw mut states);
                            break 'switch;
                        }
                        if bitand_match_flag_type(__flags, FULL_MATCH) != 0 && (*s).__current != __last {
                            deque::<__state>::pop_back_i8(&raw mut states);
                            break 'switch;
                        }
                        if !matched || highest_j < rt::ptr_diff((*s).__current, (*s).__first) {
                            highest_j = rt::ptr_diff((*s).__current, (*s).__first);
                        }
                        matched = true;
                        if highest_j == np {
                            deque::<__state>::clear::<5, 5>(&raw mut states);
                        } else {
                            deque::<__state>::pop_back_i8(&raw mut states);
                        }
                    }
                    __state::CONSUME_INPUT => {}
                    __state::ACCEPT_AND_CONSUME => {
                        deque::<__state>::push_front(&raw mut states, s);
                        deque::<__state>::pop_back_i8(&raw mut states);
                    }
                    __state::REPEAT | __state::ACCEPT_BUT_NOT_CONSUME => {}
                    __state::SPLIT => {
                        rt::object!(snext = __state::construct_copy(s));
                        ((**((*s).__node as *const *const NodeVtable)).__exec_split)((*s).__node, true, s);
                        ((**((*snext).__node as *const *const NodeVtable)).__exec_split)((*snext).__node, false, snext);
                        deque::<__state>::push_back_move_move::<5>(&raw mut states, snext);
                    }
                    __state::REJECT => {
                        deque::<__state>::pop_back_i8(&raw mut states);
                    }
                    _ => {
                        __throw_regex_error();
                    }
                }
                if deque::<__state>::empty(&raw const states) {
                    break;
                }
            }
            if matched {
                (*(VectorCsubMatch::index(&raw mut (*__m).__matches, 0) as *mut pair<*const i8, *const i8>)).first =
                    __first;
                (*(VectorCsubMatch::index(&raw mut (*__m).__matches, 0) as *mut pair<*const i8, *const i8>)).second =
                    next::<*const i8>(__first, highest_j);
                (*VectorCsubMatch::index(&raw mut (*__m).__matches, 0)).matched = true;
                return true;
            }
        }
        false
    }

    pub unsafe fn __match_at_start_posix_subs(
        this: *const Self,
        __first: *const i8,
        __last: *const i8,
        __m: *mut match_results<*const i8>,
        __flags: match_flag_type,
        __at_first: bool,
    ) -> bool {
        rt::scoped!(VectorI8StateAllocator, states = VectorI8StateAllocator::new());
        rt::scoped!(__state, best_state = __state::new());
        let mut highest_j: isize = 0;
        let np = distance::<*const i8>(__first, __last);
        let st = &raw mut (*(*this).__start.get()).base.base.base;
        if !st.is_null() {
            let mut unmatched = sub_match::<*const i8>::new();
            unmatched.base.first = __last;
            unmatched.base.second = __last;
            unmatched.matched = false;
            VectorI8StateAllocator::push_back_move_move_6(&raw mut states, &mut rt::scoped(__state::new()).0);
            (*VectorI8StateAllocator::back(&raw mut states)).__do = 0;
            (*VectorI8StateAllocator::back(&raw mut states)).__first = __first;
            (*VectorI8StateAllocator::back(&raw mut states)).__current = __first;
            (*VectorI8StateAllocator::back(&raw mut states)).__last = __last;
            VectorCsubMatch::resize_with_x_csub_match(
                &raw mut (*VectorI8StateAllocator::back(&raw mut states)).__sub_matches,
                Self::mark_count(this) as usize,
                &raw const unmatched,
            );
            VectorUsizePairAllocatorStr::resize(
                &raw mut (*VectorI8StateAllocator::back(&raw mut states)).__loop_data,
                Self::__loop_count(this) as usize,
            );
            (*VectorI8StateAllocator::back(&raw mut states)).__node = st;
            (*VectorI8StateAllocator::back(&raw mut states)).__flags = __flags;
            (*VectorI8StateAllocator::back(&raw mut states)).__at_first = __at_first;
            let mut matched = false;
            let mut counter: i32 = 0;
            let length = rt::ptr_diff(__last, __first) as i32;
            loop {
                counter = counter.wrapping_add(1);
                if counter % 4096 == 0 && counter / 4096 >= length {
                    __throw_regex_error();
                }
                let s = VectorI8StateAllocator::back(&raw mut states);
                if !(*s).__node.is_null() {
                    ((**((*s).__node as *const *const NodeVtable)).__exec)((*s).__node, s);
                }
                match (*s).__do {
                    __state::END_STATE => 'switch: {
                        if bitand_match_flag_type(__flags, MATCH_NOT_NULL) != 0 && (*s).__current == __first {
                            VectorI8StateAllocator::pop_back_2(&raw mut states);
                            break 'switch;
                        }
                        if bitand_match_flag_type(__flags, FULL_MATCH) != 0 && (*s).__current != __last {
                            VectorI8StateAllocator::pop_back_2(&raw mut states);
                            break 'switch;
                        }
                        if !matched || highest_j < rt::ptr_diff((*s).__current, (*s).__first) {
                            highest_j = rt::ptr_diff((*s).__current, (*s).__first);
                            __state::assign(&raw mut best_state, s);
                        }
                        matched = true;
                        if highest_j == np {
                            VectorI8StateAllocator::clear_2(&raw mut states);
                        } else {
                            VectorI8StateAllocator::pop_back_2(&raw mut states);
                        }
                    }
                    __state::ACCEPT_AND_CONSUME | __state::REPEAT | __state::ACCEPT_BUT_NOT_CONSUME => {}
                    __state::SPLIT => {
                        rt::object!(snext = __state::construct_copy(s));
                        ((**((*s).__node as *const *const NodeVtable)).__exec_split)((*s).__node, true, s);
                        ((**((*snext).__node as *const *const NodeVtable)).__exec_split)((*snext).__node, false, snext);
                        VectorI8StateAllocator::push_back_move_move_6(&raw mut states, snext);
                    }
                    __state::REJECT => {
                        VectorI8StateAllocator::pop_back_2(&raw mut states);
                    }
                    _ => {
                        __throw_regex_error();
                    }
                }
                if VectorI8StateAllocator::empty(&raw const states) {
                    break;
                }
            }
            if matched {
                (*(VectorCsubMatch::index(&raw mut (*__m).__matches, 0) as *mut pair<*const i8, *const i8>)).first =
                    __first;
                (*(VectorCsubMatch::index(&raw mut (*__m).__matches, 0) as *mut pair<*const i8, *const i8>)).second =
                    next::<*const i8>(__first, highest_j);
                (*VectorCsubMatch::index(&raw mut (*__m).__matches, 0)).matched = true;
                let mut i: u32 = 0;
                while (i as usize) < VectorCsubMatch::size(&raw const best_state.__sub_matches) {
                    sub_match::<*const i8>::assign(
                        VectorCsubMatch::index(&raw mut (*__m).__matches, i.wrapping_add(1) as usize),
                        VectorCsubMatch::index(&raw mut best_state.__sub_matches, i as usize),
                    );
                    i = i.wrapping_add(1);
                }
                return true;
            }
        }
        false
    }

    pub unsafe fn __match_at_start(
        this: *const Self,
        __first: *const i8,
        __last: *const i8,
        __m: *mut match_results<*const i8>,
        __flags: match_flag_type,
        __at_first: bool,
    ) -> bool {
        if __get_grammar((*this).__flags) == 512 {
            return Self::__match_at_start_ecma(this, __first, __last, __m, __flags, __at_first);
        }
        if Self::mark_count(this) == 0 {
            return Self::__match_at_start_posix_nosubs(this, __first, __last, __m, __flags, __at_first);
        }
        Self::__match_at_start_posix_subs(this, __first, __last, __m, __flags, __at_first)
    }

    pub unsafe fn __search(
        this: *const Self,
        mut __first: *const i8,
        __last: *const i8,
        __m: *mut match_results<*const i8>,
        mut __flags: match_flag_type,
    ) -> bool {
        if bitand_match_flag_type(__flags, MATCH_PREV_AVAIL) != 0 {
            bitand_assign(&raw mut __flags, bitnot(bitor_match_flag_type(MATCH_NOT_BOL, MATCH_NOT_BOW)));
        }
        match_results::<*const i8>::__init(
            __m,
            1u32.wrapping_add(Self::mark_count(this)),
            __first,
            __last,
            bitand_match_flag_type(__flags, NO_UPDATE_POS) != 0,
        );
        if Self::__match_at_start(
            this,
            __first,
            __last,
            __m,
            __flags,
            bitand_match_flag_type(__flags, NO_UPDATE_POS) == 0,
        ) {
            (*__m).__prefix.base.second = (*match_results::<*const i8>::index(__m, 0)).base.first;
            (*__m).__prefix.matched = (*__m).__prefix.base.first != (*__m).__prefix.base.second;
            (*__m).__suffix.base.first = (*match_results::<*const i8>::index(__m, 0)).base.second;
            (*__m).__suffix.matched = (*__m).__suffix.base.first != (*__m).__suffix.base.second;
            return true;
        }
        if __first != __last && bitand_match_flag_type(__flags, MATCH_CONTINUOUS) == 0 {
            bitor_assign_match_flag_type(&raw mut __flags, MATCH_PREV_AVAIL);
            __first = __first.add(1);
            while __first != __last {
                VectorCsubMatch::assign_usize_csub_match(
                    &raw mut (*__m).__matches,
                    match_results::<*const i8>::size(__m),
                    &raw const (*__m).__unmatched,
                );
                if Self::__match_at_start(this, __first, __last, __m, __flags, false) {
                    (*__m).__prefix.base.second = (*match_results::<*const i8>::index(__m, 0)).base.first;
                    (*__m).__prefix.matched = (*__m).__prefix.base.first != (*__m).__prefix.base.second;
                    (*__m).__suffix.base.first = (*match_results::<*const i8>::index(__m, 0)).base.second;
                    (*__m).__suffix.matched = (*__m).__suffix.base.first != (*__m).__suffix.base.second;
                    return true;
                }
                VectorCsubMatch::assign_usize_csub_match(
                    &raw mut (*__m).__matches,
                    match_results::<*const i8>::size(__m),
                    &raw const (*__m).__unmatched,
                );
                __first = __first.add(1);
            }
            VectorCsubMatch::assign_usize_csub_match(
                &raw mut (*__m).__matches,
                match_results::<*const i8>::size(__m),
                &raw const (*__m).__unmatched,
            );
            if Self::__match_at_start(this, __first, __last, __m, __flags, false) {
                (*__m).__prefix.base.second = (*match_results::<*const i8>::index(__m, 0)).base.first;
                (*__m).__prefix.matched = (*__m).__prefix.base.first != (*__m).__prefix.base.second;
                (*__m).__suffix.base.first = (*match_results::<*const i8>::index(__m, 0)).base.second;
                (*__m).__suffix.matched = (*__m).__suffix.base.first != (*__m).__suffix.base.second;
                return true;
            }
        }
        VectorCsubMatch::clear(&raw mut (*__m).__matches);
        false
    }
}

impl rt::Destroy for basic_regex {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_regex) { basic_regex::destroy(this) }
}

// __lookahead

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lookahead {
    pub base: __owns_one_state,
    pub __exp: basic_regex,
    pub __mexp: u32,
    pub __invert: bool,
}

impl __lookahead {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const LOOKAHEAD_VTABLE.0.0.slots as *const rt::Table;
        basic_regex::destroy(&raw mut (*this).__exp);
        __owns_one_state::destroy(this as *mut __owns_one_state);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __exp: *const basic_regex, __invert: bool, __s: *mut __node, __mexp: u32) {
        *(this as *mut __owns_one_state) = __owns_one_state::new(__s);
        *(this as *mut *const rt::Table) = &raw const LOOKAHEAD_VTABLE.0.0.slots as *const rt::Table;
        basic_regex::construct_copy(&raw mut (*this).__exp, __exp);
        (*this).__mexp = __mexp;
        (*this).__invert = __invert;
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state) {
        rt::scoped!(match_results<*const i8>, m = match_results::<*const i8>::new());
        match_results::<*const i8>::__init(
            &raw mut m,
            1u32.wrapping_add(basic_regex::mark_count(&raw const (*this).__exp)),
            (*__s).__current,
            (*__s).__last,
            false,
        );
        let matched = basic_regex::__match_at_start_ecma(
            &raw const (*this).__exp,
            (*__s).__current,
            (*__s).__last,
            &raw mut m,
            bitand_match_flag_type(bitor_match_flag_type((*__s).__flags, MATCH_CONTINUOUS), bitnot(FULL_MATCH)),
            (*__s).__at_first && (*__s).__current == (*__s).__first,
        );
        if matched != (*this).__invert {
            (*__s).__do = __state::ACCEPT_BUT_NOT_CONSUME;
            (*__s).__node = __has_one_state::first(this as *const __has_one_state);
            let mut i: u32 = 1;
            while (i as usize) < match_results::<*const i8>::size(&raw const m) {
                sub_match::<*const i8>::assign(
                    VectorCsubMatch::index(
                        &raw mut (*__s).__sub_matches,
                        (*this).__mexp.wrapping_add(i).wrapping_sub(1) as usize,
                    ),
                    VectorCsubMatch::index(&raw mut m.__matches, i as usize),
                );
                i = i.wrapping_add(1);
            }
        } else {
            (*__s).__do = __state::REJECT;
            (*__s).__node = std::ptr::null::<__node>();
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
    type_info: std::ptr::null(),
    slots: LookaheadVtable {
        destroy: __lookahead::destroy,
        delete: |p0| unsafe {
            __lookahead::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __lookahead::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node::__exec_split(p0 as *const __node, p1, p2) },
    },
},));

pub trait ParseBasicRegExp<_ForwardIterator>: Sized {
    unsafe fn __parse_basic_reg_exp(
        this: *mut basic_regex,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> _ForwardIterator;
}

impl ParseBasicRegExp<*const i8> for basic_regex {
    #[inline(always)]
    unsafe fn __parse_basic_reg_exp(this: *mut Self, __first: *const i8, __last: *const i8) -> *const i8 {
        basic_regex::__parse_basic_reg_exp_str(this, __first, __last)
    }
}

#[cfg(feature = "testing")]
impl ParseBasicRegExp<__wrap_iter<*const i8>> for basic_regex {
    #[inline(always)]
    unsafe fn __parse_basic_reg_exp(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        basic_regex::__parse_basic_reg_exp_str___wrap_iter(this, __first, __last)
    }
}

pub trait ParseExtendedRegExp<_ForwardIterator>: Sized {
    unsafe fn __parse_extended_reg_exp(
        this: *mut basic_regex,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> _ForwardIterator;
}

impl ParseExtendedRegExp<*const i8> for basic_regex {
    #[inline(always)]
    unsafe fn __parse_extended_reg_exp(this: *mut Self, __first: *const i8, __last: *const i8) -> *const i8 {
        basic_regex::__parse_extended_reg_exp_str(this, __first, __last)
    }
}

#[cfg(feature = "testing")]
impl ParseExtendedRegExp<__wrap_iter<*const i8>> for basic_regex {
    #[inline(always)]
    unsafe fn __parse_extended_reg_exp(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        basic_regex::__parse_extended_reg_exp_str___wrap_iter(this, __first, __last)
    }
}

pub trait ParseEcmaExp<_ForwardIterator>: Sized {
    unsafe fn __parse_ecma_exp(
        this: *mut basic_regex,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> _ForwardIterator;
}

impl ParseEcmaExp<*const i8> for basic_regex {
    #[inline(always)]
    unsafe fn __parse_ecma_exp(this: *mut Self, __first: *const i8, __last: *const i8) -> *const i8 {
        basic_regex::__parse_ecma_exp_str(this, __first, __last)
    }
}

#[cfg(feature = "testing")]
impl ParseEcmaExp<__wrap_iter<*const i8>> for basic_regex {
    #[inline(always)]
    unsafe fn __parse_ecma_exp(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        basic_regex::__parse_ecma_exp_str___wrap_iter(this, __first, __last)
    }
}

pub trait ParseGrep<_ForwardIterator>: Sized {
    unsafe fn __parse_grep(
        this: *mut basic_regex,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> _ForwardIterator;
}

impl ParseGrep<*const i8> for basic_regex {
    #[inline(always)]
    unsafe fn __parse_grep(this: *mut Self, __first: *const i8, __last: *const i8) -> *const i8 {
        basic_regex::__parse_grep_str(this, __first, __last)
    }
}

#[cfg(feature = "testing")]
impl ParseGrep<__wrap_iter<*const i8>> for basic_regex {
    #[inline(always)]
    unsafe fn __parse_grep(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        basic_regex::__parse_grep_str___wrap_iter(this, __first, __last)
    }
}

pub trait ParseEgrep<_ForwardIterator>: Sized {
    unsafe fn __parse_egrep(
        this: *mut basic_regex,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> _ForwardIterator;
}

impl ParseEgrep<*const i8> for basic_regex {
    #[inline(always)]
    unsafe fn __parse_egrep(this: *mut Self, __first: *const i8, __last: *const i8) -> *const i8 {
        basic_regex::__parse_egrep_str(this, __first, __last)
    }
}

#[cfg(feature = "testing")]
impl ParseEgrep<__wrap_iter<*const i8>> for basic_regex {
    #[inline(always)]
    unsafe fn __parse_egrep(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        basic_regex::__parse_egrep_str___wrap_iter(this, __first, __last)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sub_match<_BidirectionalIterator> {
    pub base: pair<_BidirectionalIterator, _BidirectionalIterator>,
    pub matched: bool,
}

impl<_BidirectionalIterator: Copy> sub_match<_BidirectionalIterator> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        pair::<_BidirectionalIterator, _BidirectionalIterator>::assign(
            this as *mut pair<_BidirectionalIterator, _BidirectionalIterator>,
            p1 as *const pair<_BidirectionalIterator, _BidirectionalIterator>,
        );
        (*this).matched = (*p1).matched;
        this
    }
}

impl sub_match<__wrap_iter<*const i8>> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        PairStrWrapIter::assign_move(this as *mut PairStrWrapIter, p1 as *mut PairStrWrapIter);
        (*this).matched = (*p1).matched;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: PairStrWrapIter::new(), matched: false } }

    #[inline]
    pub unsafe fn str(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).matched {
            <basic_string<i8>>::construct_with_first::<__wrap_iter<*const i8>, ()>(
                ret,
                (*this).base.first,
                (*this).base.second,
                rt::zeroed!(allocator<i8>),
            );
        } else {
            <basic_string<i8>>::construct(ret);
        }
    }

    #[inline]
    pub unsafe fn compare(this: *const Self, __s: *const Self) -> i32 {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Self::str(t.p(), this);
        <basic_string<i8>>::compare(t.live(), {
            Self::str(t_2.p(), __s);
            t_2.live()
        })
    }
}

impl<_BidirectionalIterator: Copy> AssignMove<*const sub_match<_BidirectionalIterator>, (), ()>
    for sub_match<_BidirectionalIterator>
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self {
        sub_match::<_BidirectionalIterator>::assign(this, p1)
    }
}

impl sub_match<*const i8> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: pair::<*const i8, *const i8>::new_check_pair_construction(), matched: false }
    }
}

impl scope::New for sub_match<__wrap_iter<*const i8>> {
    #[inline(always)]
    unsafe fn new() -> Self { sub_match::<__wrap_iter<*const i8>>::new() }
}

#[inline]
pub unsafe fn eq(__x: *const sub_match<__wrap_iter<*const i8>>, __y: *const sub_match<__wrap_iter<*const i8>>) -> bool {
    sub_match::<__wrap_iter<*const i8>>::compare(__x, __y) == 0
}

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

impl<_BidirectionalIterator: Copy> match_results<_BidirectionalIterator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<sub_match<_BidirectionalIterator>, allocator<sub_match<_BidirectionalIterator>>>::destroy(
            &raw mut (*this).__matches,
        );
    }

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
    pub unsafe fn ready(this: *const Self) -> bool { (*this).__ready }

    /// size:
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        vector::<sub_match<_BidirectionalIterator>, allocator<sub_match<_BidirectionalIterator>>>::size(
            &raw const (*this).__matches,
        )
    }

    #[inline]
    pub unsafe fn index(this: *const Self, __n: usize) -> *const sub_match<_BidirectionalIterator> {
        // If the match results are not ready, this call will be equivalent to calling this function with `__n >= size()`,
        // returning an empty subrange.
        rt::check!(Self::ready(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"regex:4645: libc++ Hardening assertion ready() failed: match_results::operator[]() called when not ready\n".as_ptr()));
        if __n
            < vector::<sub_match<_BidirectionalIterator>, allocator<sub_match<_BidirectionalIterator>>>::size(
                &raw const (*this).__matches,
            )
        {
            vector::<sub_match<_BidirectionalIterator>, allocator<sub_match<_BidirectionalIterator>>>::index_const(
                &raw const (*this).__matches,
                __n,
            )
        } else {
            &raw const (*this).__unmatched
        }
    }

    #[inline]
    pub unsafe fn prefix(this: *const Self) -> *const sub_match<_BidirectionalIterator> {
        // If the match results are not ready, this will return a default-constructed empty `__suffix_`.
        rt::check!(Self::ready(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"regex:4651: libc++ Hardening assertion ready() failed: match_results::prefix() called when not ready\n".as_ptr()));
        &raw const (*this).__prefix
    }

    #[inline]
    pub unsafe fn suffix(this: *const Self) -> *const sub_match<_BidirectionalIterator> {
        // If the match results are not ready, this will return a default-constructed empty `__suffix_`.
        rt::check!(Self::ready(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"regex:4656: libc++ Hardening assertion ready() failed: match_results::suffix() called when not ready\n".as_ptr()));
        &raw const (*this).__suffix
    }
}

impl match_results<__wrap_iter<*const i8>> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorSsubMatch::assign_move(&raw mut (*this).__matches, &raw mut (*p1).__matches);
        sub_match::<__wrap_iter<*const i8>>::assign_move(&raw mut (*this).__unmatched, &raw mut (*p1).__unmatched);
        sub_match::<__wrap_iter<*const i8>>::assign_move(&raw mut (*this).__prefix, &raw mut (*p1).__prefix);
        sub_match::<__wrap_iter<*const i8>>::assign_move(&raw mut (*this).__suffix, &raw mut (*p1).__suffix);
        (*this).__ready = (*p1).__ready;
        (*this).__position_start = (*p1).__position_start;
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn __assign(
        this: *mut Self,
        __f: __wrap_iter<*const i8>,
        __l: __wrap_iter<*const i8>,
        __m: *const match_results<*const i8>,
        __no_update_pos: bool,
    ) {
        let mf = (*match_results::<*const i8>::prefix(__m)).base.first;
        VectorSsubMatch::resize_ssub_match(&raw mut (*this).__matches, match_results::<*const i8>::size(__m));
        let mut i: usize = 0;
        while i < VectorSsubMatch::size(&raw const (*this).__matches) {
            (*(VectorSsubMatch::index(&raw mut (*this).__matches, i) as *mut PairStrWrapIter)).first =
                next::<__wrap_iter<*const i8>>(
                    __f,
                    distance::<*const i8>(mf, (*match_results::<*const i8>::index(__m, i)).base.first),
                );
            (*(VectorSsubMatch::index(&raw mut (*this).__matches, i) as *mut PairStrWrapIter)).second =
                next::<__wrap_iter<*const i8>>(
                    __f,
                    distance::<*const i8>(mf, (*match_results::<*const i8>::index(__m, i)).base.second),
                );
            (*VectorSsubMatch::index(&raw mut (*this).__matches, i)).matched =
                (*match_results::<*const i8>::index(__m, i)).matched;
            i += 1;
        }
        (*this).__unmatched.base.first = __l;
        (*this).__unmatched.base.second = __l;
        (*this).__unmatched.matched = false;
        (*this).__prefix.base.first = next::<__wrap_iter<*const i8>>(
            __f,
            distance::<*const i8>(mf, (*match_results::<*const i8>::prefix(__m)).base.first),
        );
        (*this).__prefix.base.second = next::<__wrap_iter<*const i8>>(
            __f,
            distance::<*const i8>(mf, (*match_results::<*const i8>::prefix(__m)).base.second),
        );
        (*this).__prefix.matched = (*match_results::<*const i8>::prefix(__m)).matched;
        (*this).__suffix.base.first = next::<__wrap_iter<*const i8>>(
            __f,
            distance::<*const i8>(mf, (*match_results::<*const i8>::suffix(__m)).base.first),
        );
        (*this).__suffix.base.second = next::<__wrap_iter<*const i8>>(
            __f,
            distance::<*const i8>(mf, (*match_results::<*const i8>::suffix(__m)).base.second),
        );
        (*this).__suffix.matched = (*match_results::<*const i8>::suffix(__m)).matched;
        if !__no_update_pos {
            (*this).__position_start = (*this).__prefix.base.first;
        }
        (*this).__ready = match_results::<*const i8>::ready(__m);
    }

    pub unsafe fn with_a(__a: AllocatorSsubMatch) -> Self {
        Self {
            __matches: VectorSsubMatch::with_a(__a),
            __unmatched: sub_match::<__wrap_iter<*const i8>>::new(),
            __prefix: sub_match::<__wrap_iter<*const i8>>::new(),
            __suffix: sub_match::<__wrap_iter<*const i8>>::new(),
            __ready: false,
            __position_start: __wrap_iter::<*const i8>::new(),
        }
    }

    /// format:
    pub unsafe fn format(
        this: *const Self,
        mut __output_iter: back_insert_iterator<basic_string<i8>>,
        mut __fmt_first: *const i8,
        __fmt_last: *const i8,
        __flags: match_flag_type,
    ) -> back_insert_iterator<basic_string<i8>> {
        // Note: this duplicates a check in `vector::operator[]` but provides a better error message.
        rt::check!(Self::ready(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"regex:4778: libc++ Hardening assertion ready() failed: match_results::format() called when not ready\n".as_ptr()));
        if bitand_match_flag_type(__flags, FORMAT_SED) != 0 {
            while __fmt_first != __fmt_last {
                if *__fmt_first as u8 == b'&' {
                    __output_iter = copy::<__wrap_iter<*const i8>, back_insert_iterator<basic_string<i8>>, i8>(
                        (*(VectorSsubMatch::index_const(&raw const (*this).__matches, 0) as *const PairStrWrapIter))
                            .first,
                        (*(VectorSsubMatch::index_const(&raw const (*this).__matches, 0) as *const PairStrWrapIter))
                            .second,
                        __output_iter,
                    );
                } else if *__fmt_first == 92 && __fmt_first.add(1) != __fmt_last {
                    __fmt_first = __fmt_first.add(1);
                    if b'0' as i8 <= *__fmt_first && *__fmt_first <= b'9' as i8 {
                        let i = (*__fmt_first as i32 - b'0' as i32) as usize;
                        __output_iter = copy::<__wrap_iter<*const i8>, back_insert_iterator<basic_string<i8>>, i8>(
                            (*Self::index(this, i)).base.first,
                            (*Self::index(this, i)).base.second,
                            __output_iter,
                        );
                    } else {
                        back_insert_iterator::<basic_string<i8>>::assign::<i8>(
                            back_insert_iterator::<basic_string<i8>>::deref(&raw mut __output_iter),
                            *__fmt_first,
                        );
                    }
                } else {
                    back_insert_iterator::<basic_string<i8>>::assign::<i8>(
                        back_insert_iterator::<basic_string<i8>>::deref(&raw mut __output_iter),
                        *__fmt_first,
                    );
                }
                __fmt_first = __fmt_first.add(1);
            }
        } else {
            while __fmt_first != __fmt_last {
                if *__fmt_first as u8 == b'$' && __fmt_first.add(1) != __fmt_last {
                    match *__fmt_first.add(1) as u8 {
                        b'$' => {
                            __fmt_first = __fmt_first.add(1);
                            back_insert_iterator::<basic_string<i8>>::assign::<i8>(
                                back_insert_iterator::<basic_string<i8>>::deref(&raw mut __output_iter),
                                *__fmt_first,
                            );
                        }
                        b'&' => {
                            __fmt_first = __fmt_first.add(1);
                            __output_iter = copy::<__wrap_iter<*const i8>, back_insert_iterator<basic_string<i8>>, i8>(
                                (*(VectorSsubMatch::index_const(&raw const (*this).__matches, 0)
                                    as *const PairStrWrapIter))
                                    .first,
                                (*(VectorSsubMatch::index_const(&raw const (*this).__matches, 0)
                                    as *const PairStrWrapIter))
                                    .second,
                                __output_iter,
                            );
                        }
                        b'`' => {
                            __fmt_first = __fmt_first.add(1);
                            __output_iter = copy::<__wrap_iter<*const i8>, back_insert_iterator<basic_string<i8>>, i8>(
                                (*this).__prefix.base.first,
                                (*this).__prefix.base.second,
                                __output_iter,
                            );
                        }
                        b'\'' => {
                            __fmt_first = __fmt_first.add(1);
                            __output_iter = copy::<__wrap_iter<*const i8>, back_insert_iterator<basic_string<i8>>, i8>(
                                (*this).__suffix.base.first,
                                (*this).__suffix.base.second,
                                __output_iter,
                            );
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
                                __output_iter =
                                    copy::<__wrap_iter<*const i8>, back_insert_iterator<basic_string<i8>>, i8>(
                                        (*Self::index(this, idx)).base.first,
                                        (*Self::index(this, idx)).base.second,
                                        __output_iter,
                                    );
                            } else {
                                back_insert_iterator::<basic_string<i8>>::assign::<i8>(
                                    back_insert_iterator::<basic_string<i8>>::deref(&raw mut __output_iter),
                                    *__fmt_first,
                                );
                            }
                        }
                    }
                } else {
                    back_insert_iterator::<basic_string<i8>>::assign::<i8>(
                        back_insert_iterator::<basic_string<i8>>::deref(&raw mut __output_iter),
                        *__fmt_first,
                    );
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
        match_results::<_BidirectionalIterator>::destroy(this)
    }
}

pub trait New<_BidirectionalIterator>: Sized {
    unsafe fn new(__a: allocator<sub_match<_BidirectionalIterator>>) -> Self;
}

impl match_results<*const i8> {
    pub unsafe fn with_a(__a: allocator<sub_match<*const i8>>) -> Self {
        Self {
            __matches: VectorCsubMatch::with_a(__a),
            __unmatched: sub_match::<*const i8>::new(),
            __prefix: sub_match::<*const i8>::new(),
            __suffix: sub_match::<*const i8>::new(),
            __ready: false,
            __position_start: std::ptr::null::<i8>(),
        }
    }

    pub unsafe fn __init(this: *mut Self, __s: u32, __f: *const i8, __l: *const i8, __no_update_pos: bool) {
        (*this).__unmatched.base.first = __l;
        (*this).__unmatched.base.second = __l;
        (*this).__unmatched.matched = false;
        VectorCsubMatch::assign_usize_csub_match(
            &raw mut (*this).__matches,
            __s as usize,
            &raw const (*this).__unmatched,
        );
        (*this).__prefix.base.first = __f;
        (*this).__prefix.base.second = __f;
        (*this).__prefix.matched = false;
        sub_match::<*const i8>::assign(&raw mut (*this).__suffix, &raw const (*this).__unmatched);
        if !__no_update_pos {
            (*this).__position_start = (*this).__prefix.base.first;
        }
        (*this).__ready = true;
    }
}

impl New<*const i8> for match_results<*const i8> {
    #[inline(always)]
    unsafe fn new(__a: allocator<sub_match<*const i8>>) -> Self { match_results::<*const i8>::with_a(__a) }
}

impl New<__wrap_iter<*const i8>> for match_results<__wrap_iter<*const i8>> {
    #[inline(always)]
    unsafe fn new(__a: AllocatorSsubMatch) -> Self { match_results::<__wrap_iter<*const i8>>::with_a(__a) }
}

#[inline]
pub unsafe fn regex_search(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __m: *mut match_results<__wrap_iter<*const i8>>,
    __e: *const basic_regex,
    __flags: match_flag_type,
) -> bool {
    rt::scoped!(match_results<*const i8>, mc = match_results::<*const i8>::new());
    let r = basic_regex::__search(
        __e,
        __to_address::<*const i8>(__first),
        __to_address::<*const i8>(__last),
        &raw mut mc,
        __flags,
    );
    match_results::<__wrap_iter<*const i8>>::__assign(
        __m,
        __first,
        __last,
        &raw const mc,
        bitand_match_flag_type(__flags, NO_UPDATE_POS) != 0,
    );
    r
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct regex_iterator {
    pub __begin: __wrap_iter<*const i8>,
    pub __end: __wrap_iter<*const i8>,
    pub __pregex: *const basic_regex,
    pub __flags: match_flag_type,
    pub __match: match_results<__wrap_iter<*const i8>>,
}

impl regex_iterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        match_results::<__wrap_iter<*const i8>>::destroy(&raw mut (*this).__match);
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const match_results<__wrap_iter<*const i8>> {
        &raw const (*this).__match
    }

    pub unsafe fn construct(this: *mut Self) {
        (*this).__begin = __wrap_iter::<*const i8>::new();
        (*this).__end = __wrap_iter::<*const i8>::new();
        (*this).__pregex = std::ptr::null::<basic_regex>();
        (*this).__flags = 0;
        (*this).__match = match_results::<__wrap_iter<*const i8>>::new();
    }

    pub unsafe fn construct_with_a(
        this: *mut Self,
        __a: __wrap_iter<*const i8>,
        __b: __wrap_iter<*const i8>,
        __re: *const basic_regex,
        __m: match_flag_type,
    ) {
        (*this).__begin = __a;
        (*this).__end = __b;
        (*this).__pregex = __re;
        (*this).__flags = __m;
        (*this).__match = match_results::<__wrap_iter<*const i8>>::new();
        regex_search((*this).__begin, (*this).__end, &raw mut (*this).__match, (*this).__pregex, (*this).__flags);
    }

    pub unsafe fn eq(this: *const Self, __x: *const Self) -> bool {
        if match_results::<__wrap_iter<*const i8>>::empty(&raw const (*this).__match)
            && match_results::<__wrap_iter<*const i8>>::empty(&raw const (*__x).__match)
        {
            return true;
        }
        if match_results::<__wrap_iter<*const i8>>::empty(&raw const (*this).__match)
            || match_results::<__wrap_iter<*const i8>>::empty(&raw const (*__x).__match)
        {
            return false;
        }
        eq_wrap_iter_wrap_iter::<i8>((*this).__begin, (*__x).__begin)
            && eq_wrap_iter_wrap_iter::<i8>((*this).__end, (*__x).__end)
            && (*this).__pregex == (*__x).__pregex
            && (*this).__flags == (*__x).__flags
            && eq(
                match_results::<__wrap_iter<*const i8>>::index(&raw const (*this).__match, 0),
                match_results::<__wrap_iter<*const i8>>::index(&raw const (*__x).__match, 0),
            )
    }

    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        bitor_assign_match_flag_type(&raw mut (*this).__flags, NO_UPDATE_POS);
        let mut start = (*match_results::<__wrap_iter<*const i8>>::index(&raw const (*this).__match, 0)).base.second;
        let prefix_start = start;
        if eq_wrap_iter_wrap_iter::<i8>(
            (*match_results::<__wrap_iter<*const i8>>::index(&raw const (*this).__match, 0)).base.first,
            (*match_results::<__wrap_iter<*const i8>>::index(&raw const (*this).__match, 0)).base.second,
        ) {
            if eq_wrap_iter_wrap_iter::<i8>(start, (*this).__end) {
                match_results::<__wrap_iter<*const i8>>::assign_move(
                    &raw mut (*this).__match,
                    &mut rt::scoped(match_results::<__wrap_iter<*const i8>>::new()).0,
                );
                return this;
            } else if regex_search(
                start,
                (*this).__end,
                &raw mut (*this).__match,
                (*this).__pregex,
                bitor_match_flag_type(bitor_match_flag_type((*this).__flags, MATCH_NOT_NULL), MATCH_CONTINUOUS),
            ) {
                return this;
            } else {
                __wrap_iter::<*const i8>::inc(&raw mut start);
            }
        }
        bitor_assign_match_flag_type(&raw mut (*this).__flags, MATCH_PREV_AVAIL);
        if !regex_search(start, (*this).__end, &raw mut (*this).__match, (*this).__pregex, (*this).__flags) {
            match_results::<__wrap_iter<*const i8>>::assign_move(
                &raw mut (*this).__match,
                &mut rt::scoped(match_results::<__wrap_iter<*const i8>>::new()).0,
            );
        } else {
            // The Standard mandates that if `regex_search` returns true ([re.regiter.incr]), "`match.prefix().first` shall be
            // equal to the previous value of `match[0].second`... It is unspecified how the implementation makes these
            // adjustments." The adjustment is necessary if we incremented `__start` above (the branch that deals with
            // zero-length matches).
            let prefix = &raw mut (*this).__match.__prefix;
            (*prefix).base.first = prefix_start;
            (*prefix).matched = !eq_wrap_iter_wrap_iter::<i8>((*prefix).base.first, (*prefix).base.second);
        }
        this
    }
}

impl rt::Destroy for regex_iterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut regex_iterator) { regex_iterator::destroy(this) }
}

// regex_replace

pub unsafe fn regex_replace_back_insert_iterator(
    mut __output_iter: back_insert_iterator<basic_string<i8>>,
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __e: *const basic_regex,
    __fmt: *const i8,
    __flags: match_flag_type,
) -> back_insert_iterator<basic_string<i8>> {
    rt::object!(i = regex_iterator::construct_with_a(__first, __last, __e, __flags));
    rt::object!(eof = regex_iterator::construct());
    if regex_iterator::eq(i, eof) {
        if bitand_match_flag_type(__flags, FORMAT_NO_COPY) == 0 {
            __output_iter = copy::<__wrap_iter<*const i8>, back_insert_iterator<basic_string<i8>>, i8>(
                __first,
                __last,
                __output_iter,
            );
        }
    } else {
        let mut lm = sub_match::<__wrap_iter<*const i8>>::new();
        let len = CharTraitsI8::length_2(__fmt);
        while !regex_iterator::eq(i, eof) {
            if bitand_match_flag_type(__flags, FORMAT_NO_COPY) == 0 {
                __output_iter = copy::<__wrap_iter<*const i8>, back_insert_iterator<basic_string<i8>>, i8>(
                    (*match_results::<__wrap_iter<*const i8>>::prefix(regex_iterator::arrow(i))).base.first,
                    (*match_results::<__wrap_iter<*const i8>>::prefix(regex_iterator::arrow(i))).base.second,
                    __output_iter,
                );
            }
            __output_iter = match_results::<__wrap_iter<*const i8>>::format(
                regex_iterator::arrow(i),
                __output_iter,
                __fmt,
                __fmt.add(len),
                __flags,
            );
            sub_match::<__wrap_iter<*const i8>>::assign(
                &raw mut lm,
                match_results::<__wrap_iter<*const i8>>::suffix(regex_iterator::arrow(i)),
            );
            if bitand_match_flag_type(__flags, FORMAT_FIRST_ONLY) != 0 {
                break;
            }
            regex_iterator::inc(i);
        }
        if bitand_match_flag_type(__flags, FORMAT_NO_COPY) == 0 {
            __output_iter = copy::<__wrap_iter<*const i8>, back_insert_iterator<basic_string<i8>>, i8>(
                lm.base.first,
                lm.base.second,
                __output_iter,
            );
        }
    }
    __output_iter
}

#[inline]
pub unsafe fn regex_replace(
    ret: *mut basic_string<i8>,
    __s: *const basic_string<i8>,
    __e: *const basic_regex,
    __fmt: *const i8,
    __flags: match_flag_type,
) {
    <basic_string<i8>>::construct(ret);
    let _r = rt::guard(ret);
    regex_replace_back_insert_iterator(
        back_inserter::<basic_string<i8>>(ret),
        <basic_string<i8>>::begin_const(__s),
        <basic_string<i8>>::end_const(__s),
        __e,
        __fmt,
        __flags,
    );
    core::mem::forget(_r);
}
