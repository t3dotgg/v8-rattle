// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/flags.cc, experimental/redline/base/flags.h

use std::ptr;
use crate::experimental::redline::base::log::fatal;
use crate::imports::{__errno_location, strtod, strtoll};
use crate::lib::tree;
use crate::lib::map::{MapConstIteratorStringConst, MapStringConst, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{UniquePtrStringValueTypeString, allocator};
use crate::lib::set::SetStringVoid;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::__tree_node;
use crate::lib::vector::vector;

/// A deliberately small command line parser. Every redline command accepts
/// flags of the form "--name=value", "--name" (boolean true) and "--no-name"
/// (boolean false). Everything else is a positional argument. "--" ends flag
/// parsing. Flags are recorded as strings and converted on access, so a
/// command can report unknown flags via unused_flags() after it has queried
/// everything it understands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags {
    pub values: MapStringConst,
    pub queried: SetStringVoid,
    pub positional: vector<string, allocator<string>>,
}

impl Flags {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        MapStringConst::assign_move(&raw mut (*this).values, &raw mut (*other).values);
        SetStringVoid::assign_move_string(&raw mut (*this).queried, &raw mut (*other).queried);
        vector::assign_move_move(&raw mut (*this).positional, &raw mut (*other).positional);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::destroy_2(&raw mut (*this).positional);
        SetStringVoid::destroy_3(&raw mut (*this).queried);
        MapStringConst::destroy_5(&raw mut (*this).values);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MapStringConst::construct(&raw mut (*this).values);
        SetStringVoid::construct(&raw mut (*this).queried);
        (*this).positional = vector::new();
    }

    #[inline]
    pub unsafe fn positional(this: *const Self) -> *const vector<string, allocator<string>> {
        &raw const (*this).positional
    }
}

impl rt::Destroy for Flags {
    #[inline(always)]
    unsafe fn destroy(this: *mut Flags) { Flags::destroy(this) }
}

/// Parses an integer with an optional size suffix (k, m, g). Returns false
/// on malformed input.
pub unsafe fn parse_int64(text: string_view, out: *mut isize) -> bool {
    if text.empty() {
        return false;
    }
    rt::scoped!(string, buffer = string::with_string_view(text, rt::zeroed!(allocator<i8>)));
    let mut multiplier: isize = 1;
    let last = *string::back_mut(&raw mut buffer);
    if last as u8 == b'k' || last as u8 == b'K' {
        multiplier = 1024;
    } else if last as u8 == b'm' || last as u8 == b'M' {
        multiplier = 1024 * 1024;
    } else if last as u8 == b'g' || last as u8 == b'G' {
        multiplier = 1024 * 1024 * 1024;
    }
    if multiplier != 1 {
        string::pop_back(&raw mut buffer);
    }
    if string::empty(&raw const buffer) {
        return false;
    }
    *__errno_location() = 0;
    let mut end: *mut i8 = ptr::null_mut();
    let value = strtoll(string::c_str_i8(&raw const buffer), &raw mut end, 0);
    if *__errno_location() != 0 || end.is_null() || *end != 0 {
        return false;
    }
    *out = (value as isize).wrapping_mul(multiplier);
    true
}

