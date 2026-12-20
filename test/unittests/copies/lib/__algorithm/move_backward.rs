//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move_backward.h

use crate::experimental::fuzztests::modules_fuzztest::SourceModuleSpec;
use crate::imports::Json_op_assign_Value_ref_527df;
use crate::lib::__algorithm::in_out_result::{__in_out_result, __in_out_result_bd83};
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::json::value::Value;
use crate::lib::string::basic_string;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters_2ac9, __copy_move_unwrap_iters_5267, __copy_move_unwrap_iters_5b69,
    __copy_move_unwrap_iters_8997, __copy_move_unwrap_iters_8df9, __copy_move_unwrap_iters_a7bb,
    __copy_move_unwrap_iters_e4b8, __copy_move_unwrap_iters_f0ad,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{Module, RecursionGroup, SubType};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

impl __move_backward_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_Value_ptr_Value_ptr_Value_ptr(
        self,
        __first: *mut Value,
        __last: *mut Value,
        mut __result: *mut Value,
    ) -> __in_out_result<*mut Value, *mut Value> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut Value>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Value>(last_iter);
            __result = __result.sub(1);
            Json_op_assign_Value_ref_527df(__result, a_1);
        }
        __in_out_result::<*mut Value, *mut Value> { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_CopyableAny_ptr_82e8(
        self,
        __first: *mut CopyableAny,
        __last: *mut CopyableAny,
        mut __result: *mut CopyableAny,
    ) -> __in_out_result<*mut CopyableAny, *mut CopyableAny> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut CopyableAny>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<CopyableAny>(last_iter);
            __result = __result.sub(1);
            CopyableAny::internal_op_assign_CopyableAny_ref_dd759(__result, a_1);
        }
        __in_out_result::<*mut CopyableAny, *mut CopyableAny> { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ef37(
        self,
        __first: *mut DictionaryEntry<basic_string<i8>>,
        __last: *mut DictionaryEntry<basic_string<i8>>,
        mut __result: *mut DictionaryEntry<basic_string<i8>>,
    ) -> __in_out_result_bd83 {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut DictionaryEntry<basic_string<i8>>>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<DictionaryEntry<basic_string<i8>>>(
                last_iter,
            );
            __result = __result.sub(1);
            DictionaryEntry::<basic_string<i8>>::internal_op_assign_DictionaryEntry_string_ref_ce695(__result, a_1);
        }
        __in_out_result_bd83 { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_a051(
        self,
        __first: *mut SourceModuleSpec,
        __last: *mut SourceModuleSpec,
        mut __result: *mut SourceModuleSpec,
    ) -> __in_out_result<*mut SourceModuleSpec, *mut SourceModuleSpec> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut SourceModuleSpec>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SourceModuleSpec>(last_iter);
            __result = __result.sub(1);
            SourceModuleSpec::op_assign(__result, a_1);
        }
        __in_out_result::<*mut SourceModuleSpec, *mut SourceModuleSpec> { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ed0f(
        self,
        __first: *mut NonTrivial_i32,
        __last: *mut NonTrivial_i32,
        mut __result: *mut NonTrivial_i32,
    ) -> __in_out_result<*mut NonTrivial_i32, *mut NonTrivial_i32> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut NonTrivial_i32>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<NonTrivial_i32>(last_iter);
            __result = __result.sub(1);
            NonTrivial_i32::local_op_assign_NonTrivial_i32_ref_1919a(__result, a_1);
        }
        __in_out_result::<*mut NonTrivial_i32, *mut NonTrivial_i32> { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_Module_ptr_Module_ptr_Module_ptr(
        self,
        __first: *mut Module,
        __last: *mut Module,
        mut __result: *mut Module,
    ) -> __in_out_result<*mut Module, *mut Module> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut Module>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Module>(last_iter);
            __result = __result.sub(1);
            Module::op_assign(__result, a_1);
        }
        __in_out_result::<*mut Module, *mut Module> { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_2611(
        self,
        __first: *mut RecursionGroup,
        __last: *mut RecursionGroup,
        mut __result: *mut RecursionGroup,
    ) -> __in_out_result<*mut RecursionGroup, *mut RecursionGroup> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut RecursionGroup>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<RecursionGroup>(last_iter);
            __result = __result.sub(1);
            RecursionGroup::op_assign(__result, a_1);
        }
        __in_out_result::<*mut RecursionGroup, *mut RecursionGroup> { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_SubType_ptr_bcf1(
        self,
        __first: *mut SubType,
        __last: *mut SubType,
        mut __result: *mut SubType,
    ) -> __in_out_result<*mut SubType, *mut SubType> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut SubType>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SubType>(last_iter);
            __result = __result.sub(1);
            SubType::op_assign(__result, a_1);
        }
        __in_out_result::<*mut SubType, *mut SubType> { __in_: original_last_iter, __out_: __result }
    }
}

