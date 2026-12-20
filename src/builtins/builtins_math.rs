// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-math.cc

use crate::lib::__optional::optional::optional_usize;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_iterator::IterableForEach_0_Lambda_Lambda_Lambda;
use crate::src::builtins::builtins_math_xsum::{Xsum, xsum_result_};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{allocation_type, kMaxSafeIntegerUint64};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::tuple::{get_Result__Result__f64, get_f64_Result__f64};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle_Object, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::IsNullOrUndefined;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Builtin_Impl_MathSumPrecise(args: BuiltinArguments, mut isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let items = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    // 1. Perform ? RequireObjectCoercible(items).
    if IsNullOrUndefined(items.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kCalledOnNullOrUndefined,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Math.sumPrecise".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    rt::local!(xsum, Xsum);
    Xsum::ctor(xsum);
    let mut only_ints: bool = false;
    let mut int_sum: isize = 0;
    let kMaxIteration: u32 = u32::MAX;
    // Assume that kMaxIterations integer additions cannot not overflow.
    let int_visitor =
        Builtin_Impl_MathSumPrecise_Lambda_43 { only_ints: &raw mut only_ints, int_sum: &raw mut int_sum };
    let double_visitor = Builtin_Impl_MathSumPrecise_Lambda_49 { xsum };
    let generic_visitor =
        Builtin_Impl_MathSumPrecise_Lambda_55 { isolate: &raw mut isolate, only_ints: &raw mut only_ints, xsum };
    let mut max_count: usize = 0;
    if IterableForEach_0_Lambda_Lambda_Lambda(
        isolate,
        DirectHandle_Object::new_Object(items),
        int_visitor,
        double_visitor,
        generic_visitor,
        &raw mut max_count,
        optional_usize::__Cr_new_usize_ref_0_usize_ref_389_3b9da(kMaxSafeIntegerUint64),
    )
    .is_null()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if only_ints {
        if max_count > kMaxIteration as usize {
            // This should be basically impossible. Externally mapped array
            // buffers could theoretically be that large.
            // If we ever hit this we need to add overflow checks to int_visitor.
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kIterableTooLargeToSum)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        return FactoryBase_Factory::NewNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, int_sum as f64)
            .op_deref()
            .base;
    }
    let mut res = Xsum::GetSumPrecise(xsum);
    match *get_Result__Result__f64(&raw mut res) {
        xsum_result_::kMinusZero => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).minus_zero_value().base.base.base,
            );
        }
        xsum_result_::kPlusInfinity => {
            return FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                f64::INFINITY,
            )
            .op_deref()
            .base;
        }
        xsum_result_::kMinusInfinity => {
            return FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                -f64::INFINITY,
            )
            .op_deref()
            .base;
        }
        xsum_result_::kNaN => {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
            );
        }
        xsum_result_::kFinite => {
            return FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                *get_f64_Result__f64(&raw mut res),
            )
            .op_deref()
            .base;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl CppBuiltin {
    pub unsafe fn MathSumPrecise(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_MathSumPrecise(args, isolate).base.ptr()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_Impl_MathSumPrecise_Lambda_43 {
    pub only_ints: *mut bool,
    pub int_sum: *mut isize,
}

impl Builtin_Impl_MathSumPrecise_Lambda_43 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: i32) -> bool {
        *(*this).only_ints = true;
        *(*this).int_sum = (*(*this).int_sum).wrapping_add(val as isize);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_Impl_MathSumPrecise_Lambda_49 {
    pub xsum: *mut Xsum,
}

impl Builtin_Impl_MathSumPrecise_Lambda_49 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: f64) -> bool {
        Xsum::AddForSumPrecise((*this).xsum, val);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_Impl_MathSumPrecise_Lambda_55 {
    pub isolate: *mut *mut Isolate,
    pub only_ints: *mut bool,
    pub xsum: *mut Xsum,
}

impl Builtin_Impl_MathSumPrecise_Lambda_55 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: DirectHandle_Object) -> bool {
        if !IsNumber(val.op_deref()) {
            let mut error_args: [DirectHandle_Object; 2] = [
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(*(*this).isolate) as *mut FactoryBase_Factory,
                    c"Iterator value".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_String_(Object::TypeOf(*(*this).isolate, val)),
            ];
            Isolate::Throw(
                *(*this).isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Vector_const_DirectHandle_Object(
                        Isolate::factory(*(*this).isolate),
                        message_template::kIsNotNumber,
                        base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b(
                            &raw mut error_args,
                        )
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *(*this).only_ints = false;
            return false;
        }
        Xsum::AddForSumPrecise((*this).xsum, Object::NumberValue_Tagged_Object(val.op_deref()));
        true
    }
}
