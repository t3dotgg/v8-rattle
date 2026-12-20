// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/advance.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__iterator::iterator_traits::{
    bidirectional_iterator_tag, forward_iterator_tag, input_iterator_tag, random_access_iterator_tag,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr};
use crate::lib::__ranges::iota_view::iota_view_i32_i32___iterator;
use crate::lib::__utility::convert_to_integral::{__Cr___convert_to_integral_isize_0cb1d, __convert_to_integral};
use crate::src::codegen::handler_table::HandlerTable_LookupReturn_Iterator_;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::register_allocator::{LiveRange, TopLevelLiveRange, UseInterval, UsePosition};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__iterator::move_iterator::{
    move_iterator_02cd, move_iterator_1808, move_iterator_9eee, move_iterator___wrap_iter_PooledPage_ptr,
    move_iterator___wrap_iter_unique_ptr_Task_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_Value_ptr_6149b, __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_0d59, __wrap_iter_1158,
    __wrap_iter_545b, __wrap_iter_5547, __wrap_iter_56e2, __wrap_iter_6549, __wrap_iter_7cd1, __wrap_iter_90f4,
    __wrap_iter_93dc, __wrap_iter_9fa1, __wrap_iter_AddressRegion_ptr, __wrap_iter_BasePage_ptr_ptr,
    __wrap_iter_CaseInfo_ptr, __wrap_iter_SpillSlotInfo_ptr, __wrap_iter_Tagged_HeapObject_ptr,
    __wrap_iter_WasmCompilationUnit_ptr, __wrap_iter_WasmExport_ptr, __wrap_iter_bf30, __wrap_iter_const_Entry_ptr,
    __wrap_iter_const_SourcePositionTuple_ptr, __wrap_iter_const_i32_ptr, __wrap_iter_const_pair_i32_i32_ptr,
    __wrap_iter_const_pair_u32_u32_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_const_usize_ptr, __wrap_iter_ed40,
    __wrap_iter_i32_ptr, __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_238d, __tree_const_iterator_3e30, __tree_const_iterator_5034, __tree_const_iterator_6c4e,
    __tree_const_iterator_7fff, __tree_const_iterator_AddressRegion_518b, __tree_const_iterator_Segment_007c,
    __tree_const_iterator_Segment_0c68, __tree_const_iterator_String16_d93e, __tree_const_iterator_dbcb,
};
use crate::src::copies::lib::__utility::pair::pair_i32_Node_ptr;
use crate::src::copies::lib::deque::__deque_iterator_fe89;
use crate::src::copies::lib::map::__map_const_iterator_ad15;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_FlatHashSetPolicy_i32_iterator;
use crate::src::flags::flags_impl::Flag;
use crate::src::regexp::regexp_ast::Tree;
use crate::src::sandbox::segmented_table::{
    SegmentedTable_6649_WriteIterator, SegmentedTable_JSDispatchEntry_536870912_WriteIterator,
};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData_BuiltinLookupEntry;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::third_party::abseil_cpp::absl::container::internal::btree::btree_iterator_d9da;
use crate::third_party::inspector_protocol::crdtp::protocol_core::DeserializerDescriptor_Field;

