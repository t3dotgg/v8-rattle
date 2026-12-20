//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h

use crate::lib::__functional::operations::{less, less_string};
use crate::lib::__utility::default_three_way_comparator::{
    __default_three_way_comparator_i8_array_string, __default_three_way_comparator_string_string,
};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_i8_array_string,
    __lazy_synth_three_way_comparator_less_string_string, __lazy_synth_three_way_comparator_less_string_string_string,
};
use crate::lib::string::string;
use crate::src::torque::copies::lib::__functional::operations::less_SourceId;
use crate::src::torque::copies::lib::__utility::default_three_way_comparator::{
    __Cr___default_three_way_comparator_i8_array_string_15b43,
    __Cr___default_three_way_comparator_i8_array_string_77144,
    __Cr___default_three_way_comparator_i8_array_string_c9ffb,
    __Cr___default_three_way_comparator_i8_array_string_da422, __default_three_way_comparator_64ee,
};
use crate::src::torque::copies::lib::__utility::pair::pair_TorqueMacro_ptr_SourceId;
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::earley_parser::Item;
use crate::src::torque::global_context::CppInclude;
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Type, TypeLess};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_SourceId_SourceId_SourceId {
    pub __comp_: *const less_SourceId,
    pub __lhs_: *const SourceId,
    pub __rhs_: *const SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_fn_fn {
    pub __comp_: *const less,
    pub __lhs_: *const Option<unsafe fn(*mut *const i8) -> bool>,
    pub __rhs_: *const Option<unsafe fn(*mut *const i8) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_7388 {
    pub __comp_: *const less,
    pub __lhs_: *const *const ExternMacro,
    pub __rhs_: *const *const ExternMacro,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_5838 {
    pub __comp_: *const less,
    pub __lhs_: *const *const Item,
    pub __rhs_: *const *const Item,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_CppInclude_CppInclude {
    pub __comp_: *const less,
    pub __lhs_: *const CppInclude,
    pub __rhs_: *const CppInclude,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_48ef {
    pub __comp_: *const less,
    pub __lhs_: *const DefinitionLocation,
    pub __rhs_: *const DefinitionLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_SourceId_SourceId {
    pub __comp_: *const less,
    pub __lhs_: *const SourceId,
    pub __rhs_: *const SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_ebe4 {
    pub __comp_: *const CompareUnconstrainedTypes,
    pub __lhs_: *const *mut InstanceTypeTree,
    pub __rhs_: *const *mut InstanceTypeTree,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_TypeLess_214e {
    pub __comp_: *const TypeLess,
    pub __lhs_: *const *const Type,
    pub __rhs_: *const *const Type,
}

impl __lazy_compare_result_less_SourceId_SourceId_SourceId {
    #[inline]
    pub unsafe fn new(__comp: *const less_SourceId, __lhs: *const SourceId, __rhs: *const SourceId) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_fn_fn {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const Option<unsafe fn(*mut *const i8) -> bool>,
        __rhs: *const Option<unsafe fn(*mut *const i8) -> bool>,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_7388 {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *const ExternMacro, __rhs: *const *const ExternMacro) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_5838 {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *const Item, __rhs: *const *const Item) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_CppInclude_CppInclude {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const CppInclude, __rhs: *const CppInclude) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_48ef {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const DefinitionLocation, __rhs: *const DefinitionLocation) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_SourceId_SourceId {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const SourceId, __rhs: *const SourceId) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_ebe4 {
    #[inline]
    pub unsafe fn new(
        __comp: *const CompareUnconstrainedTypes,
        __lhs: *const *mut InstanceTypeTree,
        __rhs: *const *mut InstanceTypeTree,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_TypeLess_214e {
    #[inline]
    pub unsafe fn new(__comp: *const TypeLess, __lhs: *const *const Type, __rhs: *const *const Type) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_SourceId_SourceId_SourceId {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_fn_fn {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_fn_ref_fn_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_7388 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_5ce4(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_5838 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Item_ptr_ref_Item_ptr_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_CppInclude_CppInclude {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_CppInclude_ref_CppInclude_ref((*this).__lhs_, (*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_48ef {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_4b02((*this).__lhs_, (*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_SourceId_SourceId {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_SourceId_ref_SourceId_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_ebe4 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_TypeLess_214e {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_SourceId_SourceId_SourceId {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_fn_fn {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_fn_ref_fn_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_7388 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_5ce4(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_5838 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Item_ptr_ref_Item_ptr_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_CppInclude_CppInclude {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_CppInclude_ref_CppInclude_ref((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_48ef {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_4b02((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_SourceId_SourceId {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_SourceId_ref_SourceId_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_ebe4 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_TypeLess_214e {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

// This class provides three way comparison between _LHS and _RHS as efficiently as possible. This can be specialized if
// a comparator only compares part of the object, potentially allowing an efficient three way comparison between the
// subobjects. The specialization should use the __lazy_synth_three_way_comparator for the subobjects to achieve this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_SourceId_SourceId_SourceId {
    pub __comp_: *const less_SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_fn_fn {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_d6fd {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_baf2 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_CppInclude_CppInclude {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_a57c {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_SourceId_SourceId {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_a2de {
    pub __comp_: *const CompareUnconstrainedTypes,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_TypeLess_3836 {
    pub __comp_: *const TypeLess,
}

impl __lazy_synth_three_way_comparator_less_SourceId_SourceId_SourceId {
    #[inline]
    pub unsafe fn new(__comp: *const less_SourceId) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_fn_fn {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_d6fd {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_baf2 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_CppInclude_CppInclude {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_a57c {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_SourceId_SourceId {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_a2de {
    #[inline]
    pub unsafe fn new(__comp: *const CompareUnconstrainedTypes) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_TypeLess_3836 {
    #[inline]
    pub unsafe fn new(__comp: *const TypeLess) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_SourceId_SourceId_SourceId {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const SourceId,
        __rhs: *const SourceId,
    ) -> __lazy_compare_result_less_SourceId_SourceId_SourceId {
        __lazy_compare_result_less_SourceId_SourceId_SourceId::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_fn_fn {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Option<unsafe fn(*mut *const i8) -> bool>,
        __rhs: *const Option<unsafe fn(*mut *const i8) -> bool>,
    ) -> __lazy_compare_result_less_fn_fn {
        __lazy_compare_result_less_fn_fn::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_d6fd {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const ExternMacro,
        __rhs: *const *const ExternMacro,
    ) -> __lazy_compare_result_less_7388 {
        __lazy_compare_result_less_7388::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_baf2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const Item,
        __rhs: *const *const Item,
    ) -> __lazy_compare_result_less_5838 {
        __lazy_compare_result_less_5838::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_CppInclude_CppInclude {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const CppInclude,
        __rhs: *const CppInclude,
    ) -> __lazy_compare_result_less_CppInclude_CppInclude {
        __lazy_compare_result_less_CppInclude_CppInclude::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_a57c {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const DefinitionLocation,
        __rhs: *const DefinitionLocation,
    ) -> __lazy_compare_result_less_48ef {
        __lazy_compare_result_less_48ef::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_SourceId_SourceId {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const SourceId,
        __rhs: *const SourceId,
    ) -> __lazy_compare_result_less_SourceId_SourceId {
        __lazy_compare_result_less_SourceId_SourceId::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_a2de {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut InstanceTypeTree,
        __rhs: *const *mut InstanceTypeTree,
    ) -> __lazy_compare_result_ebe4 {
        __lazy_compare_result_ebe4::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_TypeLess_3836 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const Type,
        __rhs: *const *const Type,
    ) -> __lazy_compare_result_TypeLess_214e {
        __lazy_compare_result_TypeLess_214e::new((*this).__comp_, __lhs, __rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_i8_array_string_84591 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_251b {
    pub _empty: u8,
}

impl __lazy_synth_three_way_comparator_less_string_string_string {
    #[inline]
    pub unsafe fn __Cr_new_less_string_ref_fa6d3(p1: less_string) -> Self { Self { _empty: 0 } }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_84591 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_i8_array_string {
    #[inline]
    pub unsafe fn __Cr_new_less_ref_7db70(p1: less) -> Self { Self { _empty: 0 } }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a {
    #[inline]
    pub unsafe fn __Cr_new_less_ref_93535(p1: less) -> Self { Self { _empty: 0 } }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8 {
    #[inline]
    pub unsafe fn __Cr_new_less_ref_33ce3(p1: less) -> Self { Self { _empty: 0 } }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60 {
    #[inline]
    pub unsafe fn __Cr_new_less_ref_34e86(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_251b {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_string_string {
    #[inline]
    pub unsafe fn __Cr_new_less_ref_d5727(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_string_string_string {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_d7329(
        __lhs: *const string,
        __rhs: *const string,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_ea652(
            __default_three_way_comparator_string_string::__Cr_call_string_ref_string_ref_ee37c(__lhs, __rhs),
        )
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_84591 {
    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 10], __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_ea652(__Cr___default_three_way_comparator_i8_array_string_c9ffb::call(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_i8_array_string {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_9dac1(
        __lhs: *const [i8; 3],
        __rhs: *const string,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_ea652(
            __default_three_way_comparator_i8_array_string::__Cr_call_i8_array_ref_string_ref_ca4ec(__lhs, __rhs),
        )
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_d888c(
        __lhs: *const [i8; 4],
        __rhs: *const string,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_ea652(
            __Cr___default_three_way_comparator_i8_array_string_15b43::__Cr_call_i8_array_ref_string_ref_e6a00(
                __lhs, __rhs,
            ),
        )
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_839e7(
        __lhs: *const [i8; 5],
        __rhs: *const string,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_ea652(
            __Cr___default_three_way_comparator_i8_array_string_da422::__Cr_call_i8_array_ref_string_ref_17a81(
                __lhs, __rhs,
            ),
        )
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_9db12(
        __lhs: *const [i8; 7],
        __rhs: *const string,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_ea652(
            __Cr___default_three_way_comparator_i8_array_string_77144::__Cr_call_i8_array_ref_string_ref_9379b(
                __lhs, __rhs,
            ),
        )
    }
}

impl __lazy_synth_three_way_comparator_less_251b {
    #[inline]
    pub unsafe fn call(
        __lhs: pair_TorqueMacro_ptr_SourceId,
        __rhs: pair_TorqueMacro_ptr_SourceId,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_ea652(__default_three_way_comparator_64ee::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_string_string {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_f3111(
        __lhs: *const string,
        __rhs: *const string,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_ea652(
            __default_three_way_comparator_string_string::__Cr_call_string_ref_string_ref_ee37c(__lhs, __rhs),
        )
    }
}
