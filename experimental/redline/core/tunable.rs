// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/tunable.cc, experimental/redline/core/tunable.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::copies::lib::algorithm::sort;
use crate::imports::{abort, stderr, strtod};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, add_str, add_str_copy, add_str_string, string};
use crate::lib::string_view::{cmp, eq, string_view};
use crate::lib::vector::vector;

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
    pub unsafe fn call(this: *const Self) -> f64 { (*this).value }

    #[inline]
    pub unsafe fn as_int(this: *const Self) -> i32 { rt::f64_to_i32((*this).value) }

    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { (*this).name }

    #[inline]
    pub unsafe fn default_value(this: *const Self) -> f64 { (*this).default }

    #[inline]
    pub unsafe fn min(this: *const Self) -> f64 { (*this).min }

    #[inline]
    pub unsafe fn max(this: *const Self) -> f64 { (*this).max }

    #[inline]
    pub unsafe fn doc(this: *const Self) -> string_view { (*this).doc }

    #[inline]
    pub unsafe fn is_default(this: *const Self) -> bool { (*this).value == (*this).default }
}

/// All tunables, by name (registered by their constructors).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TunableRegistry {
    pub tunables: vector<*mut Tunable, allocator<*mut Tunable>>,
}

impl TunableRegistry {
    #[inline]
    pub unsafe fn new() -> Self { Self { tunables: vector::<*mut Tunable, allocator<*mut Tunable>>::new() } }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        vector::<*mut Tunable, allocator<*mut Tunable>>::size(&raw const (*this).tunables)
    }
}

impl Tunable {
    pub unsafe fn construct(
        this: *mut Self,
        name: string_view,
        default_value: f64,
        min: f64,
        max: f64,
        doc: string_view,
    ) {
        (*this).name = name;
        (*this).value = default_value;
        (*this).default = default_value;
        (*this).min = min;
        (*this).max = max;
        (*this).doc = doc;
        TunableRegistry::register(TunableRegistry::instance(), this);
    }
}

impl TunableRegistry {
    pub unsafe fn instance() -> *mut Self {
        if INSTANCE_REGISTRY_GUARD.begin() {
            *INSTANCE_REGISTRY.p() = rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new());
            INSTANCE_REGISTRY_GUARD.end();
        }
        *INSTANCE_REGISTRY.p()
    }
}

pub static INSTANCE_REGISTRY: rt::Global<*mut TunableRegistry> = rt::Global::zeroed();

