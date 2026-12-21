// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/flags.cc, experimental/redline/base/flags.h

use crate::experimental::redline::base::log::fatal;
use crate::imports::{__errno_location, strtod, strtoll};
use crate::lib::tree;
use crate::lib::map::{MapStringConst, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::set::SetStringVoid;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.values.assign_move::<()>(other.values.p());
        self.queried.assign_move(other.queried.p());
        self.positional.assign_move_move(other.positional.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.positional.destroy_2();
        self.queried.destroy_3();
        self.values.destroy_6();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.values.construct();
        self.queried.construct();
        self.m().positional = vector::<string, allocator<string>>::new();
    }

    #[inline]
    pub unsafe fn positional(&self) -> Ptr<vector<string, allocator<string>>> { self.positional.p() }
}

impl rt::Destroy for Flags {
    #[inline(always)]
    unsafe fn destroy(this: *mut Flags) { Flags::destroy(&*this) }
}

/// Parses an integer with an optional size suffix (k, m, g). Returns false
/// on malformed input.
pub unsafe fn parse_int64(text: string_view, out: Ptr<isize>) -> bool {
    if text.empty() {
        return false;
    }
    rt::scoped!(string, buffer = string::with_string_view(text, rt::zeroed!(allocator<i8>)));
    let mut multiplier: isize = 1;
    let last = *buffer.back_mut();
    if last as u8 == b'k' || last as u8 == b'K' {
        multiplier = 1024;
    } else if last as u8 == b'm' || last as u8 == b'M' {
        multiplier = 1024 * 1024;
    } else if last as u8 == b'g' || last as u8 == b'G' {
        multiplier = 1024 * 1024 * 1024;
    }
    if multiplier != 1 {
        buffer.pop_back();
    }
    if buffer.empty() {
        return false;
    }
    *__errno_location() = 0;
    let mut end: Ptr<i8> = Ptr::null();
    let value = strtoll(buffer.c_str().raw(), end.p().raw(), 0);
    if *__errno_location() != 0 || end.is_null() || *end != 0 {
        return false;
    }
    *out.m() = (value as isize).wrapping_mul(multiplier);
    true
}