impl Flags {
    /// Parses argv[start_index..argc).
    pub unsafe fn parse(ret: *mut Self, argc: i32, argv: *const *const i8, start_index: i32) {
        Self::construct(ret);
        let _flags = rt::guard(ret);
        let mut only_positional = false;
        for i in start_index..argc {
            let mut arg = string_view::from_value(*argv.offset(i as isize));
            if only_positional || !arg.starts_with_str_2(c"--".as_ptr()) {
                vector::<string, allocator<string>>::emplace_back_with_arg_7(&raw mut (*ret).positional, &raw mut arg);
                continue;
            }
            if crate::lib::string_view::eq(arg, string_view::of(c"--")) {
                only_positional = true;
                continue;
            }
            string_view::remove_prefix(&raw mut arg, 2);
            let eq = arg.find_i8(b'=' as i8, 0);
            if eq != usize::MAX {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    *t.p() = string::with_string_view(
                        arg.substr_i8(eq.wrapping_add(1), usize::MAX),
                        rt::zeroed!(allocator<i8>),
                    );
                    let a = t.live();
                    *t_2.p() = string::with_string_view(arg.substr_i8(0, eq), rt::zeroed!(allocator<i8>));
                    string::assign_move(
                        MapStringConst::index::<UniquePtrStringValueTypeString, *mut string, ()>(
                            &raw mut (*ret).values,
                            t_2.live(),
                        ),
                        a,
                    );
                }
            } else if arg.size() > 3 && arg.starts_with_str_2(c"no-".as_ptr()) {
                string::assign_str_2(
                    MapStringConst::index::<UniquePtrStringValueTypeString, *mut string, ()>(
                        &raw mut (*ret).values,
                        &mut rt::scoped(string::with_string_view(
                            arg.substr_i8(3, usize::MAX),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    c"false".as_ptr(),
                );
            } else {
                string::assign_str_2(
                    MapStringConst::index::<UniquePtrStringValueTypeString, *mut string, ()>(
                        &raw mut (*ret).values,
                        &mut rt::scoped(string::with_string_view(arg, rt::zeroed!(allocator<i8>))).0,
                    ),
                    c"true".as_ptr(),
                );
            }
        }
        core::mem::forget(_flags);
    }

    pub unsafe fn has(this: *const Self, mut name: string_view) -> bool {
        SetStringVoid::emplace(&raw mut (*(this as *mut Self)).queried, &raw mut name);
        ne_tree_const_iterator(
            MapStringConst::find_less(&raw const (*this).values, &raw const name),
            MapStringConst::end_2(&raw const (*this).values),
        )
    }

    pub unsafe fn get_string(ret: *mut string, this: *const Self, mut name: string_view, default_value: *mut string) {
        SetStringVoid::emplace(&raw mut (*(this as *mut Self)).queried, &raw mut name);
        let it = MapStringConst::find_less(&raw const (*this).values, &raw const name);
        if eq_tree_const_iterator(it, MapStringConst::end_2(&raw const (*this).values)) {
            *ret = string::new_move(default_value);
            return;
        }
        *ret = string::new_copy(&raw const (*MapConstIteratorStringConst::arrow(&raw const it)).second);
    }

    pub unsafe fn get_int(this: *const Self, mut name: string_view, default_value: isize) -> isize {
        SetStringVoid::emplace(&raw mut (*(this as *mut Self)).queried, &raw mut name);
        let it = MapStringConst::find_less(&raw const (*this).values, &raw const name);
        if eq_tree_const_iterator(it, MapStringConst::end_2(&raw const (*this).values)) {
            return default_value;
        }
        let mut value: isize = 0;
        if !parse_int64(
            string::to_basic_string_view(&raw const (*MapConstIteratorStringConst::arrow(&raw const it)).second),
            &raw mut value,
        ) {
            fatal(
                c"Flag --%s expects an integer, got '%s'".as_ptr(),
                rt::va!(
                    string::c_str_i8(&rt::scoped(string::with_string_view(name, rt::zeroed!(allocator<i8>))).0),
                    string::c_str_i8(&raw const (*MapConstIteratorStringConst::arrow(&raw const it)).second)
                ),
            );
        }
        value
    }

    pub unsafe fn get_double(this: *const Self, mut name: string_view, default_value: f64) -> f64 {
        SetStringVoid::emplace(&raw mut (*(this as *mut Self)).queried, &raw mut name);
        let it = MapStringConst::find_less(&raw const (*this).values, &raw const name);
        if eq_tree_const_iterator(it, MapStringConst::end_2(&raw const (*this).values)) {
            return default_value;
        }
        let mut end: *mut i8 = ptr::null_mut();
        let value = strtod(
            string::c_str_i8(&raw const (*MapConstIteratorStringConst::arrow(&raw const it)).second),
            &raw mut end,
        );
        if end.is_null()
            || *end != 0
            || string::empty(&raw const (*MapConstIteratorStringConst::arrow(&raw const it)).second)
        {
            fatal(
                c"Flag --%s expects a number, got '%s'".as_ptr(),
                rt::va!(
                    string::c_str_i8(&rt::scoped(string::with_string_view(name, rt::zeroed!(allocator<i8>))).0),
                    string::c_str_i8(&raw const (*MapConstIteratorStringConst::arrow(&raw const it)).second)
                ),
            );
        }
        value
    }

    pub unsafe fn get_bool(this: *const Self, mut name: string_view, default_value: bool) -> bool {
        SetStringVoid::emplace(&raw mut (*(this as *mut Self)).queried, &raw mut name);
        let it = MapStringConst::find_less(&raw const (*this).values, &raw const name);
        if eq_tree_const_iterator(it, MapStringConst::end_2(&raw const (*this).values)) {
            return default_value;
        }
        let v = &raw const (*MapConstIteratorStringConst::arrow(&raw const it)).second;
        if eq_str(v, c"true".as_ptr())
            || eq_str(v, c"1".as_ptr())
            || eq_str(v, c"yes".as_ptr())
            || eq_str(v, c"on".as_ptr())
        {
            return true;
        }
        if eq_str(v, c"false".as_ptr())
            || eq_str(v, c"0".as_ptr())
            || eq_str(v, c"no".as_ptr())
            || eq_str(v, c"off".as_ptr())
        {
            return false;
        }
        fatal(
            c"Flag --%s expects a boolean, got '%s'".as_ptr(),
            rt::va!(
                string::c_str_i8(&rt::scoped(string::with_string_view(name, rt::zeroed!(allocator<i8>))).0),
                string::c_str_i8(v)
            ),
        )
    }

    /// Splits a flag value on `separator`, dropping empty pieces.
    pub unsafe fn get_list(
        ret: *mut vector<string, allocator<string>>,
        this: *const Self,
        name: string_view,
        separator: i8,
    ) {
        *ret = vector::new();
        let _result = rt::guard(ret);
        rt::object!(
            string,
            value = Self::get_string(
                this,
                name,
                &mut rt::scoped(string::with_value(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0
            )
        );
        let mut start: usize = 0;
        while start <= string::size(value) {
            let mut end = string::find_2(value, separator, start);
            if end == usize::MAX {
                end = string::size(value);
            }
            if end > start {
                {
                    rt::temp!(t, string);
                    string::substr(t.p(), value, start, end.wrapping_sub(start));
                    vector::<string, allocator<string>>::push_back_string_basic_string(ret, t.live());
                }
            }
            start = end.wrapping_add(1);
        }
        core::mem::forget(_result);
    }

    /// Flags that were given but never queried through one of the getters.
    pub unsafe fn unused_flags(ret: *mut vector<string, allocator<string>>, this: *const Self) {
        *ret = vector::new();
        let _unused = rt::guard(ret);
        let mut begin = MapStringConst::begin(&raw const (*this).values);
        let end = MapStringConst::end_2(&raw const (*this).values);
        while ne_tree_const_iterator(begin, end) {
            let parts = MapConstIteratorStringConst::deref(&raw const begin);
            let name = &raw const (*parts).first;
            if tree::eq_tree_const_iterator(
                SetStringVoid::find_mut::<__tree_node<string, string>, (), ()>(
                    &raw mut (*(this as *mut Self)).queried,
                    name,
                ),
                SetStringVoid::end_mut(&raw mut (*(this as *mut Self)).queried),
            ) {
                vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(ret, name);
            }
            MapConstIteratorStringConst::inc(&raw mut begin);
        }
        core::mem::forget(_unused);
    }

    /// Human readable rendering of all flags (for logs and event files).
    pub unsafe fn to_string(ret: *mut string, this: *const Self) {
        *ret = string::new();
        let _result = rt::guard(ret);
        let mut begin = MapStringConst::begin(&raw const (*this).values);
        let end = MapStringConst::end_2(&raw const (*this).values);
        while ne_tree_const_iterator(begin, end) {
            let parts = MapConstIteratorStringConst::deref(&raw const begin);
            let name = &raw const (*parts).first;
            let value = &raw const (*parts).second;
            if !string::empty(ret) {
                string::add_assign_i8(ret, b' ' as i8);
            }
            string::add_assign_2(ret, c"--".as_ptr());
            string::add_assign(ret, name);
            string::add_assign_i8(ret, b'=' as i8);
            string::add_assign(ret, value);
            MapConstIteratorStringConst::inc(&raw mut begin);
        }
        for p in
            rt::each(vector::begin(&raw const (*this).positional).__i, vector::end(&raw const (*this).positional).__i)
        {
            if !string::empty(ret) {
                string::add_assign_i8(ret, b' ' as i8);
            }
            string::add_assign(ret, p);
        }
        core::mem::forget(_result);
    }
}