pub static INSTANCE_REGISTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TunableRegistry {
    pub unsafe fn register(this: *mut Self, tunable: *mut Tunable) {
        // Two declarations with the same name would silently diverge; refuse.
        if !Self::find(this, Tunable::name(tunable)).is_null() {
            rt::fprintf(
                *stderr.p(),
                c"redline: tunable '%.*s' declared twice\n".as_ptr(),
                rt::va!(Tunable::name(tunable).size() as i32, Tunable::name(tunable).data()),
            );
            abort();
        }
        vector::<*mut Tunable, allocator<*mut Tunable>>::push_back_copy(&raw mut (*this).tunables, tunable);
    }

    pub unsafe fn find(this: *const Self, name: string_view) -> *const Tunable {
        let mut begin = vector::<*mut Tunable, allocator<*mut Tunable>>::begin(&raw const (*this).tunables);
        let end = vector::<*mut Tunable, allocator<*mut Tunable>>::end(&raw const (*this).tunables);
        while !eq_wrap_iter_wrap_iter::<*mut Tunable>(begin, end) {
            let t = *begin.deref() as *const Tunable;
            if eq(Tunable::name(t), name) {
                return t;
            }
            __wrap_iter::<*const *mut Tunable>::inc(&raw mut begin);
        }
        std::ptr::null::<Tunable>()
    }

    /// Sets a tunable; false with *error for an unknown name or a value
    /// outside its range.
    pub unsafe fn set(this: *mut Self, name: string_view, value: f64, error: *mut string) -> bool {
        for t in rt::values(
            vector::<*mut Tunable, allocator<*mut Tunable>>::begin_mut(&raw mut (*this).tunables).__i,
            vector::<*mut Tunable, allocator<*mut Tunable>>::end_mut(&raw mut (*this).tunables).__i,
        ) {
            if !eq(Tunable::name(t), name) {
                continue;
            }
            if !isfinite_f64(value) || value < Tunable::min(t) || value > Tunable::max(t) {
                {
                    rt::temp!(t_2, string);
                    string_printf(
                        t_2.p(),
                        c"tunable '%.*s': %g is outside its range [%g, %g]".as_ptr(),
                        rt::va!(name.size() as i32, name.data(), value, Tunable::min(t), Tunable::max(t)),
                    );
                    string::assign_move(error, t_2.live());
                }
                return false;
            }
            (*t).value = value;
            return true;
        }
        {
            rt::temp!(t_2, string);
            string_printf(
                t_2.p(),
                c"unknown tunable '%.*s' (redline fuzz --help-tunables lists them)".as_ptr(),
                rt::va!(name.size() as i32, name.data()),
            );
            string::assign_move(error, t_2.live());
        }
        false
    }

    /// Parses "name=value[,name=value...]" (the --tunable flag).
    pub unsafe fn set_from_list(this: *mut Self, list: string_view, error: *mut string) -> bool {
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
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    add_str_string(
                        t_3.p(),
                        {
                            add_str(t_2.p(), c"--tunable expects NAME=VALUE, got '".as_ptr(), {
                                *t.p() = string::with_t(item, rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_2.live()
                        },
                        c"'".as_ptr(),
                    );
                    string::assign_move(error, t_3.live());
                }
                return false;
            }
            let mut end: *mut i8 = std::ptr::null_mut::<i8>();
            rt::scoped!(string, text = string::with_t(item.substr_i8(eq + 1, usize::MAX), rt::zeroed!(allocator<i8>)));
            let value = strtod(string::c_str(&raw const text), &raw mut end);
            if end as *const i8 == string::c_str(&raw const text) || *end != 0 {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"--tunable: '".as_ptr(), &raw const text);
                            t.live()
                        },
                        c"' is not a number".as_ptr(),
                    );
                    string::assign_move(error, t_2.live());
                }
                return false;
            }
            if !Self::set(this, item.substr_i8(0, eq), value, error) {
                return false;
            }
        }
        true
    }

    /// Back to the defaults (tests).
    pub unsafe fn reset(this: *mut Self) {
        for t in rt::values(
            vector::<*mut Tunable, allocator<*mut Tunable>>::begin_mut(&raw mut (*this).tunables).__i,
            vector::<*mut Tunable, allocator<*mut Tunable>>::end_mut(&raw mut (*this).tunables).__i,
        ) {
            (*t).value = (*t).default;
        }
    }

    /// sorted by name
    pub unsafe fn all(ret: *mut vector<*const Tunable, allocator<*const Tunable>>, this: *const Self) {
        *ret = vector::<*const Tunable, allocator<*const Tunable>>::with_first_first_tunable(
            vector::<*mut Tunable, allocator<*mut Tunable>>::begin(&raw const (*this).tunables),
            vector::<*mut Tunable, allocator<*mut Tunable>>::end(&raw const (*this).tunables),
        );
        let _all = rt::guard(ret);
        sort(
            vector::<*const Tunable, allocator<*const Tunable>>::begin_mut(ret),
            vector::<*const Tunable, allocator<*const Tunable>>::end_mut(ret),
            |a: *const Tunable, b: *const Tunable| {
                lt_strong_ordering_2(
                    cmp::<i8, CharTraitsI8>(Tunable::name(a), Tunable::name(b)),
                    CmpUnspecifiedParam { _empty: 0 },
                )
            },
        );
        core::mem::forget(_all);
    }

    /// One line per tunable: name = value (default, range)  doc.
    pub unsafe fn help(ret: *mut string, this: *const Self) {
        *ret = string::new();
        let _out = rt::guard(ret);
        {
            rt::object!(vector<*const Tunable, allocator<*const Tunable>>, range = Self::all(this));
            for t in rt::values(
                vector::<*const Tunable, allocator<*const Tunable>>::begin_mut(range).__i,
                vector::<*const Tunable, allocator<*const Tunable>>::end_mut(range).__i,
            ) {
                {
                    rt::temp!(t_2, string);
                    string_printf(
                        t_2.p(),
                        c"  %-52.*s = %-8g (default %g, range %g..%g)  %.*s\n".as_ptr(),
                        rt::va!(
                            Tunable::name(t).size() as i32,
                            Tunable::name(t).data(),
                            Tunable::call(t),
                            Tunable::default_value(t),
                            Tunable::min(t),
                            Tunable::max(t),
                            Tunable::doc(t).size() as i32,
                            Tunable::doc(t).data()
                        ),
                    );
                    string::add_assign(ret, t_2.live());
                }
            }
        }
        core::mem::forget(_out);
    }

    /// {"name": value} of the tunables that differ from their default.
    pub unsafe fn non_defaults_json(ret: *mut string, this: *const Self) {
        rt::scoped!(JsonObject, o = JsonObject::new());
        {
            rt::object!(vector<*const Tunable, allocator<*const Tunable>>, range = Self::all(this));
            for t in rt::values(
                vector::<*const Tunable, allocator<*const Tunable>>::begin_mut(range).__i,
                vector::<*const Tunable, allocator<*const Tunable>>::end_mut(range).__i,
            ) {
                if !Tunable::is_default(t) {
                    JsonObject::add_f64(&raw mut o, Tunable::name(t), Tunable::call(t));
                }
            }
        }
        JsonObject::to_string(ret, &raw const o);
    }

    /// {"name": value} of all tunables (the full configuration dump).
    pub unsafe fn all_json(ret: *mut string, this: *const Self) {
        rt::scoped!(JsonObject, o = JsonObject::new());
        {
            rt::object!(vector<*const Tunable, allocator<*const Tunable>>, range = Self::all(this));
            for t in rt::values(
                vector::<*const Tunable, allocator<*const Tunable>>::begin_mut(range).__i,
                vector::<*const Tunable, allocator<*const Tunable>>::end_mut(range).__i,
            ) {
                JsonObject::add_f64(&raw mut o, Tunable::name(t), Tunable::call(t));
            }
        }
        JsonObject::to_string(ret, &raw const o);
    }
}
