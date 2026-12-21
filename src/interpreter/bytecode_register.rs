// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-register.cc, src/interpreter/bytecode-register.h

use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::ostream::print_str;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::src::common::globals::{MAX_INT, SYSTEM_POINTER_SIZE};
use crate::src::execution::frame_constants::{
    CommonFrameConstants, InterpreterFrameConstants, StandardFrameConstants, UnoptimizedFrameConstants,
};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use rt::{Place as _, Ptr, Text as _};

/// An interpreter Register which is located in the function's Register file
/// in its stack-frame. Register hold parameters, this, and expression values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Register {
    pub index: i32,
}

impl Register {
    #[inline]
    pub unsafe fn new(index: i32) -> Self { Self { index } }

    #[inline]
    pub unsafe fn index(self) -> i32 { self.index }

    #[inline]
    pub unsafe fn is_parameter(self) -> bool { self.index() < 0 }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.index != Self::INVALID_INDEX }

    #[inline]
    pub unsafe fn receiver() -> Self { Self::from_parameter_index(0) }

    /// Returns an invalid register.
    #[inline]
    pub unsafe fn invalid_value() -> Self { Self::new(Self::INVALID_INDEX) }

    #[inline]
    pub unsafe fn to_operand(self) -> i32 { Self::REGISTER_FILE_START_OFFSET.wrapping_sub(self.index) }

    #[inline]
    pub unsafe fn from_operand(operand: i32) -> Self {
        Self::new(Self::REGISTER_FILE_START_OFFSET.wrapping_sub(operand))
    }

    #[inline]
    // DCHECK(Bytecodes::is_short_star(bytecode));
    pub unsafe fn from_short_star(bytecode: Bytecode) -> Self { Self::new(Bytecode::Star0 as i32 - bytecode as i32) }

    #[inline]
    pub unsafe fn try_to_short_star(self) -> optional_2<Bytecode> {
        if self.index() >= 0 && self.index() < Bytecodes::SHORT_STAR_COUNT {
            let bytecode = Bytecode::from_raw((Bytecode::Star0 as i32).wrapping_sub(self.index()) as u8);
            rt::dcheck!(bytecode as u8 >= Bytecode::FIRST_SHORT_STAR as u8);
            rt::dcheck!(bytecode as u8 <= Bytecode::LAST_SHORT_STAR as u8);
            return optional_2::from_value(bytecode);
        }
        optional_2::new()
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.index() == other.index() }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.index() != other.index() }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.index() < other.index() }

    #[inline]
    pub unsafe fn ge(self, other: Self) -> bool { self.index() >= other.index() }

    pub const INVALID_INDEX: i32 = MAX_INT;

    pub const REGISTER_FILE_START_OFFSET: i32 =
        (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP - 0) / SYSTEM_POINTER_SIZE;

    pub const FIRST_PARAM_REGISTER_INDEX: i32 = (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP
        - UnoptimizedFrameConstants::FIRST_PARAM_FROM_FP)
        / SYSTEM_POINTER_SIZE;

    pub const FUNCTION_CLOSURE_REGISTER_INDEX: i32 = (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP
        - StandardFrameConstants::FUNCTION_OFFSET)
        / SYSTEM_POINTER_SIZE;

    pub const CURRENT_CONTEXT_REGISTER_INDEX: i32 = (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP
        - StandardFrameConstants::CONTEXT_OFFSET)
        / SYSTEM_POINTER_SIZE;

    pub const BYTECODE_ARRAY_REGISTER_INDEX: i32 = (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP
        - UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP)
        / SYSTEM_POINTER_SIZE;

    pub const BYTECODE_OFFSET_REGISTER_INDEX: i32 = (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP
        - InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP)
        / SYSTEM_POINTER_SIZE;

    pub const FEEDBACK_VECTOR_REGISTER_INDEX: i32 = (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP
        - UnoptimizedFrameConstants::FEEDBACK_VECTOR_FROM_FP)
        / SYSTEM_POINTER_SIZE;

    pub const CALLER_PC_OFFSET_REGISTER_INDEX: i32 = (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP
        - CommonFrameConstants::CALLER_PC_OFFSET)
        / SYSTEM_POINTER_SIZE;

    pub const ARGUMENT_COUNT_REGISTER_INDEX: i32 =
        (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP - StandardFrameConstants::ARG_C_OFFSET) / SYSTEM_POINTER_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterList {
    pub first_reg_index: i32,
    pub register_count: i32,
}

impl RegisterList {
    #[inline]
    pub unsafe fn new() -> Self { Self { first_reg_index: Register::invalid_value().index(), register_count: 0 } }

    #[inline]
    pub unsafe fn with_register(r: Register) -> Self { Self::with_first_reg_index(r.index(), 1) }

    /// Returns a new RegisterList which is a truncated version of this list, with
    /// |count| registers.
    #[inline]
    // DCHECK_GE(new_count, 0);
    // DCHECK_LT(new_count, register_count);
    pub unsafe fn truncate(&self, new_count: i32) -> Self {
        Self::with_first_reg_index(self.first_reg_index, new_count)
    }