impl Flags {
    /// Parses argv[start_index..argc).
    pub unsafe fn parse(ret: Ptr<Self>, argc: i32, argv: Ptr<Ptr<i8>>, start_index: i32) {
        ret.construct();
        let _flags = rt::guard(ret);
        let mut only_positional = false;
        for i in start_index..argc {
            let mut arg = string_view::from_value(*argv.offset(i as isize));
            if only_positional || !arg.starts_with_str_2(c"--".p()) {
                ret.positional.emplace_back_with_arg_3::<Ptr<string_view>, _>(arg.p());
                continue;
            }
            if crate::lib::string_view::eq(arg, string_view::of(c"--")) {
                only_positional = true;
                continue;
            }
            arg.remove_prefix(2);
            let eq = arg.find_i8(b'=' as i8, 0);
            if eq != usize::MAX {
                rt::scoped!(
                    string,
                    t = string::with_string_view(
                        arg.substr_i8(eq.wrapping_add(1), usize::MAX),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                rt::scoped!(string, t_2 = string::with_string_view(arg.substr_i8(0, eq), rt::zeroed!(allocator<i8>)));
                ret.values.index(t_2.p()).assign_move(t.p());
            } else if arg.size() > 3 && arg.starts_with_str_2(c"no-".p()) {
                ret.values
                    .index(Ptr::to(
                        &mut rt::scoped(string::with_string_view(
                            arg.substr_i8(3, usize::MAX),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ))
                    .assign_str_2(c"false".p());
            } else {
                ret.values
                    .index(Ptr::to(&mut rt::scoped(string::with_string_view(arg, rt::zeroed!(allocator<i8>))).0))
                    .assign_str_2(c"true".p());
            }
        }
        core::mem::forget(_flags);
    }

    pub unsafe fn has(&self, mut name: string_view) -> bool {
        self.queried.emplace(name.p());
        ne_tree_const_iterator(self.values.find_less(name.p()), self.values.end_2())
    }

    pub unsafe fn get_string(&self, ret: Ptr<string>, mut name: string_view, default_value: Ptr<string>) {
        self.queried.emplace(name.p());
        let it = self.values.find_less(name.p());
        if eq_tree_const_iterator(it, self.values.end_2()) {
            *ret.m() = string::new_move(default_value);
            return;
        }
        *ret.m() = string::new_copy(it.second.p());
    }

    pub unsafe fn get_int(&self, mut name: string_view, default_value: isize) -> isize {
        self.queried.emplace(name.p());
        let it = self.values.find_less(name.p());
        if eq_tree_const_iterator(it, self.values.end_2()) {
            return default_value;
        }
        let mut value: isize = 0;
        if !parse_int64(it.second.to_basic_string_view(), value.p()) {
            fatal(
                c"Flag --%s expects an integer, got '%s'".p(),
                rt::va!(
                    rt::scoped(string::with_string_view(name, rt::zeroed!(allocator<i8>))).0.c_str(),
                    it.second.c_str()
                ),
            );
        }
        value
    }

    pub unsafe fn get_double(&self, mut name: string_view, default_value: f64) -> f64 {
        self.queried.emplace(name.p());
        let it = self.values.find_less(name.p());
        if eq_tree_const_iterator(it, self.values.end_2()) {
            return default_value;
        }
        let mut end: Ptr<i8> = Ptr::null();
        let value = strtod(it.second.c_str().raw(), end.p().raw());
        if end.is_null() || *end != 0 || it.second.empty() {
            fatal(
                c"Flag --%s expects a number, got '%s'".p(),
                rt::va!(
                    rt::scoped(string::with_string_view(name, rt::zeroed!(allocator<i8>))).0.c_str(),
                    it.second.c_str()
                ),
            );
        }
        value
    }

    pub unsafe fn get_bool(&self, mut name: string_view, default_value: bool) -> bool {
        self.queried.emplace(name.p());
        let it = self.values.find_less(name.p());
        if eq_tree_const_iterator(it, self.values.end_2()) {
            return default_value;
        }
        let v = it.second.p();
        if eq_str(v, c"true".p()) || eq_str(v, c"1".p()) || eq_str(v, c"yes".p()) || eq_str(v, c"on".p()) {
            return true;
        }
        if eq_str(v, c"false".p()) || eq_str(v, c"0".p()) || eq_str(v, c"no".p()) || eq_str(v, c"off".p()) {
            return false;
        }
        fatal(
            c"Flag --%s expects a boolean, got '%s'".p(),
            rt::va!(rt::scoped(string::with_string_view(name, rt::zeroed!(allocator<i8>))).0.c_str(), v.c_str()),
        )
    }

    /// Splits a flag value on `separator`, dropping empty pieces.
    pub unsafe fn get_list(&self, ret: Ptr<vector<string, allocator<string>>>, name: string_view, separator: i8) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        rt::object!(
            string,
            value = self.get_string(
                name,
                Ptr::to(
                    &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0
                )
            )
        );
        let mut start: usize = 0;
        while start <= value.size() {
            let mut end = value.find_2(separator, start);
            if end == usize::MAX {
                end = value.size();
            }
            if end > start {
                rt::object!(string, t = value.substr(start, end.wrapping_sub(start)));
                ret.push_back(t);
            }
            start = end.wrapping_add(1);
        }
        core::mem::forget(_result);
    }

    /// Flags that were given but never queried through one of the getters.
    pub unsafe fn unused_flags(&self, ret: Ptr<vector<string, allocator<string>>>) {
        *ret.m() = vector::new();
        let _unused = rt::guard(ret);
        let begin = self.values.begin();
        let end = self.values.end_2();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let name = parts.first.p();
            if tree::eq_tree_const_iterator(self.queried.find_mut(name), self.queried.end_mut()) {
                ret.push_back_copy_3(name);
            }
            begin.inc();
        }
        core::mem::forget(_unused);
    }

    /// Human readable rendering of all flags (for logs and event files).
    pub unsafe fn to_string(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _result = rt::guard(ret);
        let begin = self.values.begin();
        let end = self.values.end_2();
        while ne_tree_const_iterator(begin, end) {
            let parts = begin.deref();
            let name = parts.first.p();
            let value = parts.second.p();
            if !ret.empty() {
                ret.add_assign_i8(b' ' as i8);
            }
            ret.add_assign_2(c"--".p());
            ret.add_assign(name);
            ret.add_assign_i8(b'=' as i8);
            ret.add_assign(value);
            begin.inc();
        }
        for p in rt::each(self.positional.begin().__i, self.positional.end().__i) {
            if !ret.empty() {
                ret.add_assign_i8(b' ' as i8);
            }
            ret.add_assign(p);
        }
        core::mem::forget(_result);
    }
}
