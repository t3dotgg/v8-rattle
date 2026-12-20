// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-math.cc

use crate::lib::optional::optional;
use crate::lib::tuple::get_xsum_result;
use crate::src::base::vector::vector_of_array_ref;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_iterator::iterable_for_each_no_allow_js_execution;
use crate::src::builtins::builtins_math_xsum::{Xsum, XsumResult};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{AllocationType, MAX_SAFE_INTEGER_UINT64};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_null_or_undefined;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn builtin_impl_math_sum_precise(args: BuiltinArguments, mut isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let items = args.at_or_undefined(isolate, 1);
    // 1. Perform ? RequireObjectCoercible(items).
    if is_null_or_undefined(items.deref_object()) {
        let isolate_2 = isolate;
        return Isolate::throw(
            isolate_2,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate_2),
                    MessageTemplate::CalledOnNullOrUndefined,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Math.sumPrecise".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    rt::local!(xsum = Xsum::construct());
    let mut only_ints = false;
    let mut int_sum: isize = 0;
    let max_iteration: u32 = u32::MAX;
    // Assume that MAX_ITERATIONS integer additions cannot not overflow.
    let int_visitor = BuiltinImplMathSumPreciseClosure_2 { only_ints: &raw mut only_ints, int_sum: &raw mut int_sum };
    let double_visitor = BuiltinImplMathSumPreciseClosure { xsum };
    let generic_visitor =
        BuiltinImplMathSumPreciseClosure_3 { isolate: &raw mut isolate, only_ints: &raw mut only_ints, xsum };
    let mut max_count: usize = 0;
    if iterable_for_each_no_allow_js_execution(
        isolate,
        DirectHandle::<Object>::from_handle(items),
        int_visitor,
        double_visitor,
        generic_visitor,
        &raw mut max_count,
        optional::<usize>::from_v_2(MAX_SAFE_INTEGER_UINT64),
    )
    .is_null()
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    if only_ints {
        if max_count > max_iteration as usize {
            // This should be basically impossible. Externally mapped array
            // buffers could theoretically be that large.
            // If we ever hit this we need to add overflow checks to int_visitor.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IterableTooLargeToSum)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        return FactoryBase::<Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            int_sum as f64,
        )
        .deref_3()
        .base;
    }
    let mut res = Xsum::get_sum_precise(xsum);
    match *get_xsum_result::<XsumResult, 0>(&raw mut res) {
        XsumResult::MinusZero => {
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).minus_zero_value().base.base.base)
        }
        XsumResult::PlusInfinity => {
            FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                f64::INFINITY,
            )
            .deref_3()
            .base
        }
        XsumResult::MinusInfinity => {
            FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                -f64::INFINITY,
            )
            .deref_3()
            .base
        }
        XsumResult::NaN => {
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base)
        }
        XsumResult::Finite => {
            FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                *get_xsum_result::<f64, 1>(&raw mut res),
            )
            .deref_3()
            .base
        }
    }
}

impl CppBuiltin {
    pub unsafe fn MathSumPrecise(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_math_sum_precise(args, isolate).base.ptr()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinImplMathSumPreciseClosure_2 {
    pub only_ints: *mut bool,
    pub int_sum: *mut isize,
}

impl BuiltinImplMathSumPreciseClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: i32) -> bool {
        *(*this).only_ints = true;
        *(*this).int_sum = (*(*this).int_sum).wrapping_add(val as isize);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinImplMathSumPreciseClosure {
    pub xsum: *mut Xsum,
}

impl BuiltinImplMathSumPreciseClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, val: f64) -> bool {
        Xsum::add_for_sum_precise((*this).xsum, val);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinImplMathSumPreciseClosure_3 {
    pub isolate: *mut *mut Isolate,
    pub only_ints: *mut bool,
    pub xsum: *mut Xsum,
}

impl BuiltinImplMathSumPreciseClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: DirectHandle<Object>) -> bool {
        if !is_number(val.deref_object()) {
            let mut error_args: [DirectHandle<Object>; 2] = [
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>,
                    c"Iterator value".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_handle_string(Object::type_of(*(*this).isolate, val)),
            ];
            Isolate::throw(
                *(*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_object_2(
                        Isolate::factory(*(*this).isolate),
                        MessageTemplate::IsNotNumber,
                        vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut error_args)
                            .to_object_direct_handle_vector(),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *(*this).only_ints = false;
            return false;
        }
        Xsum::add_for_sum_precise((*this).xsum, Object::number_value_object(val.deref_object()));
        true
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, val: f64) -> bool;
}

impl Call for BuiltinImplMathSumPreciseClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, val: f64) -> bool { BuiltinImplMathSumPreciseClosure::call(this, val) }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, val: DirectHandle<Object>) -> bool;
}

impl Call_2 for BuiltinImplMathSumPreciseClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, val: DirectHandle<Object>) -> bool {
        BuiltinImplMathSumPreciseClosure_3::call(this, val)
    }
}
