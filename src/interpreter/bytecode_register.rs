// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-register.cc, src/interpreter/bytecode-register.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::src::common::globals::kMaxInt;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes, bytecode};

impl Register {
    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).is_current_context() {
            <basic_string<i8>>::ctor_0(ret, c"<context>".as_ptr(), rt::zeroed!(allocator<i8>));
        } else if (*this).is_function_closure() {
            <basic_string<i8>>::ctor_0(ret, c"<closure>".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        } else if (*this).op_eq(Self::virtual_accumulator()) {
            <basic_string<i8>>::ctor_0(ret, c"<accumulator>".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        } else if (*this).is_parameter() {
            let parameter_index = (*this).ToParameterIndex();
            if parameter_index == 0 {
                <basic_string<i8>>::ctor_0(ret, c"<this>".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            } else {
                rt::local!(s, ostringstream);
                ostringstream::ctor(s);
                let _s = rt::guard(s);
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(s as *mut ostream, c"a".as_ptr()),
                    parameter_index.wrapping_sub(1),
                );
                ostringstream::str__const(ret, s);
                return;
            }
        } else {
            rt::local!(s, ostringstream);
            ostringstream::ctor(s);
            let _s_2 = rt::guard(s);
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(s as *mut ostream, c"r".as_ptr()), (*this).index());
            ostringstream::str__const(ret, s);
            return;
        }
    }
}

/// An interpreter Register which is located in the function's Register file
/// in its stack-frame. Register hold parameters, this, and expression values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Register {
    pub index_: i32,
}

impl Register {
    #[inline]
    pub unsafe fn new(index: i32) -> Self { Self { index_: index } }

    #[inline]
    pub unsafe fn index(self) -> i32 { self.index_ }

    #[inline]
    pub unsafe fn is_parameter(self) -> bool { self.index() < 0 }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.index_ != Self::kInvalidIndex }

    #[inline]
    pub unsafe fn receiver() -> Self { Self::FromParameterIndex(0) }

    /// Returns an invalid register.
    #[inline]
    pub unsafe fn invalid_value() -> Self { Self::new(Self::kInvalidIndex) }

    #[inline]
    pub unsafe fn ToOperand(self) -> i32 { Self::kRegisterFileStartOffset.wrapping_sub(self.index_) }

    #[inline]
    pub unsafe fn FromOperand(operand: i32) -> Self { Self::new(Self::kRegisterFileStartOffset.wrapping_sub(operand)) }

    #[inline]
    pub unsafe fn FromShortStar(bytecode: Bytecode) -> Self {
        Self::new((bytecode::kStar0 as i32).wrapping_sub(bytecode as i32))
    }

    #[inline]
    pub unsafe fn TryToShortStar(self) -> __Cr_optional_15d95<u8> {
        if self.index() >= 0 && self.index() < Bytecodes::kShortStarCount {
            let bytecode = bytecode::kStar0.wrapping_sub(self.index() as Bytecode);
            return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(bytecode);
        }
        __Cr_optional_15d95::<u8>::__Cr_new_7944d()
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.index() == other.index() }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index() != other.index() }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.index() < other.index() }

    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.index() >= other.index() }

    pub const kInvalidIndex: i32 = kMaxInt;

    pub const kRegisterFileStartOffset: i32 = -7;

    pub const kFirstParamRegisterIndex: i32 = -9;

    pub const kFunctionClosureRegisterIndex: i32 = -5;

    pub const kCurrentContextRegisterIndex: i32 = -6;

    pub const kBytecodeArrayRegisterIndex: i32 = -3;

    pub const kBytecodeOffsetRegisterIndex: i32 = -2;

    pub const kFeedbackVectorRegisterIndex: i32 = -1;

    pub const kCallerPCOffsetRegisterIndex: i32 = -8;

    pub const kArgumentCountRegisterIndex: i32 = -4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterList {
    pub first_reg_index_: i32,
    pub register_count_: i32,
}

impl RegisterList {
    #[inline]
    pub unsafe fn new() -> Self { Self { first_reg_index_: Register::invalid_value().index(), register_count_: 0 } }

    #[inline]
    pub unsafe fn new_Register(r: Register) -> Self { Self::new_i32(r.index(), 1) }

    /// Returns a new RegisterList which is a truncated version of this list, with
    /// |count| registers.
    #[inline]
    pub unsafe fn Truncate(this: *mut Self, new_count: i32) -> Self {
        Self::new_i32((*this).first_reg_index_, new_count)
    }

    #[inline]
    pub unsafe fn PopLeft(self) -> Self {
        Self::new_i32(self.first_reg_index_.wrapping_add(1), self.register_count_.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn op_index(self, i: usize) -> Register { Register::new(self.first_reg_index_.wrapping_add(i as i32)) }

    #[inline]
    pub unsafe fn first_register(self) -> Register {
        if self.register_count() == 0 { Register::new(0) } else { self.op_index(0) }
    }

    #[inline]
    pub unsafe fn last_register(self) -> Register {
        if self.register_count() == 0 {
            Register::new(0)
        } else {
            self.op_index(self.register_count_.wrapping_sub(1) as usize)
        }
    }

    #[inline]
    pub unsafe fn register_count(self) -> i32 { self.register_count_ }

    #[inline]
    pub unsafe fn new_i32(first_reg_index: i32, register_count: i32) -> Self {
        Self { first_reg_index_: first_reg_index, register_count_: register_count }
    }

    /// Increases the size of the register list by one.
    #[inline]
    pub unsafe fn IncrementRegisterCount(this: *mut Self) {
        (*this).register_count_ = (*this).register_count_.wrapping_add(1);
    }
}

impl Register {
    #[inline]
    pub unsafe fn FromParameterIndex(index: i32) -> Self {
        let register_index = Self::kFirstParamRegisterIndex.wrapping_sub(index);
        Self::new(register_index)
    }

    #[inline]
    pub unsafe fn ToParameterIndex(self) -> i32 { Self::kFirstParamRegisterIndex.wrapping_sub(self.index()) }

    /// Returns the register for the function's closure object.
    #[inline]
    pub unsafe fn function_closure() -> Self { Self::new(Self::kFunctionClosureRegisterIndex) }

    #[inline]
    pub unsafe fn is_function_closure(self) -> bool { self.index() == Self::kFunctionClosureRegisterIndex }

    /// Returns the register which holds the current context object.
    #[inline]
    pub unsafe fn current_context() -> Self { Self::new(Self::kCurrentContextRegisterIndex) }

    #[inline]
    pub unsafe fn is_current_context(self) -> bool { self.index() == Self::kCurrentContextRegisterIndex }

    /// Returns the register for the bytecode array.
    #[inline]
    pub unsafe fn bytecode_array() -> Self { Self::new(Self::kBytecodeArrayRegisterIndex) }

    /// Returns the register for the saved bytecode offset.
    #[inline]
    pub unsafe fn bytecode_offset() -> Self { Self::new(Self::kBytecodeOffsetRegisterIndex) }

    /// Returns the register for the cached feedback vector.
    #[inline]
    pub unsafe fn feedback_vector() -> Self { Self::new(Self::kFeedbackVectorRegisterIndex) }

    /// Returns a register that can be used to represent the accumulator
    /// within code in the interpreter, but should never be emitted in
    /// bytecode.
    #[inline]
    pub unsafe fn virtual_accumulator() -> Self { Self::new(Self::kCallerPCOffsetRegisterIndex) }

    /// Returns the register for the argument count.
    #[inline]
    pub unsafe fn argument_count() -> Self { Self::new(Self::kArgumentCountRegisterIndex) }
}