#[inline]
pub unsafe fn __advance_iterator(
    __i: *mut raw_hash_set_FlatHashSetPolicy_i32_iterator,
    mut __n: isize,
    p3: input_iterator_tag,
) {
    while __n > 0 {
        raw_hash_set_FlatHashSetPolicy_i32_iterator::op_inc(__i);
        __n = __n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __advance_5f7a(__i: *mut btree_iterator_d9da, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            btree_iterator_d9da::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            btree_iterator_d9da::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_4b9c(__i: *mut __map_const_iterator_ad15, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __map_const_iterator_ad15::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __map_const_iterator_ad15::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_0124(__i: *mut __tree_const_iterator_5034, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_5034::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_5034::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_3595(__i: *mut __tree_const_iterator_6c4e, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_6c4e::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_6c4e::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_e795(__i: *mut __tree_const_iterator_238d, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_238d::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_238d::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_c59c(__i: *mut __tree_const_iterator_7fff, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_7fff::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_7fff::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_6259(__i: *mut __tree_const_iterator_dbcb, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_dbcb::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_dbcb::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_d370(
    __i: *mut __tree_const_iterator_AddressRegion_518b,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_AddressRegion_518b::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_AddressRegion_518b::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_571c(
    __i: *mut __tree_const_iterator_Segment_0c68,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_Segment_0c68::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_Segment_0c68::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_d8d5(
    __i: *mut __tree_const_iterator_Segment_007c,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_Segment_007c::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_Segment_007c::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_f0c6(__i: *mut __tree_const_iterator_3e30, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_3e30::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_3e30::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_e2ed(
    __i: *mut __tree_const_iterator_String16_d93e,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_String16_d93e::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_String16_d93e::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __Cr___advance_WriteIterator_WriteIterator_ref_isize_bidirectional_iterator__55411(
    __i: *mut SegmentedTable_JSDispatchEntry_536870912_WriteIterator,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            SegmentedTable_JSDispatchEntry_536870912_WriteIterator::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            SegmentedTable_JSDispatchEntry_536870912_WriteIterator::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __Cr___advance_WriteIterator_WriteIterator_ref_isize_bidirectional_iterator__d3af6(
    __i: *mut SegmentedTable_6649_WriteIterator,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            SegmentedTable_6649_WriteIterator::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            SegmentedTable_6649_WriteIterator::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_Iterator_(
    __i: *mut HandlerTable_LookupReturn_Iterator_,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    HandlerTable_LookupReturn_Iterator_::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_i8_ptr(__i: *mut *mut i8, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_const_i8_ptr(__i: *mut *const i8, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __Cr___advance_const_u16_ptr_u16_ptr_ref_isize_random_access_iterator_tag_57_1eea5(
    __i: *mut *const u16,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_const_i32_ptr(__i: *mut *const i32, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_const_u8_ptr(__i: *mut *const u8, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_const_u32_ptr(__i: *mut *const u32, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __Cr___advance_const_u16_ptr_u16_ptr_ref_isize_random_access_iterator_tag_57_75ae6(
    __i: *mut *const u16,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_const_MemoryRange_ptr(
    __i: *mut *const MemoryRange,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_const_BuiltinLookupEntry_ptr(
    __i: *mut *const EmbeddedData_BuiltinLookupEntry,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_const_UseInterval_ptr(
    __i: *mut *const UseInterval,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_0428(__i: *mut *const TrappingInstructionData, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_const_Field_ptr(
    __i: *mut *const DeserializerDescriptor_Field,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_5d7e(__i: *mut __deque_iterator_fe89, __n: isize, p3: random_access_iterator_tag) {
    __deque_iterator_fe89::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_i8_ptr(__i: *mut __wrap_iter_i8_ptr, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_i8_ptr::__Cr_op_add_assign_isize_03c50(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_const_i8_ptr(
    __i: *mut __wrap_iter_const_i8_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_i8_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_const_i32_ptr(
    __i: *mut __wrap_iter_const_i32_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_i32_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_79d8(__i: *mut __wrap_iter_56e2, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_56e2::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_c7f0(__i: *mut __wrap_iter_const_pair_i32_i32_ptr, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_const_pair_i32_i32_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_de64(__i: *mut __wrap_iter_6549, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_6549::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_f77e(__i: *mut __wrap_iter_bf30, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_bf30::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_583d(__i: *mut __wrap_iter_5547, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_5547::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_ebd0(__i: *mut __wrap_iter_1158, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_1158::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_6972(__i: *mut __wrap_iter_7cd1, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_7cd1::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_cf17(__i: *mut __wrap_iter_90f4, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_90f4::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_64bc(__i: *mut __wrap_iter_93dc, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_93dc::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_4d58(__i: *mut __wrap_iter_9fa1, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_9fa1::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_24a7(__i: *mut __wrap_iter_const_pair_u32_u32_ptr, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_const_pair_u32_u32_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_const_u8_ptr(
    __i: *mut __wrap_iter_const_u8_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_u8_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_const_usize_ptr(
    __i: *mut __wrap_iter_const_usize_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_usize_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_const_u16_ptr(
    __i: *mut __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __Cr___wrap_iter_const_u16_ptr_b8fd7::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_f89f(
    __i: *mut __wrap_iter_const_SourcePositionTuple_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_SourcePositionTuple_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_const_Entry_ptr(
    __i: *mut __wrap_iter_const_Entry_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_Entry_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_const_Value_ptr(
    __i: *mut __Cr___wrap_iter_const_Value_ptr_6149b,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __Cr___wrap_iter_const_Value_ptr_6149b::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_BasePage_ptr_ptr(
    __i: *mut __wrap_iter_BasePage_ptr_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_BasePage_ptr_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_i32_ptr(__i: *mut __wrap_iter_i32_ptr, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_i32_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_1cf7(__i: *mut __wrap_iter_0d59, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_0d59::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_9d3e(__i: *mut __wrap_iter_ed40, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_ed40::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_e6e1(__i: *mut __wrap_iter_545b, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_545b::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_u8_ptr(__i: *mut __wrap_iter_u8_ptr, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_u8_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_AddressRegion_ptr(
    __i: *mut __wrap_iter_AddressRegion_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_AddressRegion_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_2527(__i: *mut __wrap_iter_Tagged_HeapObject_ptr, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_Tagged_HeapObject_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_CaseInfo_ptr(
    __i: *mut __wrap_iter_CaseInfo_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_CaseInfo_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_SpillSlotInfo_ptr(
    __i: *mut __wrap_iter_SpillSlotInfo_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_SpillSlotInfo_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_3039(
    __i: *mut __wrap_iter_WasmCompilationUnit_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_WasmCompilationUnit_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_WasmExport_ptr(
    __i: *mut __wrap_iter_WasmExport_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_WasmExport_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_852e(
    __i: *mut move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    move_iterator___wrap_iter_unique_ptr_Task_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_3e2c(__i: *mut move_iterator_1808, __n: isize, p3: random_access_iterator_tag) {
    move_iterator_1808::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_f2a7(
    __i: *mut move_iterator___wrap_iter_PooledPage_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    move_iterator___wrap_iter_PooledPage_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_a6f3(__i: *mut move_iterator_9eee, __n: isize, p3: random_access_iterator_tag) {
    move_iterator_9eee::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_1b94(__i: *mut move_iterator_02cd, __n: isize, p3: random_access_iterator_tag) {
    move_iterator_02cd::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_pair_i32_Node_ptr_ptr(
    __i: *mut *mut pair_i32_Node_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_u8_ptr(__i: *mut *mut u8, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_Flag_ptr(__i: *mut *mut Flag, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_Instruction_ptr_ptr(
    __i: *mut *mut *mut Instruction,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_ScheduleGraphNode_ptr_ptr(
    __i: *mut *mut *mut InstructionScheduler_ScheduleGraphNode,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_LiveRange_ptr_ptr(__i: *mut *mut *mut LiveRange, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_Node_ptr_ptr(__i: *mut *mut *mut Node, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_ObjectData_ptr_ptr(__i: *mut *mut *mut ObjectData, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_TopLevelLiveRange_ptr_ptr(
    __i: *mut *mut *mut TopLevelLiveRange,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_UseInterval_ptr(__i: *mut *mut UseInterval, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_UsePosition_ptr_ptr(
    __i: *mut *mut *mut UsePosition,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_const_UsePosition_ptr_ptr(
    __i: *mut *const *mut UsePosition,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_const_Block_ptr_ptr(__i: *mut *const *mut Block, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_Case_ptr(__i: *mut *mut SwitchOp_Case, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_Tree_ptr_ptr(__i: *mut *mut *mut Tree, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_WasmCode_ptr_ptr(__i: *mut *mut *mut WasmCode, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn advance_Iterator__isize_isize_0(__i: *mut HandlerTable_LookupReturn_Iterator_, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_Iterator_(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_4644(__i: *mut btree_iterator_d9da, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_5f7a(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_iterator_isize_isize_0(__i: *mut raw_hash_set_FlatHashSetPolicy_i32_iterator, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    rt::check!(n >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"advance.h:69: libc++ Hardening assertion __has_bidirectional_iterator_category<_InputIter>::value || __n >= 0 failed: std::advance: Can only pass a negative `n` with a bidirectional_iterator.\n".as_ptr()));
    __advance_iterator(
        __i,
        n,
        *(&mut rt::zeroed!(forward_iterator_tag) as *mut forward_iterator_tag as *mut input_iterator_tag),
    );
}

#[inline]
pub unsafe fn advance_i8_ptr_isize_isize_0(__i: *mut *mut i8, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_i8_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_const_i8_ptr_isize_isize_0(__i: *mut *const i8, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_const_i8_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __Cr_advance_const_u16_ptr_isize_isize_0_u16_ptr_ref_isize_65_4a2b2(
    __i: *mut *const u16,
    __orig_n: isize,
) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __Cr___advance_const_u16_ptr_u16_ptr_ref_isize_random_access_iterator_tag_57_1eea5(
        __i,
        n,
        rt::zeroed!(random_access_iterator_tag),
    );
}

#[inline]
pub unsafe fn advance_const_i32_ptr_isize_isize_0(__i: *mut *const i32, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_const_i32_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_const_u8_ptr_isize_isize_0(__i: *mut *const u8, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_const_u8_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_const_u32_ptr_isize_isize_0(__i: *mut *const u32, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_const_u32_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __Cr_advance_const_u16_ptr_isize_isize_0_u16_ptr_ref_isize_65_7a8d1(
    __i: *mut *const u16,
    __orig_n: isize,
) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __Cr___advance_const_u16_ptr_u16_ptr_ref_isize_random_access_iterator_tag_57_75ae6(
        __i,
        n,
        rt::zeroed!(random_access_iterator_tag),
    );
}

#[inline]
pub unsafe fn advance_fe87(__i: *mut *const MemoryRange, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_const_MemoryRange_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_cac5(__i: *mut *const EmbeddedData_BuiltinLookupEntry, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_const_BuiltinLookupEntry_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_38af(__i: *mut *const UseInterval, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_const_UseInterval_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_1d91(__i: *mut *const TrappingInstructionData, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_0428(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_const_Field_ptr_isize_isize_0(__i: *mut *const DeserializerDescriptor_Field, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_const_Field_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_ca51(__i: *mut __deque_iterator_fe89, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_5d7e(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_714b(__i: *mut __map_const_iterator_ad15, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_4b9c(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_8201(__i: *mut __tree_const_iterator_5034, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_0124(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_eda2(__i: *mut __tree_const_iterator_6c4e, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_3595(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_edd9(__i: *mut __tree_const_iterator_238d, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_e795(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_8b58(__i: *mut __tree_const_iterator_7fff, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_c59c(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_e9c9(__i: *mut __tree_const_iterator_dbcb, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_6259(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_c88b(__i: *mut __tree_const_iterator_AddressRegion_518b, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_d370(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_ba17(__i: *mut __tree_const_iterator_Segment_0c68, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_571c(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_0740(__i: *mut __tree_const_iterator_Segment_007c, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_d8d5(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_ca9d(__i: *mut __tree_const_iterator_3e30, __orig_n: i32) {
    let n = __convert_to_integral(__orig_n) as isize;
    __advance_f0c6(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_b4b0(__i: *mut __tree_const_iterator_3e30, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_f0c6(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_984d(__i: *mut __tree_const_iterator_String16_d93e, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_e2ed(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance___wrap_iter_i8_ptr_isize_isize_0(__i: *mut __wrap_iter_i8_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_i8_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_a505(__i: *mut __wrap_iter_const_i8_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_const_i8_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_bec4(__i: *mut __wrap_iter_const_i32_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_const_i32_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_0111(__i: *mut __wrap_iter_56e2, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_79d8(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_1698(__i: *mut __wrap_iter_const_pair_i32_i32_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_c7f0(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_9429(__i: *mut __wrap_iter_6549, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_de64(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_ef45(__i: *mut __wrap_iter_bf30, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_f77e(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_8e21(__i: *mut __wrap_iter_5547, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_583d(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_ffee(__i: *mut __wrap_iter_1158, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_ebd0(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_9166(__i: *mut __wrap_iter_7cd1, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_6972(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_6a17(__i: *mut __wrap_iter_90f4, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_cf17(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_bb19(__i: *mut __wrap_iter_93dc, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_64bc(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_4b73(__i: *mut __wrap_iter_9fa1, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_4d58(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_1f7f(__i: *mut __wrap_iter_const_pair_u32_u32_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_24a7(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_5567(__i: *mut __wrap_iter_const_u8_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_const_u8_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_bcb1(__i: *mut __wrap_iter_const_usize_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_const_usize_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_171c(__i: *mut __Cr___wrap_iter_const_u16_ptr_b8fd7, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_const_u16_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_ab18(__i: *mut __wrap_iter_const_SourcePositionTuple_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_f89f(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_c7fa(__i: *mut __wrap_iter_const_Entry_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_const_Entry_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_4d6f(__i: *mut __Cr___wrap_iter_const_Value_ptr_6149b, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_const_Value_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_540f(__i: *mut __wrap_iter_BasePage_ptr_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_BasePage_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_c92b(__i: *mut __wrap_iter_i32_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_i32_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_e2a2(__i: *mut __wrap_iter_0d59, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_1cf7(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_5797(__i: *mut __wrap_iter_ed40, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_9d3e(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_7199(__i: *mut __wrap_iter_545b, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_e6e1(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance___wrap_iter_u8_ptr_isize_isize_0(__i: *mut __wrap_iter_u8_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_u8_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_56e5(__i: *mut __wrap_iter_AddressRegion_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_AddressRegion_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_53f3(__i: *mut __wrap_iter_Tagged_HeapObject_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_2527(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_89ac(__i: *mut __wrap_iter_CaseInfo_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_CaseInfo_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_434f(__i: *mut __wrap_iter_SpillSlotInfo_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_SpillSlotInfo_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_180a(__i: *mut __wrap_iter_WasmCompilationUnit_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_3039(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_d557(__i: *mut __wrap_iter_WasmExport_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_WasmExport_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_a57c(__i: *mut move_iterator___wrap_iter_unique_ptr_Task_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_852e(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_4b20(__i: *mut move_iterator_1808, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_3e2c(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_ac92(__i: *mut move_iterator___wrap_iter_PooledPage_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_f2a7(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_0c39(__i: *mut move_iterator_9eee, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_a6f3(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_1fee(__i: *mut move_iterator_02cd, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_1b94(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_b46a(__i: *mut *mut pair_i32_Node_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_pair_i32_Node_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_u8_ptr_isize_isize_0(__i: *mut *mut u8, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_u8_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_Flag_ptr_isize_isize_0(__i: *mut *mut Flag, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_Flag_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __Cr_advance_WriteIterator_isize_isize_0_WriteIterator_ref_isize_65_3bfcf(
    __i: *mut SegmentedTable_JSDispatchEntry_536870912_WriteIterator,
    __orig_n: isize,
) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __Cr___advance_WriteIterator_WriteIterator_ref_isize_bidirectional_iterator__55411(
        __i,
        n,
        rt::zeroed!(bidirectional_iterator_tag),
    );
}

#[inline]
pub unsafe fn __Cr_advance_WriteIterator_isize_isize_0_WriteIterator_ref_isize_65_c1628(
    __i: *mut SegmentedTable_6649_WriteIterator,
    __orig_n: isize,
) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __Cr___advance_WriteIterator_WriteIterator_ref_isize_bidirectional_iterator__d3af6(
        __i,
        n,
        rt::zeroed!(bidirectional_iterator_tag),
    );
}

#[inline]
pub unsafe fn advance_11c7(__i: *mut *mut *mut Instruction, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_Instruction_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_9a33(__i: *mut *mut *mut InstructionScheduler_ScheduleGraphNode, __orig_n: i32) {
    let n = __convert_to_integral(__orig_n) as isize;
    __advance_ScheduleGraphNode_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_LiveRange_ptr_ptr_isize_isize_0(__i: *mut *mut *mut LiveRange, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_LiveRange_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_Node_ptr_ptr_isize_isize_0(__i: *mut *mut *mut Node, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_Node_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_ObjectData_ptr_ptr_isize_isize_0(__i: *mut *mut *mut ObjectData, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_ObjectData_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_2de9(__i: *mut *mut *mut TopLevelLiveRange, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_TopLevelLiveRange_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_UseInterval_ptr_isize_isize_0(__i: *mut *mut UseInterval, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_UseInterval_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_54b7(__i: *mut *mut *mut UsePosition, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_UsePosition_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_c1ad(__i: *mut *const *mut UsePosition, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_const_UsePosition_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_0141(__i: *mut *const *mut Block, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_const_Block_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_Case_ptr_isize_isize_0(__i: *mut *mut SwitchOp_Case, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_Case_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_Tree_ptr_ptr_isize_isize_0(__i: *mut *mut *mut Tree, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_Tree_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_WasmCode_ptr_ptr_isize_isize_0(__i: *mut *mut *mut WasmCode, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_WasmCode_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __advance {
    pub _empty: u8,
}

impl __advance {
    // Preconditions: If `I` does not model `bidirectional_iterator`, `n` is not negative.
    #[inline]
    pub unsafe fn call_const_LoopInfo_ptr(self, __i: *mut *const LoopInfo, __n: isize) {
        // If `I` models `random_access_iterator`, equivalent to `i += n`.
        *__i = (*__i).offset(__n);
    }

    #[inline]
    pub unsafe fn call___iterator(self, __i: *mut iota_view_i32_i32___iterator, __n: isize) {
        // If `I` models `random_access_iterator`, equivalent to `i += n`.
        iota_view_i32_i32___iterator::op_add_assign(__i, __n);
    }

    // Preconditions: Either `assignable_from<I&, S> || sized_sentinel_for<S, I>` is modeled, or [i, bound_sentinel)
    // denotes a range.
    #[inline]
    pub unsafe fn call_i32_ptr_i32_ptr(self, __i: *mut *mut i32, __bound_sentinel: *mut i32) {
        // If `I` and `S` model `assignable_from<I&, S>`, equivalent to `i = std::move(bound_sentinel)`.
        *__i = __bound_sentinel;
    }

    #[inline]
    pub unsafe fn call_LoopInfo_ptr_LoopInfo_ptr(self, __i: *mut *mut LoopInfo, __bound_sentinel: *mut LoopInfo) {
        // If `I` and `S` model `assignable_from<I&, S>`, equivalent to `i = std::move(bound_sentinel)`.
        *__i = __bound_sentinel;
    }
}

pub const advance: __advance = __advance { _empty: 0 };
