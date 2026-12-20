//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/synth_three_way.h

use crate::lib::compare::{Closure, partial_ordering, strong_ordering, weak_ordering};
use crate::lib::tuple::TupleLoadOpKindRegisterRepresentation;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::LoadOpKind;
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, cmp, cmp_memory_representation,
};
use crate::src::copies::lib::tuple::cmp_load_op_kind;
use crate::src::inspector::string_16::String16;
use crate::src::interpreter::bytecode_generator::SlotKind;

impl Closure {
    #[inline]
    pub unsafe fn call_void(this: *const Self, __t: *const rt::c_void, __u: *const rt::c_void) -> strong_ordering {
        if __t < __u {
            strong_ordering::LESS
        } else if __t > __u {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }

    #[inline]
    pub unsafe fn call_f64(this: *const Self, __t: f64, __u: f64) -> partial_ordering {
        if __t < __u {
            partial_ordering::LESS
        } else if __t > __u {
            partial_ordering::GREATER
        } else if __t == __u {
            partial_ordering::EQUIVALENT
        } else {
            partial_ordering::UNORDERED
        }
    }

    #[inline]
    pub unsafe fn call_i32(this: *const Self, __t: i32, __u: i32) -> strong_ordering {
        if __t < __u {
            strong_ordering::LESS
        } else if __t > __u {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }

    #[inline]
    pub unsafe fn call_isize(this: *const Self, __t: isize, __u: isize) -> strong_ordering {
        if __t < __u {
            strong_ordering::LESS
        } else if __t > __u {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }

    #[inline]
    pub unsafe fn call_load_op_kind_tuple(
        this: *const Self,
        __t: *const TupleLoadOpKindRegisterRepresentation,
        __u: *const TupleLoadOpKindRegisterRepresentation,
    ) -> strong_ordering {
        cmp_load_op_kind(__t, __u)
    }

    #[inline]
    pub unsafe fn call_u8(this: *const Self, __t: u8, __u: u8) -> strong_ordering {
        if __t < __u {
            strong_ordering::LESS
        } else if __t > __u {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, __t: u32, __u: u32) -> strong_ordering {
        if __t < __u {
            strong_ordering::LESS
        } else if __t > __u {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }

    #[inline]
    pub unsafe fn call_usize(this: *const Self, __t: usize, __u: usize) -> strong_ordering {
        if __t < __u {
            strong_ordering::LESS
        } else if __t > __u {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }

    #[inline]
    pub unsafe fn call_load_op_kind(this: *const Self, __t: LoadOpKind, __u: LoadOpKind) -> strong_ordering {
        __t.cmp(__u)
    }

    #[inline]
    pub unsafe fn call_memory_representation(
        this: *const Self,
        __t: MemoryRepresentation,
        __u: MemoryRepresentation,
    ) -> strong_ordering {
        cmp_memory_representation(__t, __u)
    }

    #[inline]
    pub unsafe fn call_op_index(this: *const Self, __t: OpIndex, __u: OpIndex) -> weak_ordering {
        if __t.lt(__u) {
            return weak_ordering::LESS;
        }
        if __u.lt(__t) {
            return weak_ordering::GREATER;
        }
        weak_ordering::EQUIVALENT
    }

    #[inline]
    pub unsafe fn call_register_representation(
        this: *const Self,
        __t: RegisterRepresentation,
        __u: RegisterRepresentation,
    ) -> strong_ordering {
        cmp(__t.base, __u.base)
    }

    #[inline]
    pub unsafe fn call_slot_kind(this: *const Self, __t: SlotKind, __u: SlotKind) -> strong_ordering {
        if (__t as i32) < __u as i32 {
            strong_ordering::LESS
        } else if __t as i32 > __u as i32 {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }

    #[inline]
    pub unsafe fn call_string16(this: *const Self, __t: *const String16, __u: *const String16) -> weak_ordering {
        if String16::lt(__t, __u) {
            return weak_ordering::LESS;
        }
        if String16::lt(__u, __t) {
            return weak_ordering::GREATER;
        }
        weak_ordering::EQUIVALENT
    }
}
