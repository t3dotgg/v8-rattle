// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/tunable.cc, experimental/redline/core/tunable.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::log::string_printf;
use crate::imports::{abort, stderr, strtod};
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp_2};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::allocator;
use crate::lib::string::{add_str, add_str_copy, add_string, string};
use crate::lib::string_view::{cmp, eq, string_view};
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

// Tunables: the numbers inside generators, mutators and the engine that
// used to be literals ("insert 1-3 fields", "replace by a literal with
// probability 0.15"). Each one has a name that says who owns it
// (`generators.ObjectDecl.max_fields`, `mutators.Input.literal_chance`), a
// default, a range and one line of documentation, and can be set from the
// configuration:
//
//   "tunables": {"generators.ObjectDecl.max_fields": 5}
//   --tunable=generators.ObjectDecl.max_fields=5,mutators.Input.literal_chance=0.3
//
// An unknown name or a value outside the range is an error at startup.
// `redline fuzz --help-tunables` lists them all; the `start` event records
// the ones that differ from their default.
//
// Declare one at namespace scope next to its use:
//
//   REDLINE_TUNABLE(kObjectDeclMaxExtraFields,
//   "generators.ObjectDecl.max_extra_fields", 3, 0, 32,
//                   "fields an object literal gets beyond the first
//                   (geometric)");
//   ...
//   int fields = 1 + r.small_count(kObjectDeclMaxExtraFields.as_int());
//
// Convention: a tunable's default is exactly the number it replaced, so the
// code reads as before; "max_extra_*" names the n in `1 + small_count(n)`.
//
// Reading a tunable is a plain load; values are set once, before the
// workers start.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tunable {
    pub name: string_view,
    pub value: f64,
    pub default: f64,
    pub min: f64,
    pub max: f64,
    pub doc: string_view,
}

impl Tunable {
    #[inline]
    pub unsafe fn call(&self) -> f64 { self.value }

    #[inline]
    pub unsafe fn as_int(&self) -> i32 { rt::f64_to_i32(self.value) }

    #[inline]
    pub unsafe fn name(&self) -> string_view { self.name }

    #[inline]
    pub unsafe fn default_value(&self) -> f64 { self.default }

    #[inline]
    pub unsafe fn min(&self) -> f64 { self.min }

    #[inline]
    pub unsafe fn max(&self) -> f64 { self.max }

    #[inline]
    pub unsafe fn doc(&self) -> string_view { self.doc }

    #[inline]
    pub unsafe fn is_default(&self) -> bool { self.value == self.default }
}

/// All tunables, by name (registered by their constructors).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TunableRegistry {
    pub tunables: vector<Ptr<Tunable>, allocator<Ptr<Tunable>>>,
}

impl TunableRegistry {
    #[inline]
    pub unsafe fn new() -> Self { Self { tunables: vector::new() } }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.tunables.size() }
}

impl Tunable {
    pub unsafe fn construct(&self, name: string_view, default_value: f64, min: f64, max: f64, doc: string_view) {
        self.m().name = name;
        self.m().value = default_value;
        self.m().default = default_value;
        self.m().min = min;
        self.m().max = max;
        self.m().doc = doc;
        TunableRegistry::instance().register(self.p());
    }
}

impl TunableRegistry {
    pub unsafe fn instance() -> Ptr<Self> {
        if INSTANCE_REGISTRY_GUARD.begin() {
            *INSTANCE_REGISTRY.p().m() = rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new());
            INSTANCE_REGISTRY_GUARD.end();
        }
        *INSTANCE_REGISTRY.p()
    }
}

pub static INSTANCE_REGISTRY: rt::Global<Ptr<TunableRegistry>> = rt::Global::zeroed();

