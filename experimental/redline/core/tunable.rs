// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/tunable.cc, experimental/redline/core/tunable.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::copies::lib::__algorithm::sort::sort_03d2;
use crate::imports::{abort, stderr, strtod};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_Tunable_ptr, vector_const_Tunable_ptr};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
};
use crate::lib::string_view::{
    __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96, basic_string_view, op_eq_i8_char_traits_i8_1,
};

impl Tunable {
    pub unsafe fn ctor(
        this: *mut Self,
        name: basic_string_view<i8, char_traits_i8>,
        default_value: f64,
        min: f64,
        max: f64,
        doc: basic_string_view<i8, char_traits_i8>,
    ) {
        (*this).name_ = name;
        (*this).value_ = default_value;
        (*this).default_ = default_value;
        (*this).min_ = min;
        (*this).max_ = max;
        (*this).doc_ = doc;
        TunableRegistry::Register(TunableRegistry::Instance(), this);
    }
}

impl TunableRegistry {
    pub unsafe fn Instance() -> *mut Self {
        if TunableRegistry_Instance_registry_guard.begin() {
            *TunableRegistry_Instance_registry.p() =
                rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new());
            TunableRegistry_Instance_registry_guard.end();
        }
        *TunableRegistry_Instance_registry.p()
    }
}

pub static TunableRegistry_Instance_registry: rt::Global<*mut TunableRegistry> = rt::Global::zeroed();

pub static TunableRegistry_Instance_registry_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TunableRegistry {
    pub unsafe fn Register(this: *mut Self, tunable: *mut Tunable) {
        // Two declarations with the same name would silently diverge; refuse.
        if !Self::Find(this, Tunable::name(tunable)).is_null() {
            rt::fprintf(
                *stderr.p(),
                c"redline: tunable '%.*s' declared twice\n".as_ptr(),
                rt::va!(Tunable::name(tunable).size() as i32, Tunable::name(tunable).data()),
            );
            abort();
        }
        vector_Tunable_ptr::__Cr_push_back_T_7444b(&raw mut (*this).tunables_, tunable);
    }

    pub unsafe fn Find(this: *const Self, name: basic_string_view<i8, char_traits_i8>) -> *const Tunable {
        let mut begin_1 = vector_Tunable_ptr::begin_const(&raw const (*this).tunables_);
        let end_1 = vector_Tunable_ptr::end_const(&raw const (*this).tunables_);
        while !__Cr_op_eq_T_T_1f82b::<*mut Tunable>(begin_1, end_1) {
            let t = *begin_1.op_deref() as *const Tunable;
            if op_eq_i8_char_traits_i8_1(Tunable::name(t), name) {
                return t;
            }
            __wrap_iter::<*const *mut Tunable>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        std::ptr::null::<Tunable>()
    }

    /// Sets a tunable; false with *error for an unknown name or a value
    /// outside its range.
    pub unsafe fn Set(
        this: *mut Self,
        name: basic_string_view<i8, char_traits_i8>,
        value: f64,
        error: *mut basic_string<i8>,
    ) -> bool {
        for t in rt::values(
            vector_Tunable_ptr::begin(&raw mut (*this).tunables_).__i_,
            vector_Tunable_ptr::end(&raw mut (*this).tunables_).__i_,
        ) {
            if !op_eq_i8_char_traits_i8_1(Tunable::name(t), name) {
                continue;
            }
            if !isfinite_f64(value) || value < Tunable::min(t) || value > Tunable::max(t) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringPrintf(
                        t_1.p(),
                        c"tunable '%.*s': %g is outside its range [%g, %g]".as_ptr(),
                        rt::va!(name.size() as i32, name.data(), value, Tunable::min(t), Tunable::max(t)),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
                }
                return false;
            }
            (*t).value_ = value;
            return true;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            StringPrintf(
                t_2.p(),
                c"unknown tunable '%.*s' (redline fuzz --help-tunables lists them)".as_ptr(),
                rt::va!(name.size() as i32, name.data()),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
        }
        false
    }

    /// Parses "name=value[,name=value...]" (the --tunable flag).
    pub unsafe fn SetFromList(
        this: *mut Self,
        list: basic_string_view<i8, char_traits_i8>,
        error: *mut basic_string<i8>,
    ) -> bool {
        let mut start: usize = 0;
        while start < list.size() {
            let mut comma = list.find(b',' as i8, start);
            if comma == usize::MAX {
                comma = list.size();
            }
            let item = list.__Cr_substr_usize_usize_const_620df(start, comma.wrapping_sub(start));
            start = comma.wrapping_add(1);
            if item.empty() {
                continue;
            }
            let eq = item.find(b'=' as i8, 0);
            if eq == usize::MAX {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(
                                t_2.p(),
                                c"--tunable expects NAME=VALUE, got '".as_ptr(),
                                {
                                    <basic_string<i8>>::ctor_string_view_0(t_3.p(), item, rt::zeroed!(allocator<i8>));
                                    t_3.live()
                                },
                            );
                            t_2.live()
                        },
                        c"'".as_ptr(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
                }
                return false;
            }
            let mut end: *mut i8 = std::ptr::null_mut::<i8>();
            rt::local!(text, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(
                text,
                item.__Cr_substr_usize_usize_const_620df(eq.wrapping_add(1), usize::MAX),
                rt::zeroed!(allocator<i8>),
            );
            let _text = rt::guard(text);
            let value = strtod(<basic_string<i8>>::__Cr_c_str_const_e0295(text), &raw mut end);
            if end as *const i8 == <basic_string<i8>>::__Cr_c_str_const_e0295(text) || *end != 0 {
                {
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_4.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_5.p(), c"--tunable: '".as_ptr(), text);
                            t_5.live()
                        },
                        c"' is not a number".as_ptr(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_4.live());
                }
                return false;
            }
            if !Self::Set(this, item.__Cr_substr_usize_usize_const_620df(0, eq), value, error) {
                return false;
            }
        }
        true
    }

    /// Back to the defaults (tests).
    pub unsafe fn Reset(this: *mut Self) {
        for t in rt::values(
            vector_Tunable_ptr::begin(&raw mut (*this).tunables_).__i_,
            vector_Tunable_ptr::end(&raw mut (*this).tunables_).__i_,
        ) {
            (*t).value_ = (*t).default_;
        }
    }

    /// sorted by name
    pub unsafe fn All(ret: *mut vector_const_Tunable_ptr, this: *const Self) {
        vector_const_Tunable_ptr::ctor_46d5(
            ret,
            vector_Tunable_ptr::begin_const(&raw const (*this).tunables_),
            vector_Tunable_ptr::end_const(&raw const (*this).tunables_),
        );
        let _all = rt::guard(ret);
        sort_03d2(
            vector_const_Tunable_ptr::begin(ret),
            vector_const_Tunable_ptr::end(ret),
            TunableRegistry_All_Lambda { _empty: 0 },
        );
        core::mem::forget(_all);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TunableRegistry_All_Lambda {
    pub _empty: u8,
}

impl TunableRegistry_All_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const Tunable, b: *const Tunable) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96(Tunable::name(a), Tunable::name(b)),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }
}

