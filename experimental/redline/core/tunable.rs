// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/tunable.cc, experimental/redline/core/tunable.h

use crate::experimental::redline::base::json::JsonObject;
use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::copies::lib::__algorithm::sort::sort_03d2;
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Tunable_ptr_ptr, op_eq___wrap_iter_const_Tunable_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__vector::vector::{vector_Tunable_ptr, vector_const_Tunable_ptr};
use crate::imports::{abort, stderr, strtod};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string,
};
use crate::lib::string_view::{
    __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96, op_eq_i8_char_traits_i8_1, string_view,
};

impl Tunable {
    pub unsafe fn ctor(this: *mut Self, name: string_view, default_value: f64, min: f64, max: f64, doc: string_view) {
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
    // static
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
                rt::va!(
                    Tunable::name(tunable).__Cr_size_const_ed89c() as i32,
                    Tunable::name(tunable).__Cr_data_const_6cc5d()
                ),
            );
            abort();
        }
        vector_Tunable_ptr::push_back(&raw mut (*this).tunables_, &raw const tunable);
    }

    pub unsafe fn Find(this: *const Self, name: string_view) -> *const Tunable {
        let mut begin_1 = vector_Tunable_ptr::begin_const(&raw const (*this).tunables_);
        let end_1 = vector_Tunable_ptr::end_const(&raw const (*this).tunables_);
        while !op_eq___wrap_iter_const_Tunable_ptr_ptr_ref(begin_1, end_1) {
            let t = *begin_1.op_deref() as *const Tunable;
            if op_eq_i8_char_traits_i8_1(Tunable::name(t), name) {
                return t;
            }
            __wrap_iter_const_Tunable_ptr_ptr::op_inc(&raw mut begin_1);
        }
        std::ptr::null::<Tunable>()
    }

    pub unsafe fn Set(this: *mut Self, name: string_view, value: f64, error: *mut string) -> bool {
        for t in rt::values(
            vector_Tunable_ptr::begin(&raw mut (*this).tunables_).__i_,
            vector_Tunable_ptr::end(&raw mut (*this).tunables_).__i_,
        ) {
            if !op_eq_i8_char_traits_i8_1(Tunable::name(t), name) {
                continue;
            }
            if !isfinite_f64(value) || value < Tunable::min(t) || value > Tunable::max(t) {
                {
                    rt::temp!(t_1, string);
                    StringPrintf(
                        t_1.p(),
                        c"tunable '%.*s': %g is outside its range [%g, %g]".as_ptr(),
                        rt::va!(
                            name.__Cr_size_const_ed89c() as i32,
                            name.__Cr_data_const_6cc5d(),
                            value,
                            Tunable::min(t),
                            Tunable::max(t)
                        ),
                    );
                    string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
                };
                return false;
            }
            (*t).value_ = value;
            return true;
        }
        {
            rt::temp!(t_2, string);
            StringPrintf(
                t_2.p(),
                c"unknown tunable '%.*s' (redline fuzz --help-tunables lists them)".as_ptr(),
                rt::va!(name.__Cr_size_const_ed89c() as i32, name.__Cr_data_const_6cc5d()),
            );
            string::__Cr_op_assign_string_ref_7549b(error, t_2.live())
        };
        false
    }

    pub unsafe fn SetFromList(this: *mut Self, list: string_view, error: *mut string) -> bool {
        let mut start: usize = 0;
        while start < list.__Cr_size_const_ed89c() {
            let mut comma: usize = list.find(b',' as i8, start);
            if comma == usize::MAX {
                comma = list.__Cr_size_const_ed89c();
            }
            let item: string_view = list.__Cr_substr_usize_usize_const_620df(start, comma.wrapping_sub(start));
            start = comma.wrapping_add(1);
            if item.__Cr_empty_const_13357() {
                continue;
            }
            let eq: usize = item.find(b'=' as i8, 0);
            if eq == usize::MAX {
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(
                                t_2.p(),
                                c"--tunable expects NAME=VALUE, got '".as_ptr(),
                                {
                                    string::ctor_string_view_0(t_3.p(), item, rt::zeroed!(allocator_i8));
                                    t_3.live()
                                },
                            );
                            t_2.live()
                        },
                        c"'".as_ptr(),
                    );
                    string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
                };
                return false;
            }
            let mut end: *mut i8 = std::ptr::null_mut::<i8>();
            let mut text = rt::room!(string);
            string::ctor_string_view_0(
                &raw mut text,
                item.__Cr_substr_usize_usize_const_620df(eq.wrapping_add(1), usize::MAX),
                rt::zeroed!(allocator_i8),
            );
            let _text = rt::guard(&raw mut text);
            let value = strtod(string::c_str(&raw const text), &raw mut end);
            if end as *const i8 == string::c_str(&raw const text) || *end != 0 {
                {
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_4.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_5.p(), c"--tunable: '".as_ptr(), &raw const text);
                            t_5.live()
                        },
                        c"' is not a number".as_ptr(),
                    );
                    string::__Cr_op_assign_string_ref_7549b(error, t_4.live())
                };
                return false;
            }
            if !Self::Set(this, item.__Cr_substr_usize_usize_const_620df(0, eq), value, error) {
                return false;
            }
        }
        true
    }

    pub unsafe fn Reset(this: *mut Self) {
        for t in rt::values(
            vector_Tunable_ptr::begin(&raw mut (*this).tunables_).__i_,
            vector_Tunable_ptr::end(&raw mut (*this).tunables_).__i_,
        ) {
            (*t).value_ = (*t).default_;
        }
    }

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
        _all.forget();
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
    pub unsafe fn Help(ret: *mut string, this: *const Self) {
        string::ctor(ret);
        let _out = rt::guard(ret);
        {
            let mut range_1 = rt::room!(vector_const_Tunable_ptr);
            Self::All(&raw mut range_1, this);
            let ___range1 = rt::guard(&raw mut range_1);
            for t in rt::values(
                vector_const_Tunable_ptr::begin(&raw mut range_1).__i_,
                vector_const_Tunable_ptr::end(&raw mut range_1).__i_,
            ) {
                {
                    rt::temp!(t_1, string);
                    StringPrintf(
                        t_1.p(),
                        c"  %-52.*s = %-8g (default %g, range %g..%g)  %.*s\n".as_ptr(),
                        rt::va!(
                            Tunable::name(t).__Cr_size_const_ed89c() as i32,
                            Tunable::name(t).__Cr_data_const_6cc5d(),
                            Tunable::call(t),
                            Tunable::default_value(t),
                            Tunable::min(t),
                            Tunable::max(t),
                            Tunable::doc(t).__Cr_size_const_ed89c() as i32,
                            Tunable::doc(t).__Cr_data_const_6cc5d()
                        ),
                    );
                    string::op_add_assign_string_ref(ret, t_1.live())
                };
            }
        }
        _out.forget();
    }

    pub unsafe fn NonDefaultsJson(ret: *mut string, this: *const Self) {
        let mut o = rt::room!(JsonObject);
        JsonObject::ctor(&raw mut o);
        let _o = rt::guard(&raw mut o);
        {
            let mut range_1 = rt::room!(vector_const_Tunable_ptr);
            Self::All(&raw mut range_1, this);
            let ___range1 = rt::guard(&raw mut range_1);
            for t in rt::values(
                vector_const_Tunable_ptr::begin(&raw mut range_1).__i_,
                vector_const_Tunable_ptr::end(&raw mut range_1).__i_,
            ) {
                if !Tunable::is_default(t) {
                    JsonObject::Add(&raw mut o, Tunable::name(t), Tunable::call(t));
                }
            }
        }
        JsonObject::ToString(ret, &raw const o);
    }

    pub unsafe fn AllJson(ret: *mut string, this: *const Self) {
        let mut o = rt::room!(JsonObject);
        JsonObject::ctor(&raw mut o);
        let _o = rt::guard(&raw mut o);
        {
            let mut range_1 = rt::room!(vector_const_Tunable_ptr);
            Self::All(&raw mut range_1, this);
            let ___range1 = rt::guard(&raw mut range_1);
            for t in rt::values(
                vector_const_Tunable_ptr::begin(&raw mut range_1).__i_,
                vector_const_Tunable_ptr::end(&raw mut range_1).__i_,
            ) {
                JsonObject::Add(&raw mut o, Tunable::name(t), Tunable::call(t));
            }
        }
        JsonObject::ToString(ret, &raw const o);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tunable {
    pub name_: string_view,
    pub value_: f64,
    pub default_: f64,
    pub min_: f64,
    pub max_: f64,
    pub doc_: string_view,
}

impl Tunable {
    #[inline]
    pub unsafe fn call(this: *const Self) -> f64 { (*this).value_ }

    #[inline]
    pub unsafe fn AsInt(this: *const Self) -> i32 { rt::f64_to_i32((*this).value_) }

    #[inline]
    pub unsafe fn name(this: *const Self) -> string_view { (*this).name_ }

    #[inline]
    pub unsafe fn default_value(this: *const Self) -> f64 { (*this).default_ }

    #[inline]
    pub unsafe fn min(this: *const Self) -> f64 { (*this).min_ }

    #[inline]
    pub unsafe fn max(this: *const Self) -> f64 { (*this).max_ }

    #[inline]
    pub unsafe fn doc(this: *const Self) -> string_view { (*this).doc_ }

    #[inline]
    pub unsafe fn is_default(this: *const Self) -> bool { (*this).value_ == (*this).default_ }
}

// All tunables, by name (registered by their constructors).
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
