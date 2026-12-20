//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/reverse.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::src::compiler::backend::instruction::{Instruction, RpoNumber};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTable_OpIndex_VariableData_Snapshot, SnapshotTable_Type_Snapshot, SnapshotTable_ValueType_Snapshot,
};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u8_ptr, op_cmp_u8_ptr, op_eq___wrap_iter_u8_ptr_ref};
use crate::src::execution::frames::FrameSummary;
use crate::src::objects::slots::{
    SlotBase_UnalignedSlot_f32_f32_1, SlotBase_UnalignedSlot_f64_f64_1, SlotBase_UnalignedSlot_i16_i16_1,
    SlotBase_UnalignedSlot_i32_i32_1, SlotBase_UnalignedSlot_i8_i8_1, SlotBase_UnalignedSlot_isize_isize_1,
    SlotBase_UnalignedSlot_u16_u16_1, SlotBase_UnalignedSlot_u32_u32_1, SlotBase_UnalignedSlot_u8_u8_1,
    SlotBase_UnalignedSlot_usize_usize_1, UnalignedSlot_f32, UnalignedSlot_f64, UnalignedSlot_i16, UnalignedSlot_i32,
    UnalignedSlot_i8, UnalignedSlot_isize, UnalignedSlot_u16, UnalignedSlot_u32, UnalignedSlot_u8, UnalignedSlot_usize,
};

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_bool_ptr(
    mut __first: *mut bool,
    mut __last: *mut bool,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_bool_ptr_ref_bool_ptr_ref(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_f64_ptr(
    mut __first: *mut f64,
    mut __last: *mut f64,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_f64_ptr_ref_f64_ptr_ref(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_f32_ptr(
    mut __first: *mut f32,
    mut __last: *mut f32,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_f32_ptr_ref_f32_ptr_ref(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_i32_ptr(
    mut __first: *mut i32,
    mut __last: *mut i32,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_i32_ptr_ref_i32_ptr_ref(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_isize_ptr(
    mut __first: *mut isize,
    mut __last: *mut isize,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_isize_ptr_ref_isize_ptr_ref(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_i16_ptr(
    mut __first: *mut i16,
    mut __last: *mut i16,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_i16_ptr_ref_i16_ptr_ref(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_i8_ptr(
    mut __first: *mut i8,
    mut __last: *mut i8,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_137_36620(
                __first, __last,
            );
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_c930(
    mut __first: __wrap_iter_u8_ptr,
    mut __last: __wrap_iter_u8_ptr,
    p3: random_access_iterator_tag,
) {
    if !op_eq___wrap_iter_u8_ptr_ref(__first, __last) {
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            {
                let p_2 = __wrap_iter_u8_ptr::op_dec(&raw mut __last) as *const __wrap_iter_u8_ptr;
                op_cmp_u8_ptr(__first, *p_2)
            },
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_a4a1(__first, __last);
            __wrap_iter_u8_ptr::op_inc(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_u8_ptr(
    mut __first: *mut u8,
    mut __last: *mut u8,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_u8_ptr_ref_u8_ptr_ref(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_u32_ptr(
    mut __first: *mut u32,
    mut __last: *mut u32,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_u32_ptr_ref_u32_ptr_ref(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_usize_ptr(
    mut __first: *mut usize,
    mut __last: *mut usize,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_usize_ptr_ref_usize_ptr_ref(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_u16_ptr(
    mut __first: *mut u16,
    mut __last: *mut u16,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_u16_ptr_ref_u16_ptr_ref(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_b6e2(
    mut __first: *mut FrameSummary,
    mut __last: *mut FrameSummary,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_3cde(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_a9b8(
    mut __first: UnalignedSlot_f64,
    mut __last: UnalignedSlot_f64,
    p3: random_access_iterator_tag,
) {
    if __first.base.op_ne(__last.base) {
        while {
            let a_1 = (*SlotBase_UnalignedSlot_f64_f64_1::op_dec(&raw mut __last.base)).base;
            __first.base.op_lt(a_1)
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_7fa0(__first, __last);
            SlotBase_UnalignedSlot_f64_f64_1::op_inc(&raw mut __first.base);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_7b8d(
    mut __first: UnalignedSlot_f32,
    mut __last: UnalignedSlot_f32,
    p3: random_access_iterator_tag,
) {
    if __first.base.op_ne(__last.base) {
        while {
            let a_1 = (*SlotBase_UnalignedSlot_f32_f32_1::op_dec(&raw mut __last.base)).base;
            __first.base.op_lt(a_1)
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_91e4(__first, __last);
            SlotBase_UnalignedSlot_f32_f32_1::op_inc(&raw mut __first.base);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_dfc5(
    mut __first: UnalignedSlot_i32,
    mut __last: UnalignedSlot_i32,
    p3: random_access_iterator_tag,
) {
    if __first.base.op_ne(__last.base) {
        while {
            let a_1 = (*SlotBase_UnalignedSlot_i32_i32_1::op_dec(&raw mut __last.base)).base;
            __first.base.op_lt(a_1)
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_2f70(__first, __last);
            SlotBase_UnalignedSlot_i32_i32_1::op_inc(&raw mut __first.base);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_d8d3(
    mut __first: UnalignedSlot_isize,
    mut __last: UnalignedSlot_isize,
    p3: random_access_iterator_tag,
) {
    if __first.base.op_ne(__last.base) {
        while {
            let a_1 = (*SlotBase_UnalignedSlot_isize_isize_1::op_dec(&raw mut __last.base)).base;
            __first.base.op_lt(a_1)
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_2fa1(__first, __last);
            SlotBase_UnalignedSlot_isize_isize_1::op_inc(&raw mut __first.base);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_c54b(
    mut __first: UnalignedSlot_i16,
    mut __last: UnalignedSlot_i16,
    p3: random_access_iterator_tag,
) {
    if __first.base.op_ne(__last.base) {
        while {
            let a_1 = (*SlotBase_UnalignedSlot_i16_i16_1::op_dec(&raw mut __last.base)).base;
            __first.base.op_lt(a_1)
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_a1d9(__first, __last);
            SlotBase_UnalignedSlot_i16_i16_1::op_inc(&raw mut __first.base);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_3f9a(
    mut __first: UnalignedSlot_i8,
    mut __last: UnalignedSlot_i8,
    p3: random_access_iterator_tag,
) {
    if __first.base.op_ne(__last.base) {
        while {
            let a_1 = (*SlotBase_UnalignedSlot_i8_i8_1::op_dec(&raw mut __last.base)).base;
            __first.base.op_lt(a_1)
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_b4aa(__first, __last);
            SlotBase_UnalignedSlot_i8_i8_1::op_inc(&raw mut __first.base);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_7d16(
    mut __first: UnalignedSlot_u8,
    mut __last: UnalignedSlot_u8,
    p3: random_access_iterator_tag,
) {
    if __first.base.op_ne(__last.base) {
        while {
            let a_1 = (*SlotBase_UnalignedSlot_u8_u8_1::op_dec(&raw mut __last.base)).base;
            __first.base.op_lt(a_1)
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_0d41(__first, __last);
            SlotBase_UnalignedSlot_u8_u8_1::op_inc(&raw mut __first.base);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_1b0b(
    mut __first: UnalignedSlot_u32,
    mut __last: UnalignedSlot_u32,
    p3: random_access_iterator_tag,
) {
    if __first.base.op_ne(__last.base) {
        while {
            let a_1 = (*SlotBase_UnalignedSlot_u32_u32_1::op_dec(&raw mut __last.base)).base;
            __first.base.op_lt(a_1)
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_5bea(__first, __last);
            SlotBase_UnalignedSlot_u32_u32_1::op_inc(&raw mut __first.base);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_ab0a(
    mut __first: UnalignedSlot_usize,
    mut __last: UnalignedSlot_usize,
    p3: random_access_iterator_tag,
) {
    if __first.base.op_ne(__last.base) {
        while {
            let a_1 = (*SlotBase_UnalignedSlot_usize_usize_1::op_dec(&raw mut __last.base)).base;
            __first.base.op_lt(a_1)
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_ea4c(__first, __last);
            SlotBase_UnalignedSlot_usize_usize_1::op_inc(&raw mut __first.base);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_37c7(
    mut __first: UnalignedSlot_u16,
    mut __last: UnalignedSlot_u16,
    p3: random_access_iterator_tag,
) {
    if __first.base.op_ne(__last.base) {
        while {
            let a_1 = (*SlotBase_UnalignedSlot_u16_u16_1::op_dec(&raw mut __last.base)).base;
            __first.base.op_lt(a_1)
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_0ba2(__first, __last);
            SlotBase_UnalignedSlot_u16_u16_1::op_inc(&raw mut __first.base);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_c969(
    mut __first: *mut *mut Instruction,
    mut __last: *mut *mut Instruction,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_4f23(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_RpoNumber_ptr(
    mut __first: *mut RpoNumber,
    mut __last: *mut RpoNumber,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_afd3(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_Block_ptr_ptr(
    mut __first: *mut *mut Block,
    mut __last: *mut *mut Block,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_4cc9(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl__ClassicAlgPolicy_OpIndex_ptr(
    mut __first: *mut OpIndex,
    mut __last: *mut OpIndex,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_OpIndex_ptr_ref_OpIndex_ptr_ref(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __Cr___reverse_impl__ClassicAlgPolicy_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_random_access_iterato_99040(
    mut __first: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
    mut __last: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_Snapshot_ptr_ref_3817(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __Cr___reverse_impl__ClassicAlgPolicy_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_random_access_iterato_86772(
    mut __first: *mut SnapshotTable_Type_Snapshot,
    mut __last: *mut SnapshotTable_Type_Snapshot,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_Snapshot_ptr_ref_bc04(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __Cr___reverse_impl__ClassicAlgPolicy_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_random_access_iterato_e8870(
    mut __first: *mut SnapshotTable_ValueType_Snapshot,
    mut __last: *mut SnapshotTable_ValueType_Snapshot,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_Snapshot_ptr_ref_21fb(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_80bb(__first: *mut bool, __last: *mut bool) {
    __reverse_impl__ClassicAlgPolicy_bool_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_4129(__first: *mut f64, __last: *mut f64) {
    __reverse_impl__ClassicAlgPolicy_f64_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_c31e(__first: *mut f32, __last: *mut f32) {
    __reverse_impl__ClassicAlgPolicy_f32_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_8d9a(__first: *mut i32, __last: *mut i32) {
    __reverse_impl__ClassicAlgPolicy_i32_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_736b(__first: *mut isize, __last: *mut isize) {
    __reverse_impl__ClassicAlgPolicy_isize_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_e29d(__first: *mut i16, __last: *mut i16) {
    __reverse_impl__ClassicAlgPolicy_i16_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse__ClassicAlgPolicy_i8_ptr_i8_ptr(__first: *mut i8, __last: *mut i8) {
    __reverse_impl__ClassicAlgPolicy_i8_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_3699(__first: __wrap_iter_u8_ptr, __last: __wrap_iter_u8_ptr) {
    __reverse_impl_c930(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse__ClassicAlgPolicy_u8_ptr_u8_ptr(__first: *mut u8, __last: *mut u8) {
    __reverse_impl__ClassicAlgPolicy_u8_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_8536(__first: *mut u32, __last: *mut u32) {
    __reverse_impl__ClassicAlgPolicy_u32_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_269a(__first: *mut usize, __last: *mut usize) {
    __reverse_impl__ClassicAlgPolicy_usize_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_5fe9(__first: *mut u16, __last: *mut u16) {
    __reverse_impl__ClassicAlgPolicy_u16_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_c543(__first: *mut FrameSummary, __last: *mut FrameSummary) {
    __reverse_impl_b6e2(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_c7c0(__first: UnalignedSlot_f64, __last: UnalignedSlot_f64) {
    __reverse_impl_a9b8(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_f446(__first: UnalignedSlot_f32, __last: UnalignedSlot_f32) {
    __reverse_impl_7b8d(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_ba7a(__first: UnalignedSlot_i32, __last: UnalignedSlot_i32) {
    __reverse_impl_dfc5(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_aeb1(__first: UnalignedSlot_isize, __last: UnalignedSlot_isize) {
    __reverse_impl_d8d3(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_a90c(__first: UnalignedSlot_i16, __last: UnalignedSlot_i16) {
    __reverse_impl_c54b(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_f114(__first: UnalignedSlot_i8, __last: UnalignedSlot_i8) {
    __reverse_impl_3f9a(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_91bc(__first: UnalignedSlot_u8, __last: UnalignedSlot_u8) {
    __reverse_impl_7d16(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_b1f5(__first: UnalignedSlot_u32, __last: UnalignedSlot_u32) {
    __reverse_impl_1b0b(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_22b4(__first: UnalignedSlot_usize, __last: UnalignedSlot_usize) {
    __reverse_impl_ab0a(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_6f36(__first: UnalignedSlot_u16, __last: UnalignedSlot_u16) {
    __reverse_impl_37c7(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_a0a1(__first: *mut *mut Instruction, __last: *mut *mut Instruction) {
    __reverse_impl_c969(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_1de2(__first: *mut RpoNumber, __last: *mut RpoNumber) {
    __reverse_impl__ClassicAlgPolicy_RpoNumber_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_3f5e(__first: *mut *mut Block, __last: *mut *mut Block) {
    __reverse_impl__ClassicAlgPolicy_Block_ptr_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_e4b1(__first: *mut OpIndex, __last: *mut OpIndex) {
    __reverse_impl__ClassicAlgPolicy_OpIndex_ptr(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_00ba(
    __first: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
    __last: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
) {
    __Cr___reverse_impl__ClassicAlgPolicy_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_random_access_iterato_99040(
        __first,
        __last,
        rt::zeroed!(random_access_iterator_tag),
    );
}

#[inline]
pub unsafe fn __reverse_461a(__first: *mut SnapshotTable_Type_Snapshot, __last: *mut SnapshotTable_Type_Snapshot) {
    __Cr___reverse_impl__ClassicAlgPolicy_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_random_access_iterato_86772(
        __first,
        __last,
        rt::zeroed!(random_access_iterator_tag),
    );
}

#[inline]
pub unsafe fn __reverse_321d(
    __first: *mut SnapshotTable_ValueType_Snapshot,
    __last: *mut SnapshotTable_ValueType_Snapshot,
) {
    __Cr___reverse_impl__ClassicAlgPolicy_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_random_access_iterato_e8870(
        __first,
        __last,
        rt::zeroed!(random_access_iterator_tag),
    );
}

#[inline]
pub unsafe fn reverse_bool_ptr(__first: *mut bool, __last: *mut bool) { __reverse_80bb(__first, __last); }

#[inline]
pub unsafe fn reverse_f64_ptr(__first: *mut f64, __last: *mut f64) { __reverse_4129(__first, __last); }

#[inline]
pub unsafe fn reverse_f32_ptr(__first: *mut f32, __last: *mut f32) { __reverse_c31e(__first, __last); }

#[inline]
pub unsafe fn reverse_i32_ptr(__first: *mut i32, __last: *mut i32) { __reverse_8d9a(__first, __last); }

#[inline]
pub unsafe fn reverse_isize_ptr(__first: *mut isize, __last: *mut isize) { __reverse_736b(__first, __last); }

#[inline]
pub unsafe fn reverse_i16_ptr(__first: *mut i16, __last: *mut i16) { __reverse_e29d(__first, __last); }

#[inline]
pub unsafe fn reverse_i8_ptr(__first: *mut i8, __last: *mut i8) {
    __reverse__ClassicAlgPolicy_i8_ptr_i8_ptr(__first, __last);
}

#[inline]
pub unsafe fn reverse___wrap_iter_u8_ptr(__first: __wrap_iter_u8_ptr, __last: __wrap_iter_u8_ptr) {
    __reverse_3699(__first, __last);
}

#[inline]
pub unsafe fn reverse_u8_ptr(__first: *mut u8, __last: *mut u8) {
    __reverse__ClassicAlgPolicy_u8_ptr_u8_ptr(__first, __last);
}

#[inline]
pub unsafe fn reverse_u32_ptr(__first: *mut u32, __last: *mut u32) { __reverse_8536(__first, __last); }

#[inline]
pub unsafe fn reverse_usize_ptr(__first: *mut usize, __last: *mut usize) { __reverse_269a(__first, __last); }

#[inline]
pub unsafe fn reverse_u16_ptr(__first: *mut u16, __last: *mut u16) { __reverse_5fe9(__first, __last); }

#[inline]
pub unsafe fn reverse_FrameSummary_ptr(__first: *mut FrameSummary, __last: *mut FrameSummary) {
    __reverse_c543(__first, __last);
}

#[inline]
pub unsafe fn reverse_UnalignedSlot_f64(__first: UnalignedSlot_f64, __last: UnalignedSlot_f64) {
    __reverse_c7c0(__first, __last);
}

#[inline]
pub unsafe fn reverse_UnalignedSlot_f32(__first: UnalignedSlot_f32, __last: UnalignedSlot_f32) {
    __reverse_f446(__first, __last);
}

#[inline]
pub unsafe fn reverse_UnalignedSlot_i32(__first: UnalignedSlot_i32, __last: UnalignedSlot_i32) {
    __reverse_ba7a(__first, __last);
}

#[inline]
pub unsafe fn reverse_UnalignedSlot_isize(__first: UnalignedSlot_isize, __last: UnalignedSlot_isize) {
    __reverse_aeb1(__first, __last);
}

#[inline]
pub unsafe fn reverse_UnalignedSlot_i16(__first: UnalignedSlot_i16, __last: UnalignedSlot_i16) {
    __reverse_a90c(__first, __last);
}

#[inline]
pub unsafe fn reverse_UnalignedSlot_i8(__first: UnalignedSlot_i8, __last: UnalignedSlot_i8) {
    __reverse_f114(__first, __last);
}

#[inline]
pub unsafe fn reverse_UnalignedSlot_u8(__first: UnalignedSlot_u8, __last: UnalignedSlot_u8) {
    __reverse_91bc(__first, __last);
}

#[inline]
pub unsafe fn reverse_UnalignedSlot_u32(__first: UnalignedSlot_u32, __last: UnalignedSlot_u32) {
    __reverse_b1f5(__first, __last);
}

#[inline]
pub unsafe fn reverse_UnalignedSlot_usize(__first: UnalignedSlot_usize, __last: UnalignedSlot_usize) {
    __reverse_22b4(__first, __last);
}

#[inline]
pub unsafe fn reverse_UnalignedSlot_u16(__first: UnalignedSlot_u16, __last: UnalignedSlot_u16) {
    __reverse_6f36(__first, __last);
}

#[inline]
pub unsafe fn reverse_Instruction_ptr_ptr(__first: *mut *mut Instruction, __last: *mut *mut Instruction) {
    __reverse_a0a1(__first, __last);
}

#[inline]
pub unsafe fn reverse_RpoNumber_ptr(__first: *mut RpoNumber, __last: *mut RpoNumber) {
    __reverse_1de2(__first, __last);
}

#[inline]
pub unsafe fn reverse_Block_ptr_ptr(__first: *mut *mut Block, __last: *mut *mut Block) {
    __reverse_3f5e(__first, __last);
}

#[inline]
pub unsafe fn reverse_OpIndex_ptr(__first: *mut OpIndex, __last: *mut OpIndex) { __reverse_e4b1(__first, __last); }

#[inline]
pub unsafe fn __Cr_reverse_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_54_eac9a(
    __first: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
    __last: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
) {
    __reverse_00ba(__first, __last);
}

#[inline]
pub unsafe fn __Cr_reverse_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_54_14771(
    __first: *mut SnapshotTable_Type_Snapshot,
    __last: *mut SnapshotTable_Type_Snapshot,
) {
    __reverse_461a(__first, __last);
}

#[inline]
pub unsafe fn __Cr_reverse_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_54_4e761(
    __first: *mut SnapshotTable_ValueType_Snapshot,
    __last: *mut SnapshotTable_ValueType_Snapshot,
) {
    __reverse_321d(__first, __last);
}