    #[inline]
    // DCHECK_GE(register_count, 0);
    pub unsafe fn pop_left(self) -> Self {
        Self::with_first_reg_index(self.first_reg_index.wrapping_add(1), self.register_count.wrapping_sub(1))
    }

    #[inline]
    // DCHECK_LT(static_cast<int>(i), register_count);
    pub unsafe fn index(self, i: usize) -> Register { Register::new(self.first_reg_index.wrapping_add(i as i32)) }

    #[inline]
    pub unsafe fn first_register(self) -> Register {
        if self.register_count() == 0 { Register::new(0) } else { self.index(0) }
    }

    #[inline]
    pub unsafe fn last_register(self) -> Register {
        if self.register_count() == 0 {
            Register::new(0)
        } else {
            self.index(self.register_count.wrapping_sub(1) as usize)
        }
    }

    #[inline]
    pub unsafe fn register_count(self) -> i32 { self.register_count }

    #[inline]
    pub unsafe fn with_first_reg_index(first_reg_index: i32, register_count: i32) -> Self {
        Self { first_reg_index, register_count }
    }

    /// Increases the size of the register list by one.
    #[inline]
    pub unsafe fn increment_register_count(&self) { self.m().register_count = self.register_count.wrapping_add(1); }
}

impl Register {
    #[inline]
    pub unsafe fn from_parameter_index(index: i32) -> Self {
        rt::dcheck!(index >= 0);
        let register_index = Self::FIRST_PARAM_REGISTER_INDEX.wrapping_sub(index);
        rt::dcheck!(register_index < 0);
        Self::new(register_index)
    }

    #[inline]
    // DCHECK(is_parameter());
    pub unsafe fn to_parameter_index(self) -> i32 { Self::FIRST_PARAM_REGISTER_INDEX.wrapping_sub(self.index()) }

    /// Returns the register for the function's closure object.
    #[inline]
    pub unsafe fn function_closure() -> Self { Self::new(Self::FUNCTION_CLOSURE_REGISTER_INDEX) }

    #[inline]
    pub unsafe fn is_function_closure(self) -> bool { self.index() == Self::FUNCTION_CLOSURE_REGISTER_INDEX }

    /// Returns the register which holds the current context object.
    #[inline]
    pub unsafe fn current_context() -> Self { Self::new(Self::CURRENT_CONTEXT_REGISTER_INDEX) }

    #[inline]
    pub unsafe fn is_current_context(self) -> bool { self.index() == Self::CURRENT_CONTEXT_REGISTER_INDEX }

    /// Returns the register for the bytecode array.
    #[inline]
    pub unsafe fn bytecode_array() -> Self { Self::new(Self::BYTECODE_ARRAY_REGISTER_INDEX) }

    /// Returns the register for the saved bytecode offset.
    #[inline]
    pub unsafe fn bytecode_offset() -> Self { Self::new(Self::BYTECODE_OFFSET_REGISTER_INDEX) }

    /// Returns the register for the cached feedback vector.
    #[inline]
    pub unsafe fn feedback_vector() -> Self { Self::new(Self::FEEDBACK_VECTOR_REGISTER_INDEX) }

    /// Returns a register that can be used to represent the accumulator
    /// within code in the interpreter, but should never be emitted in
    /// bytecode.
    #[inline]
    pub unsafe fn virtual_accumulator() -> Self { Self::new(Self::CALLER_PC_OFFSET_REGISTER_INDEX) }

    /// Returns the register for the argument count.
    #[inline]
    pub unsafe fn argument_count() -> Self { Self::new(Self::ARGUMENT_COUNT_REGISTER_INDEX) }

    pub unsafe fn to_string(&self, ret: Ptr<string>) {
        if self.is_current_context() {
            *ret.m() = string::with_value(c"<context>".p(), rt::zeroed!(allocator<i8>));
        } else if self.is_function_closure() {
            *ret.m() = string::with_value(c"<closure>".p(), rt::zeroed!(allocator<i8>));
            return;
        } else if (*self).eq(Self::virtual_accumulator()) {
            *ret.m() = string::with_value(c"<accumulator>".p(), rt::zeroed!(allocator<i8>));
            return;
        } else if self.is_parameter() {
            let parameter_index = self.to_parameter_index();
            if parameter_index == 0 {
                *ret.m() = string::with_value(c"<this>".p(), rt::zeroed!(allocator<i8>));
                return;
            } else {
                rt::object!(s = ostringstream::construct());
                print_str(s.cast(), c"a".p()).shl_i32(parameter_index.wrapping_sub(1));
                s.str(ret);
                return;
            }
        } else {
            rt::object!(s = ostringstream::construct());
            print_str(s.cast(), c"r".p()).shl_i32(self.index());
            s.str(ret);
            return;
        }
    }
}