pub static INSTANCE_REGISTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TunableRegistry {
    pub unsafe fn register(&self, tunable: Ptr<Tunable>) {
        // Two declarations with the same name would silently diverge; refuse.
        if !self.find(tunable.name()).is_null() {
            rt::fprintf(
                *stderr.p(),
                c"redline: tunable '%.*s' declared twice\n".p(),
                rt::va!(tunable.name().size() as i32, tunable.name().data()),
            );
            abort();
        }
        self.tunables.push_back_copy(tunable);
    }

    pub unsafe fn find(&self, name: string_view) -> Ptr<Tunable> {
        let begin = self.tunables.begin();
        let end = self.tunables.end();
        while !eq_wrap_iter(begin, end) {
            let t = *begin.deref();
            if eq(t.name(), name) {
                return t;
            }
            begin.inc();
        }
        Ptr::null()
    }

    /// Sets a tunable; false with *error for an unknown name or a value
    /// outside its range.
    pub unsafe fn set(&self, name: string_view, value: f64, error: Ptr<string>) -> bool {
        for t in rt::values(self.tunables.begin_mut().__i, self.tunables.end_mut().__i) {
            if !eq(t.name(), name) {
                continue;
            }
            if !isfinite_f64(value) || value < t.min() || value > t.max() {
                {
                    rt::object!(
                        string,
                        t_2 = string_printf(
                            c"tunable '%.*s': %g is outside its range [%g, %g]".p(),
                            rt::va!(name.size() as i32, name.data(), value, t.min(), t.max())
                        )
                    );
                    error.assign_move(t_2);
                }
                return false;
            }
            t.m().value = value;
            return true;
        }
        {
            rt::object!(
                string,
                t_2 = string_printf(
                    c"unknown tunable '%.*s' (redline fuzz --help-tunables lists them)".p(),
                    rt::va!(name.size() as i32, name.data())
                )
            );
            error.assign_move(t_2);
        }
        false
    }

    /// Parses "name=value[,name=value...]" (the --tunable flag).
    pub unsafe fn set_from_list(&self, list: string_view, error: Ptr<string>) -> bool {
        let mut start: usize = 0;
        while start < list.size() {
            let mut comma = list.find_i8(b',' as i8, start);
            if comma == usize::MAX {
                comma = list.size();
            }
            let item = list.substr_i8(start, comma.wrapping_sub(start));
            start = comma.wrapping_add(1);
            if item.empty() {
                continue;
            }
            let eq = item.find_i8(b'=' as i8, 0);
            if eq == usize::MAX {
                {
                    rt::scoped!(string, t = string::with_string_view(item, rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_2 = add_str(c"--tunable expects NAME=VALUE, got '".p(), t.p()));
                    rt::object!(string, t_3 = add_string(t_2, c"'".p()));
                    error.assign_move(t_3);
                }
                return false;
            }
            let mut end: Ptr<i8> = Ptr::null();
            rt::scoped!(
                string,
                text = string::with_string_view(
                    item.substr_i8(eq.wrapping_add(1), usize::MAX),
                    rt::zeroed!(allocator<i8>)
                )
            );
            let value = strtod(text.c_str().raw(), end.p().raw());
            if end == text.c_str() || *end != 0 {
                {
                    rt::object!(string, t = add_str_copy(c"--tunable: '".p(), text.p()));
                    rt::object!(string, t_2 = add_string(t, c"' is not a number".p()));
                    error.assign_move(t_2);
                }
                return false;
            }
            if !self.set(item.substr_i8(0, eq), value, error) {
                return false;
            }
        }
        true
    }

    /// Back to the defaults (tests).
    pub unsafe fn reset(&self) {
        for t in rt::values(self.tunables.begin_mut().__i, self.tunables.end_mut().__i) {
            t.m().value = t.default;
        }
    }

    /// sorted by name
    pub unsafe fn all(&self, ret: Ptr<vector<Ptr<Tunable>, allocator<Ptr<Tunable>>>>) {
        *ret.m() = vector::with_first_first_3(self.tunables.begin(), self.tunables.end());
        let _all = rt::guard(ret);
        sort_with_comp_2::<_, Ptr<Tunable>, Ptr<Ptr<Tunable>>, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<Tunable>>>>>(
            ret.begin_mut(),
            ret.end_mut(),
            |a: Ptr<Tunable>, b: Ptr<Tunable>| {
                lt_strong_ordering_2(cmp(a.name(), b.name()), CmpUnspecifiedParam { _empty: 0 })
            },
        );
        core::mem::forget(_all);
    }

    /// One line per tunable: name = value (default, range)  doc.
    pub unsafe fn help(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _out = rt::guard(ret);
        {
            rt::object!(vector<Ptr<Tunable>, allocator<Ptr<Tunable>>>, range = self.all());
            for t in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                rt::object!(
                    string,
                    t_2 = string_printf(
                        c"  %-52.*s = %-8g (default %g, range %g..%g)  %.*s\n".p(),
                        rt::va!(
                            t.name().size() as i32,
                            t.name().data(),
                            t.call(),
                            t.default_value(),
                            t.min(),
                            t.max(),
                            t.doc().size() as i32,
                            t.doc().data()
                        )
                    )
                );
                ret.add_assign(t_2);
            }
        }
        core::mem::forget(_out);
    }

    /// {"name": value} of the tunables that differ from their default.
    pub unsafe fn non_defaults_json(&self, ret: Ptr<string>) {
        rt::scoped!(JsonObject, o = JsonObject::new());
        {
            rt::object!(vector<Ptr<Tunable>, allocator<Ptr<Tunable>>>, range = self.all());
            for t in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                if !t.is_default() {
                    o.add_f64(t.name(), t.call());
                }
            }
        }
        o.to_string(ret);
    }

    /// {"name": value} of all tunables (the full configuration dump).
    pub unsafe fn all_json(&self, ret: Ptr<string>) {
        rt::scoped!(JsonObject, o = JsonObject::new());
        {
            rt::object!(vector<Ptr<Tunable>, allocator<Ptr<Tunable>>>, range = self.all());
            for t in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                o.add_f64(t.name(), t.call());
            }
        }
        o.to_string(ret);
    }
}