#[inline]
pub unsafe fn __move_backward_08bf(
    __first: *mut Value,
    __last: *mut Value,
    __result: *mut Value,
) -> __in_out_result<*mut Value, *mut Value> {
    __copy_move_unwrap_iters_e4b8(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_0d16(
    __first: *mut CopyableAny,
    __last: *mut CopyableAny,
    __result: *mut CopyableAny,
) -> __in_out_result<*mut CopyableAny, *mut CopyableAny> {
    __copy_move_unwrap_iters_a7bb(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_583e(
    __first: *mut DictionaryEntry<basic_string<i8>>,
    __last: *mut DictionaryEntry<basic_string<i8>>,
    __result: *mut DictionaryEntry<basic_string<i8>>,
) -> __in_out_result_bd83 {
    __copy_move_unwrap_iters_5b69(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_9dd5(
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    __result: *mut SourceModuleSpec,
) -> __in_out_result<*mut SourceModuleSpec, *mut SourceModuleSpec> {
    __copy_move_unwrap_iters_8997(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_38ae(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> __in_out_result<*mut NonTrivial_i32, *mut NonTrivial_i32> {
    __copy_move_unwrap_iters_8df9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_a017(
    __first: *mut Module,
    __last: *mut Module,
    __result: *mut Module,
) -> __in_out_result<*mut Module, *mut Module> {
    __copy_move_unwrap_iters_5267(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_c569(
    __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
    __result: *mut RecursionGroup,
) -> __in_out_result<*mut RecursionGroup, *mut RecursionGroup> {
    __copy_move_unwrap_iters_2ac9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_0df6(
    __first: *mut SubType,
    __last: *mut SubType,
    __result: *mut SubType,
) -> __in_out_result<*mut SubType, *mut SubType> {
    __copy_move_unwrap_iters_f0ad(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward_Value_ptr_Value_ptr(
    __first: *mut Value,
    __last: *mut Value,
    __result: *mut Value,
) -> *mut Value {
    __move_backward_08bf(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_CopyableAny_ptr_CopyableAny_ptr(
    __first: *mut CopyableAny,
    __last: *mut CopyableAny,
    __result: *mut CopyableAny,
) -> *mut CopyableAny {
    __move_backward_0d16(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_4efd(
    __first: *mut DictionaryEntry<basic_string<i8>>,
    __last: *mut DictionaryEntry<basic_string<i8>>,
    __result: *mut DictionaryEntry<basic_string<i8>>,
) -> *mut DictionaryEntry<basic_string<i8>> {
    __move_backward_583e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_6788(
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    __result: *mut SourceModuleSpec,
) -> *mut SourceModuleSpec {
    __move_backward_9dd5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_63c3(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    __move_backward_38ae(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Module_ptr_Module_ptr(
    __first: *mut Module,
    __last: *mut Module,
    __result: *mut Module,
) -> *mut Module {
    __move_backward_a017(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_6a4a(
    __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
    __result: *mut RecursionGroup,
) -> *mut RecursionGroup {
    __move_backward_c569(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_SubType_ptr_SubType_ptr(
    __first: *mut SubType,
    __last: *mut SubType,
    __result: *mut SubType,
) -> *mut SubType {
    __move_backward_0df6(__first, __last, __result).__out_
}
