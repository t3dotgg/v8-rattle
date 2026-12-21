// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-math.cc

use crate::lib::optional::optional_2;
use crate::lib::tuple::get_xsum_result;
use crate::src::base::vector::vector_of_2;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_iterator::iterable_for_each_no_allow_js_execution;
use crate::src::builtins::builtins_math_xsum::{Xsum, XsumResult};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{AllocationType, MAX_SAFE_INTEGER_UINT64};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_null_or_undefined;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn builtin_impl_math_sum_precise(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let items = args.at_or_undefined(isolate, 1);
    // 1. Perform ? RequireObjectCoercible(items).
    if is_null_or_undefined(items.deref_object()) {
        let isolate_2 = isolate;
        return isolate_2.throw(
            TaggedObject::from_tagged_impl(
                isolate_2
                    .factory()
                    .new_type_error_with_args_string_handle(
                        MessageTemplate::CalledOnNullOrUndefined,
                        isolate.factory().new_string_from_ascii_checked(c"Math.sumPrecise".p(), AllocationType::Young),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    rt::local!(xsum = Xsum::construct());
    let mut only_ints = false;
    let mut int_sum: isize = 0;
    let max_iteration: u32 = u32::MAX;
    // Assume that MAX_ITERATIONS integer additions cannot not overflow.
    let int_visitor = {
        let only_ints = only_ints.p();
        let int_sum = int_sum.p();
        move |val: i32| -> bool {
            *only_ints.m() = true;
            *int_sum.m() = (*int_sum).wrapping_add(val as isize);
            true
        }
    };
    let double_visitor = move |val: f64| -> bool {
        rt::dcheck!(!only_ints);
        xsum.add_for_sum_precise(val);
        true
    };
    let generic_visitor = {
        let only_ints = only_ints.p();
        move |val: DirectHandle<Object, Handle<Object>>| -> bool {
            if !is_number(val.deref_object()) {
                let mut error_args: [DirectHandle<Object, Handle<Object>>; 2] = [
                    DirectHandle::<Object, Handle<Object>>::from_handle_string(
                        isolate.factory().new_string_from_ascii_checked(c"Iterator value".p(), AllocationType::Young),
                    ),
                    DirectHandle::<Object, Handle<Object>>::from_handle_string(Object::type_of(isolate, val)),
                ];
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_object(
                                MessageTemplate::IsNotNumber,
                                vector_of_2(error_args.p()).to_vector(),
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                *only_ints.m() = false;
                return false;
            }
            rt::dcheck!(!*only_ints);
            xsum.add_for_sum_precise(Object::number_value_object(val.deref_object()));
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
        max_count.p(),
        optional_2::from_value_2(MAX_SAFE_INTEGER_UINT64),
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
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate.factory().new_type_error(MessageTemplate::IterableTooLargeToSum).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        return isolate.factory().new_number_young(int_sum as f64).deref().base;
    }
    let mut res = xsum.get_sum_precise();
    match *get_xsum_result::<XsumResult, _>(res.p()) {
        XsumResult::MinusZero => {
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).minus_zero_value().base.base.base)
        }
        XsumResult::PlusInfinity => isolate.factory().new_number_young(f64::INFINITY).deref().base,
        XsumResult::MinusInfinity => isolate.factory().new_number_young(-f64::INFINITY).deref().base,
        XsumResult::NaN => {
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base)
        }
        XsumResult::Finite => isolate.factory().new_number_young(*get_xsum_result::<f64, _>(res.p())).deref().base,
    }
}

impl CppBuiltin {
    pub unsafe fn MathSumPrecise(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_math_sum_precise(args, isolate).ptr()
    }
}
