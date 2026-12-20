//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/synth_three_way.h

use crate::lib::__compare::ordering::{partial_ordering, strong_ordering, weak_ordering};
use crate::lib::__compare::synth_three_way::Lambda;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::LoadOp_Kind;
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, op_cmp, op_cmp_MaybeRegisterRepresentation,
};
use crate::src::copies::lib::tuple::{op_cmp_Kind_ad79, tuple_Kind_d70f};
use crate::src::inspector::string_16::String16;
use crate::src::interpreter::bytecode_generator::BytecodeGenerator_FeedbackSlotCache_SlotKind;
use crate::src::maglev::maglev_ir::ValueNode;

impl Lambda {
    #[inline]
    pub unsafe fn call_const_void_ptr_const_void_ptr(
        this: *const Self,
        __t: *const rt::c_void,
        __u: *const rt::c_void,
    ) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn call_f64_f64(this: *const Self, __t: f64, __u: f64) -> partial_ordering {
        if __t < __u {
            partial_ordering::less
        } else if __t > __u {
            partial_ordering::greater
        } else if __t == __u {
            partial_ordering::equivalent
        } else {
            partial_ordering::unordered
        }
    }

    #[inline]
    pub unsafe fn call_i32_i32(this: *const Self, __t: i32, __u: i32) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn call_isize_isize(this: *const Self, __t: isize, __u: isize) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn call_1365(
        this: *const Self,
        __t: *const tuple_Kind_d70f,
        __u: *const tuple_Kind_d70f,
    ) -> strong_ordering {
        op_cmp_Kind_ad79(__t, __u)
    }

    #[inline]
    pub unsafe fn call_u8_u8(this: *const Self, __t: u8, __u: u8) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn call_u32_u32(this: *const Self, __t: u32, __u: u32) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn call_usize_usize(this: *const Self, __t: usize, __u: usize) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn call_Node_ptr_Node_ptr(this: *const Self, __t: *mut Node, __u: *mut Node) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn call_Kind_Kind(this: *const Self, __t: LoadOp_Kind, __u: LoadOp_Kind) -> strong_ordering {
        __t.op_cmp(__u)
    }

    #[inline]
    pub unsafe fn call_97ad(
        this: *const Self,
        __t: MemoryRepresentation,
        __u: MemoryRepresentation,
    ) -> strong_ordering {
        op_cmp(__t, __u)
    }

    #[inline]
    pub unsafe fn call_OpIndex_OpIndex(this: *const Self, __t: OpIndex, __u: OpIndex) -> weak_ordering {
        if __t.op_lt(__u) {
            return weak_ordering::less;
        }
        if __u.op_lt(__t) {
            return weak_ordering::greater;
        }
        weak_ordering::equivalent
    }

    #[inline]
    pub unsafe fn call_c9fc(
        this: *const Self,
        __t: RegisterRepresentation,
        __u: RegisterRepresentation,
    ) -> strong_ordering {
        op_cmp_MaybeRegisterRepresentation(__t.base, __u.base)
    }

    #[inline]
    pub unsafe fn call_SlotKind_SlotKind(
        this: *const Self,
        __t: BytecodeGenerator_FeedbackSlotCache_SlotKind,
        __u: BytecodeGenerator_FeedbackSlotCache_SlotKind,
    ) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn call_ValueNode_ptr_ValueNode_ptr(
        this: *const Self,
        __t: *mut ValueNode,
        __u: *mut ValueNode,
    ) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn call_String16_String16(
        this: *const Self,
        __t: *const String16,
        __u: *const String16,
    ) -> weak_ordering {
        if String16::op_lt(__t, __u) {
            return weak_ordering::less;
        }
        if String16::op_lt(__u, __t) {
            return weak_ordering::greater;
        }
        weak_ordering::equivalent
    }
}
