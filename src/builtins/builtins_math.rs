// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-math.cc

use std::ptr;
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
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_null_or_undefined;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn builtin_impl_math_sum_precise(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let items = args.at_or_undefined(isolate, 1);
    // 1. Perform ? RequireObjectCoercible(items).
    if is_null_or_undefined(items.deref_object()) {
        let isolate_2 = isolate;
        return Isolate::throw(
            isolate_2,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate_2),
                    MessageTemplate::CalledOnNullOrUndefined,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Math.sumPrecise".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    rt::local!(xsum = Xsum::construct());
    let mut only_ints = false;
    let mut int_sum: isize = 0;
    let max_iteration: u32 = u32::MAX;
    // Assume that MAX_ITERATIONS integer additions cannot not overflow.
    let int_visitor = {
        let only_ints = &raw mut only_ints;
        let int_sum = &raw mut int_sum;
        move |val: i32| -> bool {
            *only_ints = true;
            *int_sum = (*int_sum).wrapping_add(val as isize);
            true
        }
    };
    let double_visitor = move |val: f64| -> bool {
        rt::dcheck!(!only_ints);
        Xsum::add_for_sum_precise(xsum, val);
        true
    };
    let generic_visitor = {
        let only_ints = &raw mut only_ints;
        move |val: DirectHandle<Object>| -> bool {
            if !is_number(val.deref_object()) {
                let mut error_args: [DirectHandle<Object>; 2] = [
                    DirectHandle::<Object>::from_handle_string(FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Iterator value".as_ptr(),
                        AllocationType::Young,
                    )),
                    DirectHandle::<Object>::from_handle_string(Object::type_of(isolate, val)),
                ];
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_object(
                            Isolate::factory(isolate),
                            MessageTemplate::IsNotNumber,
                            vector_of_array_ref(&raw mut error_args).to_vector(),
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    ptr::null_mut(),
                    false,
                );
                *only_ints = false;
                return false;
            }
            rt::dcheck!(!*only_ints);
            Xsum::add_for_sum_precise(xsum, Object::number_value_object(val.deref_object()));
            true
        }
    };
    let mut max_count: usize = 0;
    if iterable_for_each_no_allow_js_execution(
        isolate,
        DirectHandle::from_handle(items),
        int_visitor,
        double_visitor,
        generic_visitor,
        &raw mut max_count,
        optional::from_value_2(MAX_SAFE_INTEGER_UINT64),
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
                ptr::null_mut(),
                false,
            );
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        return FactoryBase::<Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            int_sum as f64,
        )
        .deref_2()
        .base;
    }
    let mut res = Xsum::get_sum_precise(xsum);
    match *get_xsum_result::<XsumResult, _>(&raw mut res) {
        XsumResult::MinusZero => {
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).minus_zero_value().base.base.base)
        }
        XsumResult::PlusInfinity => {
            FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                f64::INFINITY,
            )
            .deref_2()
            .base
        }
        XsumResult::MinusInfinity => {
            FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                -f64::INFINITY,
            )
            .deref_2()
            .base
        }
        XsumResult::NaN => {
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base)
        }
        XsumResult::Finite => {
            FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                *get_xsum_result::<f64, _>(&raw mut res),
            )
            .deref_2()
            .base
        }
    }
}

impl CppBuiltin {
    pub unsafe fn MathSumPrecise(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_math_sum_precise(args, isolate).base.ptr()
    }
}