impl TunableRegistry {
    /// One line per tunable: name = value (default, range)  doc.
    pub unsafe fn Help(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::ctor(ret);
        let _out = rt::guard(ret);
        {
            rt::local!(range_1, vector_const_Tunable_ptr);
            Self::All(range_1, this);
            let _range_1 = rt::guard(range_1);
            for t in
                rt::values(vector_const_Tunable_ptr::begin(range_1).__i_, vector_const_Tunable_ptr::end(range_1).__i_)
            {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringPrintf(
                        t_1.p(),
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
                    <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
                }
            }
        }
        core::mem::forget(_out);
    }

    /// {"name": value} of the tunables that differ from their default.
    pub unsafe fn NonDefaultsJson(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(o, JsonObject);
        JsonObject::ctor(o);
        let _o = rt::guard(o);
        {
            rt::local!(range_1, vector_const_Tunable_ptr);
            Self::All(range_1, this);
            let _range_1 = rt::guard(range_1);
            for t in
                rt::values(vector_const_Tunable_ptr::begin(range_1).__i_, vector_const_Tunable_ptr::end(range_1).__i_)
            {
                if !Tunable::is_default(t) {
                    JsonObject::Add(o, Tunable::name(t), Tunable::call(t));
                }
            }
        }
        JsonObject::ToString(ret, o);
    }

    /// {"name": value} of all tunables (the full configuration dump).
    pub unsafe fn AllJson(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(o, JsonObject);
        JsonObject::ctor(o);
        let _o = rt::guard(o);
        {
            rt::local!(range_1, vector_const_Tunable_ptr);
            Self::All(range_1, this);
            let _range_1 = rt::guard(range_1);
            for t in
                rt::values(vector_const_Tunable_ptr::begin(range_1).__i_, vector_const_Tunable_ptr::end(range_1).__i_)
            {
                JsonObject::Add(o, Tunable::name(t), Tunable::call(t));
            }
        }
        JsonObject::ToString(ret, o);
    }
}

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
//   int fields = 1 + r.SmallCount(kObjectDeclMaxExtraFields.AsInt());
//
// Convention: a tunable's default is exactly the number it replaced, so the
// code reads as before; "max_extra_*" names the n in `1 + SmallCount(n)`.
//
// Reading a tunable is a plain load; values are set once, before the
// workers start.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tunable {
    pub name_: basic_string_view<i8, char_traits_i8>,
    pub value_: f64,
    pub default_: f64,
    pub min_: f64,
    pub max_: f64,
    pub doc_: basic_string_view<i8, char_traits_i8>,
}

impl Tunable {
    #[inline]
    pub unsafe fn call(this: *const Self) -> f64 { (*this).value_ }

    #[inline]
    pub unsafe fn AsInt(this: *const Self) -> i32 { rt::f64_to_i32((*this).value_) }

    #[inline]
    pub unsafe fn name(this: *const Self) -> basic_string_view<i8, char_traits_i8> { (*this).name_ }

    #[inline]
    pub unsafe fn default_value(this: *const Self) -> f64 { (*this).default_ }

    #[inline]
    pub unsafe fn min(this: *const Self) -> f64 { (*this).min_ }

    #[inline]
    pub unsafe fn max(this: *const Self) -> f64 { (*this).max_ }

    #[inline]
    pub unsafe fn doc(this: *const Self) -> basic_string_view<i8, char_traits_i8> { (*this).doc_ }

    #[inline]
    pub unsafe fn is_default(this: *const Self) -> bool { (*this).value_ == (*this).default_ }
}

/// All tunables, by name (registered by their constructors).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TunableRegistry {
    pub tunables_: vector_Tunable_ptr,
}

impl TunableRegistry {
    #[inline]
    pub unsafe fn new() -> Self { Self { tunables_: vector_Tunable_ptr::new() } }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector_Tunable_ptr::size(&raw const (*this).tunables_) }
}
