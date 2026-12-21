// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-generator.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_3};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::lib::tuple::tie_with_2_args;
use crate::src::base::bit_field::BitField;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1004_VALUE, SOURCE_LOCATION_IMPL_1064_VALUE, SOURCE_LOCATION_IMPL_1123_VALUE,
    SOURCE_LOCATION_IMPL_1134_VALUE, SOURCE_LOCATION_IMPL_1151_VALUE, SOURCE_LOCATION_IMPL_1181_VALUE,
    SOURCE_LOCATION_IMPL_1402_VALUE, SOURCE_LOCATION_IMPL_1448_VALUE, SOURCE_LOCATION_IMPL_1454_VALUE,
    SOURCE_LOCATION_IMPL_148_VALUE, SOURCE_LOCATION_IMPL_154_VALUE, SOURCE_LOCATION_IMPL_1700_VALUE,
    SOURCE_LOCATION_IMPL_176_VALUE, SOURCE_LOCATION_IMPL_18_VALUE, SOURCE_LOCATION_IMPL_1911_VALUE,
    SOURCE_LOCATION_IMPL_1959_VALUE, SOURCE_LOCATION_IMPL_2063_VALUE, SOURCE_LOCATION_IMPL_214_VALUE,
    SOURCE_LOCATION_IMPL_261_VALUE, SOURCE_LOCATION_IMPL_330_VALUE, SOURCE_LOCATION_IMPL_363_VALUE,
    SOURCE_LOCATION_IMPL_380_VALUE, SOURCE_LOCATION_IMPL_394_VALUE, SOURCE_LOCATION_IMPL_408_VALUE,
    SOURCE_LOCATION_IMPL_467_VALUE, SOURCE_LOCATION_IMPL_629_VALUE, SOURCE_LOCATION_IMPL_657_VALUE,
    SOURCE_LOCATION_IMPL_753_VALUE, SOURCE_LOCATION_IMPL_878_VALUE, SOURCE_LOCATION_IMPL_949_VALUE,
    SOURCE_LOCATION_IMPL_984_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT, PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY,
    PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP, PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubAssembler, EmbeddedFeedbackTraitsCompareOperationFeedback,
};
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, MachineTypeOfSmi, MachineTypeOf_2, PHI_MACHINE_REPRESENTATION_OF_BOOLEAN,
    PHI_MACHINE_REPRESENTATION_OF_JS_ANY, PHI_MACHINE_REPRESENTATION_OF_OBJECT, PairT, TNode, Uint32T, UintPtrT,
    Word32T,
};
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, AllocationSiteMode, BranchHint, ContextMode, ConvertReceiverMode,
    EMBEDDED_FEEDBACK_OPERAND_INDEX, ForInFeedback, GotoHint, LanguageMode, ScopeType, TypeofMode,
    UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    MessageWithSourceLocation, ScopedExceptionHandler, TypedCodeAssemblerVariable, cast,
};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::execution::isolate::Isolate;
use crate::src::ic::accessor_assembler::{AccessorAssembler, ExitPoint, LazyLoadICParameters};
use crate::src::ic::binary_op_assembler::BinaryOpAssembler;
use crate::src::ic::ic::NamedPropertyType;
use crate::src::ic::unary_op_assembler::UnaryOpAssembler;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::interpreter::bytecode_operands::{OperandScale, operand_scale};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::interpreter::interpreter_assembler::{InterpreterAssembler, OnStackReplacementParams};
use crate::src::interpreter::interpreter_intrinsics_generator::generate_invoke_intrinsic;
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::elements_kind::get_initial_fast_elements_kind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector, UpdateFeedbackMode};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String;
use crate::src::objects::struct_::{ForInEnumeratorHolder, ObjectTraitsForInEnumeratorHolder};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, Union};
use crate::src::runtime::runtime::FunctionId;
use crate::src::zone::zone::Zone;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::LookupHoistingMode};

/// LdaZero
///
/// Load literal '0' into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaZeroAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaZeroAssembler, base: InterpreterAssembler);

impl LdaZeroAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaZero
        //
        // Load literal '0' into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaZero, scale));
        state.set_initial_debug_information(c"LdaZero".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 71);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let zero_value = self.number_constant(0.0);
        self.set_accumulator(TNode::from_t_node_number(zero_value));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaZero
        //
        // Load literal '0' into the accumulator.
    }
}

impl rt::Destroy for LdaZeroAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaZeroAssembler) { LdaZeroAssembler::destroy(&*this) }
}

/// LdaSmi <imm>
///
/// Load an integer literal into the accumulator as a Smi.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaSmiAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaSmiAssembler, base: InterpreterAssembler);

impl LdaSmiAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaSmi <imm>
        //
        // Load an integer literal into the accumulator as a Smi.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaSmi, scale));
        state.set_initial_debug_information(c"LdaSmi".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 80);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let smi_int = self.bytecode_operand_imm_smi(0);
        self.set_accumulator(TNode::from_t_node_smi(smi_int));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaSmi <imm>
        //
        // Load an integer literal into the accumulator as a Smi.
    }
}

impl rt::Destroy for LdaSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaSmiAssembler) { LdaSmiAssembler::destroy(&*this) }
}

/// LdaConstant <idx>
///
/// Load constant literal at |idx| in the constant pool into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaConstantAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaConstantAssembler, base: InterpreterAssembler);

impl LdaConstantAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaConstant <idx>
        //
        // Load constant literal at |idx| in the constant pool into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaConstant, scale));
        state.set_initial_debug_information(
            c"LdaConstant".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            89,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let constant = self.load_constant_pool_entry_at_operand_index(0);
        self.set_accumulator(constant);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaConstant <idx>
        //
        // Load constant literal at |idx| in the constant pool into the accumulator.
    }
}

impl rt::Destroy for LdaConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaConstantAssembler) { LdaConstantAssembler::destroy(&*this) }
}

/// LdaUndefined
///
/// Load Undefined into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaUndefinedAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaUndefinedAssembler, base: InterpreterAssembler);

impl LdaUndefinedAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaUndefined
        //
        // Load Undefined into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaUndefined, scale));
        state.set_initial_debug_information(
            c"LdaUndefined".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            98,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.set_accumulator(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaUndefined
        //
        // Load Undefined into the accumulator.
    }
}

impl rt::Destroy for LdaUndefinedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaUndefinedAssembler) { LdaUndefinedAssembler::destroy(&*this) }
}

/// LdaNull
///
/// Load Null into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaNullAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaNullAssembler, base: InterpreterAssembler);

impl LdaNullAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaNull
        //
        // Load Null into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaNull, scale));
        state.set_initial_debug_information(c"LdaNull".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 106);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.set_accumulator(TNode::from_t_node_null_read_only(self.null_constant()));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaNull
        //
        // Load Null into the accumulator.
    }
}

impl rt::Destroy for LdaNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaNullAssembler) { LdaNullAssembler::destroy(&*this) }
}

/// LdaTheHole
///
/// Load TheHole into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaTheHoleAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaTheHoleAssembler, base: InterpreterAssembler);

impl LdaTheHoleAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaTheHole
        //
        // Load TheHole into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaTheHole, scale));
        state.set_initial_debug_information(
            c"LdaTheHole".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            114,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.set_accumulator(TNode::from_t_node_the_hole_read_only(self.the_hole_constant()));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaTheHole
        //
        // Load TheHole into the accumulator.
    }
}

impl rt::Destroy for LdaTheHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaTheHoleAssembler) { LdaTheHoleAssembler::destroy(&*this) }
}

/// LdaTdzHole
///
/// Load TdzHole into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaTdzHoleAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaTdzHoleAssembler, base: InterpreterAssembler);

impl LdaTdzHoleAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaTdzHole
        //
        // Load TdzHole into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaTdzHole, scale));
        state.set_initial_debug_information(
            c"LdaTdzHole".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            122,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.set_accumulator(TNode::from_t_node_tdz_hole(self.tdz_hole_constant()));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaTdzHole
        //
        // Load TdzHole into the accumulator.
    }
}

impl rt::Destroy for LdaTdzHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaTdzHoleAssembler) { LdaTdzHoleAssembler::destroy(&*this) }
}

/// LdaTrue
///
/// Load True into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaTrueAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaTrueAssembler, base: InterpreterAssembler);

impl LdaTrueAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaTrue
        //
        // Load True into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaTrue, scale));
        state.set_initial_debug_information(c"LdaTrue".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 130);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.set_accumulator(TNode::from_t_node_true_read_only(self.true_constant()));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaTrue
        //
        // Load True into the accumulator.
    }
}

impl rt::Destroy for LdaTrueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaTrueAssembler) { LdaTrueAssembler::destroy(&*this) }
}

/// LdaFalse
///
/// Load False into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaFalseAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaFalseAssembler, base: InterpreterAssembler);

impl LdaFalseAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaFalse
        //
        // Load False into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaFalse, scale));
        state.set_initial_debug_information(
            c"LdaFalse".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            138,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.set_accumulator(TNode::from_t_node_false_read_only(self.false_constant()));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaFalse
        //
        // Load False into the accumulator.
    }
}

impl rt::Destroy for LdaFalseAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaFalseAssembler) { LdaFalseAssembler::destroy(&*this) }
}

/// Ldar <src>
///
/// Load accumulator with value from register <src>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdarAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdarAssembler, base: InterpreterAssembler);

impl LdarAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Ldar <src>
        //
        // Load accumulator with value from register <src>.
        rt::object!(assembler = Self::construct(state, Bytecode::Ldar, scale));
        state.set_initial_debug_information(c"Ldar".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 146);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.load_register_at_operand_index(0);
        self.set_accumulator(value);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Ldar <src>
        //
        // Load accumulator with value from register <src>.
    }
}

impl rt::Destroy for LdarAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdarAssembler) { LdarAssembler::destroy(&*this) }
}

/// Star <dst>
///
/// Store accumulator to register <dst>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StarAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(StarAssembler, base: InterpreterAssembler);

impl StarAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Star <dst>
        //
        // Store accumulator to register <dst>.
        rt::object!(assembler = Self::construct(state, Bytecode::Star, scale));
        state.set_initial_debug_information(c"Star".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 155);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.store_register_at_operand_index(accumulator, 0);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Star <dst>
        //
        // Store accumulator to register <dst>.
    }
}

impl rt::Destroy for StarAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StarAssembler) { StarAssembler::destroy(&*this) }
}

/// Star0 - StarN
///
/// Store accumulator to one of a special batch of registers, without using a
/// second byte to specify the destination.
///
/// Even though this handler is declared as Star0, multiple entries in
/// the jump table point to this handler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Star0Assembler {
    pub base: InterpreterAssembler,
}

rt::derives!(Star0Assembler, base: InterpreterAssembler);

impl Star0Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Star0 - StarN
        //
        // Store accumulator to one of a special batch of registers, without using a
        // second byte to specify the destination.
        //
        // Even though this handler is declared as Star0, multiple entries in
        // the jump table point to this handler.
        rt::object!(assembler = Self::construct(state, Bytecode::Star0, scale));
        state.set_initial_debug_information(c"Star0".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 168);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        let opcode = self.load_bytecode(self.bytecode_offset());
        self.store_register_for_short_star(accumulator, opcode);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Star0 - StarN
        //
        // Store accumulator to one of a special batch of registers, without using a
        // second byte to specify the destination.
        //
        // Even though this handler is declared as Star0, multiple entries in
        // the jump table point to this handler.
    }
}

impl rt::Destroy for Star0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Star0Assembler) { Star0Assembler::destroy(&*this) }
}

/// Mov <src> <dst>
///
/// Stores the value of register <src> to register <dst>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MovAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(MovAssembler, base: InterpreterAssembler);

impl MovAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Mov <src> <dst>
        //
        // Stores the value of register <src> to register <dst>.
        rt::object!(assembler = Self::construct(state, Bytecode::Mov, scale));
        state.set_initial_debug_information(c"Mov".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 178);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let src_value = self.load_register_at_operand_index(0);
        self.store_register_at_operand_index(src_value, 1);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Mov <src> <dst>
        //
        // Stores the value of register <src> to register <dst>.
    }
}

impl rt::Destroy for MovAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MovAssembler) { MovAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLoadGlobalAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(InterpreterLoadGlobalAssembler, base: InterpreterAssembler);

impl InterpreterLoadGlobalAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, operand_scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn lda_global(&self, slot_operand_index: i32, name_operand_index: i32, typeof_mode: TypeofMode) {
        let maybe_feedback_vector = self.load_feedback_vector();
        rt::object!(accessor_asm = AccessorAssembler::construct(self.state()));
        rt::scoped!(
            ExitPoint,
            exit_point = ExitPoint::with_indirect_return_handler(
                self.p().cast(),
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *mut TNode<Object>>>(rt::function!(
                        move |result: *mut TNode<Object>| {
                            let result = *result;
                            self.set_accumulator(result);
                            self.dispatch();
                        }
                    ))
                    .0
                )
            )
        );
        rt::scoped!(
            function_3<TNode<TaggedIndex>>,
            lazy_slot = rt::function!(move || self.bytecode_operand_feedback_slot_tagged_index(slot_operand_index))
        );
        rt::scoped!(function_3<TNode<Context>>, lazy_context = rt::function!(move || self.get_context()));
        rt::scoped!(
            function_3<TNode<Name>>,
            lazy_name = rt::function!(move || -> TNode<Name> {
                let name =
                    cast!(self, self.load_constant_pool_entry_at_operand_index(name_operand_index), Object, Name);
                name
            })
        );
        accessor_asm.load_global_ic(
            TNode::from_t_node_feedback_vector_union(maybe_feedback_vector),
            lazy_slot.p(),
            lazy_context.p(),
            lazy_name.p(),
            typeof_mode,
            exit_point.p(),
        );
    }
}

/// lda_global <name_index> <slot>
///
/// Load the global with name in constant pool entry <name_index> into the
/// accumulator using FeedBackVector slot <slot> outside of a typeof.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaGlobalAssembler {
    pub base: InterpreterLoadGlobalAssembler,
}

rt::derives!(LdaGlobalAssembler, base: InterpreterLoadGlobalAssembler);

impl LdaGlobalAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // lda_global <name_index> <slot>
        //
        // Load the global with name in constant pool entry <name_index> into the
        // accumulator using FeedBackVector slot <slot> outside of a typeof.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaGlobal, scale));
        state.set_initial_debug_information(
            c"LdaGlobal".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            222,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.lda_global(SLOT_OPERAND_INDEX, NAME_OPERAND_INDEX, TypeofMode::NotInside);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterLoadGlobalAssembler::destroy(self); }
}

pub const NAME_OPERAND_INDEX: i32 = 0;

pub const SLOT_OPERAND_INDEX: i32 = 1;

impl LdaGlobalAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLoadGlobalAssembler::construct(self, state, bytecode, scale);
        // lda_global <name_index> <slot>
        //
        // Load the global with name in constant pool entry <name_index> into the
        // accumulator using FeedBackVector slot <slot> outside of a typeof.
    }
}

impl rt::Destroy for LdaGlobalAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaGlobalAssembler) { LdaGlobalAssembler::destroy(&*this) }
}

/// LdaGlobalInsideTypeof <name_index> <slot>
///
/// Load the global with name in constant pool entry <name_index> into the
/// accumulator using FeedBackVector slot <slot> inside of a typeof.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaGlobalInsideTypeofAssembler {
    pub base: InterpreterLoadGlobalAssembler,
}

rt::derives!(LdaGlobalInsideTypeofAssembler, base: InterpreterLoadGlobalAssembler);

impl LdaGlobalInsideTypeofAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaGlobalInsideTypeof <name_index> <slot>
        //
        // Load the global with name in constant pool entry <name_index> into the
        // accumulator using FeedBackVector slot <slot> inside of a typeof.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaGlobalInsideTypeof, scale));
        state.set_initial_debug_information(
            c"LdaGlobalInsideTypeof".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            233,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.lda_global(GENERATE_IMPL_SLOT_OPERAND_INDEX, GENERATE_IMPL_NAME_OPERAND_INDEX, TypeofMode::Inside);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterLoadGlobalAssembler::destroy(self); }
}

pub const GENERATE_IMPL_NAME_OPERAND_INDEX: i32 = 0;

pub const GENERATE_IMPL_SLOT_OPERAND_INDEX: i32 = 1;

impl LdaGlobalInsideTypeofAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLoadGlobalAssembler::construct(self, state, bytecode, scale);
        // LdaGlobalInsideTypeof <name_index> <slot>
        //
        // Load the global with name in constant pool entry <name_index> into the
        // accumulator using FeedBackVector slot <slot> inside of a typeof.
    }
}

impl rt::Destroy for LdaGlobalInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaGlobalInsideTypeofAssembler) { LdaGlobalInsideTypeofAssembler::destroy(&*this) }
}

/// StaGlobal <name_index> <slot>
///
/// Store the value in the accumulator into the global with name in constant pool
/// entry <name_index> using FeedBackVector slot <slot>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaGlobalAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(StaGlobalAssembler, base: InterpreterAssembler);

impl StaGlobalAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // StaGlobal <name_index> <slot>
        //
        // Store the value in the accumulator into the global with name in constant pool
        // entry <name_index> using FeedBackVector slot <slot>.
        rt::object!(assembler = Self::construct(state, Bytecode::StaGlobal, scale));
        state.set_initial_debug_information(
            c"StaGlobal".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            244,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        // Store the global via the StoreGlobalIC.
        let name = cast!(self, self.load_constant_pool_entry_at_operand_index(0), Object, Name);
        let value = self.get_accumulator();
        let slot = self.bytecode_operand_feedback_slot_tagged_index(1);
        let maybe_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let result = self.call_builtin_with_4_args::<Object, Name, Object, TaggedIndex, HeapObject>(
            builtin::StoreGlobalIC,
            TNode::from_t_node_context(context),
            name,
            value,
            slot,
            maybe_vector,
        );
        // To avoid special logic in the deoptimizer to re-materialize the value in
        // the accumulator, we clobber the accumulator after the IC call. It
        // doesn't really matter what we write to the accumulator here, since we
        // restore to the correct value on the outside. Storing the result means we
        // don't need to keep unnecessary state alive across the callstub.
        self.clobber_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // StaGlobal <name_index> <slot>
        //
        // Store the value in the accumulator into the global with name in constant pool
        // entry <name_index> using FeedBackVector slot <slot>.
    }
}

impl rt::Destroy for StaGlobalAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaGlobalAssembler) { StaGlobalAssembler::destroy(&*this) }
}

/// lda_context_slot_no_cell <context> <slot_index> <depth>
///
/// Load the object in |slot_index| of the context at |depth| in the context
/// chain starting at |context| into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaContextSlotNoCellAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaContextSlotNoCellAssembler, base: InterpreterAssembler);

impl LdaContextSlotNoCellAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // lda_context_slot_no_cell <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaContextSlotNoCell, scale));
        state.set_initial_debug_information(
            c"LdaContextSlotNoCell".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            269,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = cast!(self, self.load_register_at_operand_index(0), Object, Context);
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(1)));
        let depth = self.bytecode_operand_u_imm(2);
        let slot_context = self.get_context_at_depth(context, depth);
        let result =
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell(slot_context, slot_index);
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // lda_context_slot_no_cell <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
    }
}

impl rt::Destroy for LdaContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaContextSlotNoCellAssembler) { LdaContextSlotNoCellAssembler::destroy(&*this) }
}

/// LdaContextSlot <context> <slot_index> <depth>
///
/// Load the object in |slot_index| of the context at |depth| in the context
/// chain starting at |context| into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaContextSlotAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaContextSlotAssembler, base: InterpreterAssembler);

impl LdaContextSlotAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaContextSlot <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaContextSlot, scale));
        state.set_initial_debug_information(
            c"LdaContextSlot".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            283,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = cast!(self, self.load_register_at_operand_index(0), Object, Context);
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(1)));
        let depth = self.bytecode_operand_u_imm(2);
        let slot_context = self.get_context_at_depth(context, depth);
        let result = self.base_torque_generated_exported_macros_assembler.LoadContextElement(slot_context, slot_index);
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaContextSlot <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
    }
}

impl rt::Destroy for LdaContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaContextSlotAssembler) { LdaContextSlotAssembler::destroy(&*this) }
}

/// LdaImmutableContextSlot <context> <slot_index> <depth>
///
/// Load the object in |slot_index| of the context at |depth| in the context
/// chain starting at |context| into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaImmutableContextSlotAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaImmutableContextSlotAssembler, base: InterpreterAssembler);

impl LdaImmutableContextSlotAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaImmutableContextSlot <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaImmutableContextSlot, scale));
        state.set_initial_debug_information(
            c"LdaImmutableContextSlot".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            297,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = cast!(self, self.load_register_at_operand_index(0), Object, Context);
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(1)));
        let depth = self.bytecode_operand_u_imm(2);
        let slot_context = self.get_context_at_depth(context, depth);
        let result =
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell(slot_context, slot_index);
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaImmutableContextSlot <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
    }
}

impl rt::Destroy for LdaImmutableContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaImmutableContextSlotAssembler) { LdaImmutableContextSlotAssembler::destroy(&*this) }
}

/// LdaCurrentContextSlotNoCell <slot_index>
///
/// Load the object in |slot_index| of the current context into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaCurrentContextSlotNoCellAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaCurrentContextSlotNoCellAssembler, base: InterpreterAssembler);

impl LdaCurrentContextSlotNoCellAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaCurrentContextSlotNoCell <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaCurrentContextSlotNoCell, scale));
        state.set_initial_debug_information(
            c"LdaCurrentContextSlotNoCell".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            310,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(0)));
        let slot_context = self.get_context();
        let result =
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell(slot_context, slot_index);
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaCurrentContextSlotNoCell <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
    }
}

impl rt::Destroy for LdaCurrentContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaCurrentContextSlotNoCellAssembler) {
        LdaCurrentContextSlotNoCellAssembler::destroy(&*this)
    }
}

/// LdaCurrentContextSlot <slot_index>
///
/// Load the object in |slot_index| of the current context into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaCurrentContextSlotAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaCurrentContextSlotAssembler, base: InterpreterAssembler);

impl LdaCurrentContextSlotAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaCurrentContextSlot <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaCurrentContextSlot, scale));
        state.set_initial_debug_information(
            c"LdaCurrentContextSlot".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            321,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(0)));
        let slot_context = self.get_context();
        let result = self.base_torque_generated_exported_macros_assembler.LoadContextElement(slot_context, slot_index);
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaCurrentContextSlot <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
    }
}

impl rt::Destroy for LdaCurrentContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaCurrentContextSlotAssembler) { LdaCurrentContextSlotAssembler::destroy(&*this) }
}

/// LdaImmutableCurrentContextSlot <slot_index>
///
/// Load the object in |slot_index| of the current context into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaImmutableCurrentContextSlotAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaImmutableCurrentContextSlotAssembler, base: InterpreterAssembler);

impl LdaImmutableCurrentContextSlotAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaImmutableCurrentContextSlot <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaImmutableCurrentContextSlot, scale));
        state.set_initial_debug_information(
            c"LdaImmutableCurrentContextSlot".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            332,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(0)));
        let slot_context = self.get_context();
        let result =
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell(slot_context, slot_index);
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaImmutableCurrentContextSlot <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
    }
}

impl rt::Destroy for LdaImmutableCurrentContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaImmutableCurrentContextSlotAssembler) {
        LdaImmutableCurrentContextSlotAssembler::destroy(&*this)
    }
}

/// sta_context_slot_no_cell <context> <slot_index> <depth>
///
/// Stores the object in the accumulator into |slot_index| of the context at
/// |depth| in the context chain starting at |context|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaContextSlotNoCellAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(StaContextSlotNoCellAssembler, base: InterpreterAssembler);

impl StaContextSlotNoCellAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // sta_context_slot_no_cell <context> <slot_index> <depth>
        //
        // Stores the object in the accumulator into |slot_index| of the context at
        // |depth| in the context chain starting at |context|.
        rt::object!(assembler = Self::construct(state, Bytecode::StaContextSlotNoCell, scale));
        state.set_initial_debug_information(
            c"StaContextSlotNoCell".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            344,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        let context = cast!(self, self.load_register_at_operand_index(0), Object, Context);
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(1)));
        let depth = self.bytecode_operand_u_imm(2);
        let slot_context = self.get_context_at_depth(context, depth);
        self.base_torque_generated_exported_macros_assembler.StoreContextElementNoCell(slot_context, slot_index, value);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // sta_context_slot_no_cell <context> <slot_index> <depth>
        //
        // Stores the object in the accumulator into |slot_index| of the context at
        // |depth| in the context chain starting at |context|.
    }
}

impl rt::Destroy for StaContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaContextSlotNoCellAssembler) { StaContextSlotNoCellAssembler::destroy(&*this) }
}

/// StaCurrentContextSlotNoCell <slot_index>
///
/// Stores the object in the accumulator into |slot_index| of the current
/// context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaCurrentContextSlotNoCellAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(StaCurrentContextSlotNoCellAssembler, base: InterpreterAssembler);

impl StaCurrentContextSlotNoCellAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // StaCurrentContextSlotNoCell <slot_index>
        //
        // Stores the object in the accumulator into |slot_index| of the current
        // context.
        rt::object!(assembler = Self::construct(state, Bytecode::StaCurrentContextSlotNoCell, scale));
        state.set_initial_debug_information(
            c"StaCurrentContextSlotNoCell".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            358,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(0)));
        let slot_context = self.get_context();
        self.base_torque_generated_exported_macros_assembler.StoreContextElementNoCell(slot_context, slot_index, value);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // StaCurrentContextSlotNoCell <slot_index>
        //
        // Stores the object in the accumulator into |slot_index| of the current
        // context.
    }
}

impl rt::Destroy for StaCurrentContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaCurrentContextSlotNoCellAssembler) {
        StaCurrentContextSlotNoCellAssembler::destroy(&*this)
    }
}

/// StaContextSlot <context> <slot_index> <depth>
///
/// Stores the object in the accumulator into |slot_index| of the script context
/// at |depth| in the context chain starting at |context|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaContextSlotAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(StaContextSlotAssembler, base: InterpreterAssembler);

impl StaContextSlotAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // StaContextSlot <context> <slot_index> <depth>
        //
        // Stores the object in the accumulator into |slot_index| of the script context
        // at |depth| in the context chain starting at |context|.
        rt::object!(assembler = Self::construct(state, Bytecode::StaContextSlot, scale));
        state.set_initial_debug_information(
            c"StaContextSlot".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            370,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        let context = cast!(self, self.load_register_at_operand_index(0), Object, Context);
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(1)));
        let depth = self.bytecode_operand_u_imm(2);
        let slot_context = self.get_context_at_depth(context, depth);
        self.base_torque_generated_exported_macros_assembler.StoreContextElement(slot_context, slot_index, value);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // StaContextSlot <context> <slot_index> <depth>
        //
        // Stores the object in the accumulator into |slot_index| of the script context
        // at |depth| in the context chain starting at |context|.
    }
}

impl rt::Destroy for StaContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaContextSlotAssembler) { StaContextSlotAssembler::destroy(&*this) }
}

/// StaCurrentContextSlot <slot_index>
///
/// Stores the object in the accumulator into |slot_index| of the current
/// context (which has to be a script context).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaCurrentContextSlotAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(StaCurrentContextSlotAssembler, base: InterpreterAssembler);

impl StaCurrentContextSlotAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // StaCurrentContextSlot <slot_index>
        //
        // Stores the object in the accumulator into |slot_index| of the current
        // context (which has to be a script context).
        rt::object!(assembler = Self::construct(state, Bytecode::StaCurrentContextSlot, scale));
        state.set_initial_debug_information(
            c"StaCurrentContextSlot".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            384,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(0)));
        let slot_context = self.get_context();
        self.base_torque_generated_exported_macros_assembler.StoreContextElement(slot_context, slot_index, value);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // StaCurrentContextSlot <slot_index>
        //
        // Stores the object in the accumulator into |slot_index| of the current
        // context (which has to be a script context).
    }
}

impl rt::Destroy for StaCurrentContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaCurrentContextSlotAssembler) { StaCurrentContextSlotAssembler::destroy(&*this) }
}

/// LdaLookupSlot <name_index>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupSlotAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaLookupSlotAssembler, base: InterpreterAssembler);

impl LdaLookupSlotAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaLookupSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupSlot, scale));
        state.set_initial_debug_information(
            c"LdaLookupSlot".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            396,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let name = cast!(self, self.load_constant_pool_entry_at_operand_index(0), Object, Name);
        let context = self.get_context();
        let result = self.call_runtime_with_arg_2::<Object, Name>(
            FunctionId::LoadLookupSlot,
            TNode::from_t_node_context(context),
            name,
        );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaLookupSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
    }
}

impl rt::Destroy for LdaLookupSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupSlotAssembler) { LdaLookupSlotAssembler::destroy(&*this) }
}

/// LdaLookupSlotInsideTypeof <name_index>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically without causing a NoReferenceError.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupSlotInsideTypeofAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaLookupSlotInsideTypeofAssembler, base: InterpreterAssembler);

impl LdaLookupSlotInsideTypeofAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaLookupSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupSlotInsideTypeof, scale));
        state.set_initial_debug_information(
            c"LdaLookupSlotInsideTypeof".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            408,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let name = cast!(self, self.load_constant_pool_entry_at_operand_index(0), Object, Name);
        let context = self.get_context();
        let result = self.call_runtime_with_arg_2::<Object, Name>(
            FunctionId::LoadLookupSlotInsideTypeof,
            TNode::from_t_node_context(context),
            name,
        );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LdaLookupSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
    }
}

impl rt::Destroy for LdaLookupSlotInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupSlotInsideTypeofAssembler) {
        LdaLookupSlotInsideTypeofAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLookupContextSlotAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(InterpreterLookupContextSlotAssembler, base: InterpreterAssembler);

impl InterpreterLookupContextSlotAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, operand_scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn lookup_context_slot(&self, function_id: FunctionId, kind: ContextMode) {
        let context = self.get_context();
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(1)));
        let depth = self.bytecode_operand_u_imm(2);
        rt::object!(slowpath = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        // Check for context extensions to allow the fast path.
        let slot_context = self.goto_if_has_context_extension_up_to_depth(context, depth, slowpath);
        // Fast path does a normal load context.
        let result: TNode<Object> = if matches!(kind, ContextMode::HasContextCells) {
            self.base_torque_generated_exported_macros_assembler.LoadContextElement(slot_context, slot_index)
        } else {
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell(slot_context, slot_index)
        };
        self.set_accumulator(result);
        self.dispatch();
        // Slow path when we have to call out to the runtime.
        self.bind(slowpath);
        let name = cast!(self, self.load_constant_pool_entry_at_operand_index(0), Object, Name);
        let result =
            self.call_runtime_with_arg_2::<Object, Name>(function_id, TNode::from_t_node_context(context), name);
        self.set_accumulator(result);
        self.dispatch();
    }
}

/// LdaLookupContextSlot <name_index>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupContextSlotNoCellAssembler {
    pub base: InterpreterLookupContextSlotAssembler,
}

rt::derives!(LdaLookupContextSlotNoCellAssembler, base: InterpreterLookupContextSlotAssembler);

impl LdaLookupContextSlotNoCellAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaLookupContextSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupContextSlotNoCell, scale));
        state.set_initial_debug_information(
            c"LdaLookupContextSlotNoCell".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            461,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.lookup_context_slot(FunctionId::LoadLookupSlot, ContextMode::NoContextCells);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterLookupContextSlotAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupContextSlotAssembler::construct(self, state, bytecode, scale);
        // LdaLookupContextSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
    }
}

impl rt::Destroy for LdaLookupContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupContextSlotNoCellAssembler) {
        LdaLookupContextSlotNoCellAssembler::destroy(&*this)
    }
}

/// LdaLookupContextSlot <name_index>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupContextSlotAssembler {
    pub base: InterpreterLookupContextSlotAssembler,
}

rt::derives!(LdaLookupContextSlotAssembler, base: InterpreterLookupContextSlotAssembler);

impl LdaLookupContextSlotAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaLookupContextSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupContextSlot, scale));
        state.set_initial_debug_information(
            c"LdaLookupContextSlot".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            469,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.lookup_context_slot(FunctionId::LoadLookupSlot, ContextMode::HasContextCells);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterLookupContextSlotAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupContextSlotAssembler::construct(self, state, bytecode, scale);
        // LdaLookupContextSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
    }
}

impl rt::Destroy for LdaLookupContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupContextSlotAssembler) { LdaLookupContextSlotAssembler::destroy(&*this) }
}

/// LdaLookupContextSlotInsideTypeof <name_index>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically without causing a NoReferenceError.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupContextSlotNoCellInsideTypeofAssembler {
    pub base: InterpreterLookupContextSlotAssembler,
}

rt::derives!(LdaLookupContextSlotNoCellInsideTypeofAssembler, base: InterpreterLookupContextSlotAssembler);

impl LdaLookupContextSlotNoCellInsideTypeofAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaLookupContextSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupContextSlotNoCellInsideTypeof, scale));
        state.set_initial_debug_information(
            c"LdaLookupContextSlotNoCellInsideTypeof".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            478,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.lookup_context_slot(FunctionId::LoadLookupSlotInsideTypeof, ContextMode::NoContextCells);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterLookupContextSlotAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupContextSlotAssembler::construct(self, state, bytecode, scale);
        // LdaLookupContextSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
    }
}

impl rt::Destroy for LdaLookupContextSlotNoCellInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupContextSlotNoCellInsideTypeofAssembler) {
        LdaLookupContextSlotNoCellInsideTypeofAssembler::destroy(&*this)
    }
}

/// LdaLookupContextSlotInsideTypeof <name_index>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically without causing a NoReferenceError.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupContextSlotInsideTypeofAssembler {
    pub base: InterpreterLookupContextSlotAssembler,
}

rt::derives!(LdaLookupContextSlotInsideTypeofAssembler, base: InterpreterLookupContextSlotAssembler);

impl LdaLookupContextSlotInsideTypeofAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaLookupContextSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupContextSlotInsideTypeof, scale));
        state.set_initial_debug_information(
            c"LdaLookupContextSlotInsideTypeof".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            488,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.lookup_context_slot(FunctionId::LoadLookupSlotInsideTypeof, ContextMode::HasContextCells);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterLookupContextSlotAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupContextSlotAssembler::construct(self, state, bytecode, scale);
        // LdaLookupContextSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
    }
}

impl rt::Destroy for LdaLookupContextSlotInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupContextSlotInsideTypeofAssembler) {
        LdaLookupContextSlotInsideTypeofAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLookupGlobalAssembler {
    pub base: InterpreterLoadGlobalAssembler,
}

rt::derives!(InterpreterLookupGlobalAssembler, base: InterpreterLoadGlobalAssembler);

impl InterpreterLookupGlobalAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterLoadGlobalAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, operand_scale: OperandScale) {
        InterpreterLoadGlobalAssembler::construct(self, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn lookup_global_slot(&self, function_id: FunctionId) {
        let context = self.get_context();
        let depth = self.bytecode_operand_u_imm(2);
        rt::object!(slowpath = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        // Check for context extensions to allow the fast path
        self.goto_if_has_context_extension_up_to_depth(context, depth, slowpath);
        // Fast path does a normal load global
        let typeof_mode: TypeofMode = if matches!(function_id, FunctionId::LoadLookupSlotInsideTypeof) {
            TypeofMode::Inside
        } else {
            TypeofMode::NotInside
        };
        self.lda_global(LOOKUP_GLOBAL_SLOT_SLOT_OPERAND_INDEX, LOOKUP_GLOBAL_SLOT_NAME_OPERAND_INDEX, typeof_mode);
        // Slow path when we have to call out to the runtime
        self.bind(slowpath);
        let name = cast!(self, self.load_constant_pool_entry_at_operand_index(0), Object, Name);
        let result =
            self.call_runtime_with_arg_2::<Object, Name>(function_id, TNode::from_t_node_context(context), name);
        self.set_accumulator(result);
        self.dispatch();
    }
}

pub const LOOKUP_GLOBAL_SLOT_NAME_OPERAND_INDEX: i32 = 0;

pub const LOOKUP_GLOBAL_SLOT_SLOT_OPERAND_INDEX: i32 = 1;

/// LdaLookupGlobalSlot <name_index> <feedback_slot> <depth>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupGlobalSlotAssembler {
    pub base: InterpreterLookupGlobalAssembler,
}

rt::derives!(LdaLookupGlobalSlotAssembler, base: InterpreterLookupGlobalAssembler);

impl LdaLookupGlobalSlotAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaLookupGlobalSlot <name_index> <feedback_slot> <depth>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupGlobalSlot, scale));
        state.set_initial_debug_information(
            c"LdaLookupGlobalSlot".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            536,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.lookup_global_slot(FunctionId::LoadLookupSlot); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterLookupGlobalAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupGlobalAssembler::construct(self, state, bytecode, scale);
        // LdaLookupGlobalSlot <name_index> <feedback_slot> <depth>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
    }
}

impl rt::Destroy for LdaLookupGlobalSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupGlobalSlotAssembler) { LdaLookupGlobalSlotAssembler::destroy(&*this) }
}

/// LdaLookupGlobalSlotInsideTypeof <name_index> <feedback_slot> <depth>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically without causing a NoReferenceError.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupGlobalSlotInsideTypeofAssembler {
    pub base: InterpreterLookupGlobalAssembler,
}

rt::derives!(LdaLookupGlobalSlotInsideTypeofAssembler, base: InterpreterLookupGlobalAssembler);

impl LdaLookupGlobalSlotInsideTypeofAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LdaLookupGlobalSlotInsideTypeof <name_index> <feedback_slot> <depth>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupGlobalSlotInsideTypeof, scale));
        state.set_initial_debug_information(
            c"LdaLookupGlobalSlotInsideTypeof".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            545,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.lookup_global_slot(FunctionId::LoadLookupSlotInsideTypeof); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterLookupGlobalAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupGlobalAssembler::construct(self, state, bytecode, scale);
        // LdaLookupGlobalSlotInsideTypeof <name_index> <feedback_slot> <depth>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
    }
}

impl rt::Destroy for LdaLookupGlobalSlotInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupGlobalSlotInsideTypeofAssembler) {
        LdaLookupGlobalSlotInsideTypeofAssembler::destroy(&*this)
    }
}

/// StaLookupSlot <name_index> <flags>
///
/// Store the object in accumulator to the object with the name in constant
/// pool entry |name_index|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaLookupSlotAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(StaLookupSlotAssembler, base: InterpreterAssembler);

impl StaLookupSlotAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // StaLookupSlot <name_index> <flags>
        //
        // Store the object in accumulator to the object with the name in constant
        // pool entry |name_index|.
        rt::object!(assembler = Self::construct(state, Bytecode::StaLookupSlot, scale));
        state.set_initial_debug_information(
            c"StaLookupSlot".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            553,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        let name = cast!(self, self.load_constant_pool_entry_at_operand_index(0), Object, Name);
        let bytecode_flags = self.bytecode_operand_flag8(1);
        let context = self.get_context();
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.p().cast())
        );
        rt::object!(sloppy = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(strict = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(end = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        // DCHECK_EQ(0, LanguageMode::Sloppy);
        // DCHECK_EQ(1, LanguageMode::Strict);
        rt::dcheck!(LookupHoistingMode::Normal == LookupHoistingMode::Normal);
        rt::dcheck!(LookupHoistingMode::LegacySloppy == LookupHoistingMode::LegacySloppy);
        self.branch_integral_t(
            TNode::from_t_node(self.is_set_word32_2::<{ BitField::<LanguageMode, 0, 1, u8>::MASK_LANGUAGE_MODE }>(
                TNode::from_t_node_uint32_t(bytecode_flags),
            )),
            strict,
            sloppy,
            BranchHint::None,
        );
        self.bind(strict);
        var_result.assign(self.call_runtime_object_t_node::<Object, Name>(
            FunctionId::StoreLookupSlot_Strict,
            TNode::from_t_node_context(context),
            name,
            value,
        ));
        self.goto(end);
        self.bind(sloppy);
        {
            rt::object!(hoisting = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
            rt::object!(ordinary = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
            self.branch_integral_t(
                TNode::from_t_node(self.is_set_word32_2::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(
                    TNode::from_t_node_uint32_t(bytecode_flags),
                )),
                hoisting,
                ordinary,
                BranchHint::None,
            );
            self.bind(hoisting);
            var_result.assign(self.call_runtime_object_t_node::<Object, Name>(
                FunctionId::StoreLookupSlot_SloppyHoisting,
                TNode::from_t_node_context(context),
                name,
                value,
            ));
            self.goto(end);
            self.bind(ordinary);
            var_result.assign(self.call_runtime_object_t_node::<Object, Name>(
                FunctionId::StoreLookupSlot_Sloppy,
                TNode::from_t_node_context(context),
                name,
                value,
            ));
            self.goto(end);
        }
        self.bind(end);
        self.set_accumulator(var_result.value());
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // StaLookupSlot <name_index> <flags>
        //
        // Store the object in accumulator to the object with the name in constant
        // pool entry |name_index|.
    }
}

impl rt::Destroy for StaLookupSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaLookupSlotAssembler) { StaLookupSlotAssembler::destroy(&*this) }
}

/// get_named_property <object> <name_index> <slot>
///
/// Calls the LoadIC at FeedBackVector slot <slot> for <object> and the name at
/// constant pool entry <name_index>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNamedPropertyAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(GetNamedPropertyAssembler, base: InterpreterAssembler);

impl GetNamedPropertyAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // get_named_property <object> <name_index> <slot>
        //
        // Calls the LoadIC at FeedBackVector slot <slot> for <object> and the name at
        // constant pool entry <name_index>.
        rt::object!(assembler = Self::construct(state, Bytecode::GetNamedProperty, scale));
        state.set_initial_debug_information(
            c"GetNamedProperty".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            610,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        // Load receiver.
        let recv = cast!(self, self.load_register_at_operand_index(0), Object, JSAny);
        // Load the name and context lazily.
        rt::scoped!(
            function_3<TNode<TaggedIndex>>,
            lazy_slot = rt::function!(move || self.bytecode_operand_feedback_slot_tagged_index(2))
        );
        rt::object!(
            function_3<TNode<Name>>,
            lazy_name =
                function_3::<TNode<Name>>::construct::<GenerateImplClosure>(GenerateImplClosure { this_: self.p() })
        );
        rt::scoped!(function_3<TNode<Context>>, lazy_context = rt::function!(move || self.get_context()));
        rt::object!(done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.p().cast())
        );
        rt::scoped!(ExitPoint, exit_point = ExitPoint::with_out(self.p().cast(), done, var_result));
        rt::object!(accessor_asm = AccessorAssembler::construct(self.state()));
        rt::local!(lazy_p, LazyLoadICParameters);
        {
            rt::scoped!(function_3<TNode<Context>>, t = function_3::new_copy(lazy_context.p()));
            rt::scoped!(function_3<TNode<Name>>, t_2 = function_3::new_copy(lazy_name));
            rt::object!(
                function_3<TNode<Object>>,
                t_3 = function_3::<TNode<Object>>::construct_2::<function_3<TNode<Name>>, Ptr<function_3<TNode<Name>>>>(
                    t_2.p()
                )
            );
            rt::scoped!(function_3<TNode<TaggedIndex>>, t_4 = function_3::new_copy(lazy_slot.p()));
            accessor_asm.make_lazy_load_ic_parameters(
                lazy_p,
                t.p(),
                recv,
                t_3,
                t_4.p(),
                feedback_vector,
                optional_3::from_nullopt_t(NULLOPT),
            );
        }
        let _lazy_p = rt::guard(lazy_p);
        accessor_asm.load_ic_bytecode_handler(lazy_p, exit_point.p());
        self.bind(done);
        self.set_accumulator(var_result.value());
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateImplClosure {
    pub this_: Ptr<GetNamedPropertyAssembler>,
}

impl GenerateImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> CodeAssemblerCheckedNode<Object, true> {
        cast!(self, self.this_.load_constant_pool_entry_at_operand_index(1))
    }
}

impl GetNamedPropertyAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // get_named_property <object> <name_index> <slot>
        //
        // Calls the LoadIC at FeedBackVector slot <slot> for <object> and the name at
        // constant pool entry <name_index>.
    }
}

impl rt::Destroy for GetNamedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetNamedPropertyAssembler) { GetNamedPropertyAssembler::destroy(&*this) }
}

/// GetNamedPropertyFromSuper <receiver> <name_index> <slot>
///
/// Calls the LoadSuperIC at FeedBackVector slot <slot> for <receiver>, home
/// object's prototype (home object in the accumulator) and the name at constant
/// pool entry <name_index>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNamedPropertyFromSuperAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(GetNamedPropertyFromSuperAssembler, base: InterpreterAssembler);

impl GetNamedPropertyFromSuperAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // GetNamedPropertyFromSuper <receiver> <name_index> <slot>
        //
        // Calls the LoadSuperIC at FeedBackVector slot <slot> for <receiver>, home
        // object's prototype (home object in the accumulator) and the name at constant
        // pool entry <name_index>.
        rt::object!(assembler = Self::construct(state, Bytecode::GetNamedPropertyFromSuper, scale));
        state.set_initial_debug_information(
            c"GetNamedPropertyFromSuper".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            646,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let receiver = self.load_register_at_operand_index(0);
        let home_object = cast!(self, self.get_accumulator(), Object, HeapObject);
        let home_object_prototype =
            TNode::<Object>::from_t_node_js_prototype(self.load_map_prototype(self.load_map(home_object)));
        let name = self.load_constant_pool_entry_at_operand_index(1);
        let slot = self.bytecode_operand_feedback_slot_tagged_index(2);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let context = self.get_context();
        let result = self.call_builtin_with_5_args::<Object, Object, Object, Object, TaggedIndex, HeapObject>(
            builtin::LoadSuperIC,
            TNode::from_t_node_context(context),
            receiver,
            home_object_prototype,
            name,
            slot,
            feedback_vector,
        );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // GetNamedPropertyFromSuper <receiver> <name_index> <slot>
        //
        // Calls the LoadSuperIC at FeedBackVector slot <slot> for <receiver>, home
        // object's prototype (home object in the accumulator) and the name at constant
        // pool entry <name_index>.
    }
}

impl rt::Destroy for GetNamedPropertyFromSuperAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetNamedPropertyFromSuperAssembler) {
        GetNamedPropertyFromSuperAssembler::destroy(&*this)
    }
}

/// GetKeyedProperty <object> <slot>
///
/// Calls the KeyedLoadIC at FeedBackVector slot <slot> for <object> and the key
/// in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetKeyedPropertyAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(GetKeyedPropertyAssembler, base: InterpreterAssembler);

impl GetKeyedPropertyAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // GetKeyedProperty <object> <slot>
        //
        // Calls the KeyedLoadIC at FeedBackVector slot <slot> for <object> and the key
        // in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::GetKeyedProperty, scale));
        state.set_initial_debug_information(
            c"GetKeyedProperty".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            666,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.load_register_at_operand_index(0);
        let name = self.get_accumulator();
        let slot = self.bytecode_operand_feedback_slot_tagged_index(1);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let context = self.get_context();
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.p().cast())
        );
        var_result.assign(self.call_builtin_with_4_args::<Object, Object, Object, TaggedIndex, HeapObject>(
            builtin::KeyedLoadIC,
            TNode::from_t_node_context(context),
            object,
            name,
            slot,
            feedback_vector,
        ));
        self.set_accumulator(var_result.value());
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // GetKeyedProperty <object> <slot>
        //
        // Calls the KeyedLoadIC at FeedBackVector slot <slot> for <object> and the key
        // in the accumulator.
    }
}

impl rt::Destroy for GetKeyedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetKeyedPropertyAssembler) { GetKeyedPropertyAssembler::destroy(&*this) }
}

/// GetEnumeratedKeyedProperty <object> <enum_index> <cache_type> <slot>
///
/// Calls the EnumeratedKeyedLoadIC at FeedBackVector slot <slot> for <object>
/// and the key in the accumulator. The key is coming from the each target of a
/// for-in loop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetEnumeratedKeyedPropertyAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(GetEnumeratedKeyedPropertyAssembler, base: InterpreterAssembler);

impl GetEnumeratedKeyedPropertyAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // GetEnumeratedKeyedProperty <object> <enum_index> <cache_type> <slot>
        //
        // Calls the EnumeratedKeyedLoadIC at FeedBackVector slot <slot> for <object>
        // and the key in the accumulator. The key is coming from the each target of a
        // for-in loop.
        rt::object!(assembler = Self::construct(state, Bytecode::GetEnumeratedKeyedProperty, scale));
        state.set_initial_debug_information(
            c"GetEnumeratedKeyedProperty".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            685,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.load_register_at_operand_index(0);
        let name = self.get_accumulator();
        let enum_index = cast!(self, self.load_register_at_operand_index(1), Object, Smi);
        let cache_type = self.load_register_at_operand_index(2);
        let slot = self.bytecode_operand_feedback_slot_tagged_index(3);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let context = self.get_context();
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.p().cast())
        );
        var_result.assign(self.call_builtin::<Smi, Object, TaggedIndex, HeapObject>(
            builtin::EnumeratedKeyedLoadIC,
            TNode::from_t_node_context(context),
            object,
            name,
            enum_index,
            cache_type,
            slot,
            feedback_vector,
        ));
        self.set_accumulator(var_result.value());
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // GetEnumeratedKeyedProperty <object> <enum_index> <cache_type> <slot>
        //
        // Calls the EnumeratedKeyedLoadIC at FeedBackVector slot <slot> for <object>
        // and the key in the accumulator. The key is coming from the each target of a
        // for-in loop.
    }
}

impl rt::Destroy for GetEnumeratedKeyedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetEnumeratedKeyedPropertyAssembler) {
        GetEnumeratedKeyedPropertyAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterSetNamedPropertyAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(InterpreterSetNamedPropertyAssembler, base: InterpreterAssembler);

impl InterpreterSetNamedPropertyAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, operand_scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn set_named_property(&self, ic_builtin: Builtin, property_type: NamedPropertyType) {
        let object = self.load_register_at_operand_index(0);
        let name = cast!(self, self.load_constant_pool_entry_at_operand_index(1), Object, Name);
        let value = self.get_accumulator();
        let slot = self.bytecode_operand_feedback_slot_tagged_index(2);
        let maybe_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let context = self.get_context();
        let result = self.call_builtin_with_5_args::<Object, Object, Name, Object, TaggedIndex, HeapObject>(
            ic_builtin,
            TNode::from_t_node_context(context),
            object,
            name,
            value,
            slot,
            maybe_vector,
        );
        // To avoid special logic in the deoptimizer to re-materialize the value in
        // the accumulator, we clobber the accumulator after the IC call. It
        // doesn't really matter what we write to the accumulator here, since we
        // restore to the correct value on the outside. Storing the result means we
        // don't need to keep unnecessary state alive across the callstub.
        self.clobber_accumulator(result);
        self.dispatch();
    }
}

/// set_named_property <object> <name_index> <slot>
///
/// Calls the StoreIC at FeedBackVector slot <slot> for <object> and
/// the name in constant pool entry <name_index> with the value in the
/// accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetNamedPropertyAssembler {
    pub base: InterpreterSetNamedPropertyAssembler,
}

rt::derives!(SetNamedPropertyAssembler, base: InterpreterSetNamedPropertyAssembler);

impl SetNamedPropertyAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // set_named_property <object> <name_index> <slot>
        //
        // Calls the StoreIC at FeedBackVector slot <slot> for <object> and
        // the name in constant pool entry <name_index> with the value in the
        // accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::SetNamedProperty, scale));
        state.set_initial_debug_information(
            c"SetNamedProperty".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            733,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        // StoreIC is currently a base class for multiple property store operations
        // and contains mixed logic for named and keyed, set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetNamedIC as a subclass of StoreIC, which can be
        // called here.
        self.set_named_property(builtin::StoreIC, NamedPropertyType::NotOwn);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterSetNamedPropertyAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterSetNamedPropertyAssembler::construct(self, state, bytecode, scale);
        // set_named_property <object> <name_index> <slot>
        //
        // Calls the StoreIC at FeedBackVector slot <slot> for <object> and
        // the name in constant pool entry <name_index> with the value in the
        // accumulator.
    }
}

impl rt::Destroy for SetNamedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetNamedPropertyAssembler) { SetNamedPropertyAssembler::destroy(&*this) }
}

/// define_named_own_property <object> <name_index> <slot>
///
/// Calls the define_named_own_ic at FeedBackVector slot <slot> for <object> and
/// the name in constant pool entry <name_index> with the value in the
/// accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineNamedOwnPropertyAssembler {
    pub base: InterpreterSetNamedPropertyAssembler,
}

rt::derives!(DefineNamedOwnPropertyAssembler, base: InterpreterSetNamedPropertyAssembler);

impl DefineNamedOwnPropertyAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // define_named_own_property <object> <name_index> <slot>
        //
        // Calls the define_named_own_ic at FeedBackVector slot <slot> for <object> and
        // the name in constant pool entry <name_index> with the value in the
        // accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::DefineNamedOwnProperty, scale));
        state.set_initial_debug_information(
            c"DefineNamedOwnProperty".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            747,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.set_named_property(builtin::DefineNamedOwnIC, NamedPropertyType::Own); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterSetNamedPropertyAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterSetNamedPropertyAssembler::construct(self, state, bytecode, scale);
        // define_named_own_property <object> <name_index> <slot>
        //
        // Calls the define_named_own_ic at FeedBackVector slot <slot> for <object> and
        // the name in constant pool entry <name_index> with the value in the
        // accumulator.
    }
}

impl rt::Destroy for DefineNamedOwnPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefineNamedOwnPropertyAssembler) { DefineNamedOwnPropertyAssembler::destroy(&*this) }
}

/// define_named_own_property_in_literal <object> <name_index> <slot>
///
/// Same as define_named_own_property, but only used for the initializing store of
/// a property of an object literal created from a boilerplate, where the
/// property still holds the uninitialized value. Optimizing compilers rely on
/// this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineNamedOwnPropertyInLiteralAssembler {
    pub base: InterpreterSetNamedPropertyAssembler,
}

rt::derives!(DefineNamedOwnPropertyInLiteralAssembler, base: InterpreterSetNamedPropertyAssembler);

impl DefineNamedOwnPropertyInLiteralAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // define_named_own_property_in_literal <object> <name_index> <slot>
        //
        // Same as define_named_own_property, but only used for the initializing store of
        // a property of an object literal created from a boilerplate, where the
        // property still holds the uninitialized value. Optimizing compilers rely on
        // this.
        rt::object!(assembler = Self::construct(state, Bytecode::DefineNamedOwnPropertyInLiteral, scale));
        state.set_initial_debug_information(
            c"DefineNamedOwnPropertyInLiteral".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            758,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.set_named_property(builtin::DefineNamedOwnInLiteralIC, NamedPropertyType::Own);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterSetNamedPropertyAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterSetNamedPropertyAssembler::construct(self, state, bytecode, scale);
        // define_named_own_property_in_literal <object> <name_index> <slot>
        //
        // Same as define_named_own_property, but only used for the initializing store of
        // a property of an object literal created from a boilerplate, where the
        // property still holds the uninitialized value. Optimizing compilers rely on
        // this.
    }
}

impl rt::Destroy for DefineNamedOwnPropertyInLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefineNamedOwnPropertyInLiteralAssembler) {
        DefineNamedOwnPropertyInLiteralAssembler::destroy(&*this)
    }
}

/// set_keyed_property <object> <key> <slot>
///
/// Calls the KeyedStoreIC at FeedbackVector slot <slot> for <object> and
/// the key <key> with the value in the accumulator. This could trigger
/// the setter and the set traps if necessary.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetKeyedPropertyAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(SetKeyedPropertyAssembler, base: InterpreterAssembler);

impl SetKeyedPropertyAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // set_keyed_property <object> <key> <slot>
        //
        // Calls the KeyedStoreIC at FeedbackVector slot <slot> for <object> and
        // the key <key> with the value in the accumulator. This could trigger
        // the setter and the set traps if necessary.
        rt::object!(assembler = Self::construct(state, Bytecode::SetKeyedProperty, scale));
        state.set_initial_debug_information(
            c"SetKeyedProperty".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            768,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.load_register_at_operand_index(0);
        let name = self.load_register_at_operand_index(1);
        let value = self.get_accumulator();
        let slot = self.bytecode_operand_feedback_slot_tagged_index(2);
        let maybe_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let context = self.get_context();
        // KeyedStoreIC is currently a base class for multiple keyed property store
        // operations and contains mixed logic for set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetKeyedIC as a subclass of KeyedStoreIC, which
        // can be called here.
        let result = self.call_builtin_with_5_args::<Object, Object, Object, Object, TaggedIndex, HeapObject>(
            builtin::KeyedStoreIC,
            TNode::from_t_node_context(context),
            object,
            name,
            value,
            slot,
            maybe_vector,
        );
        // To avoid special logic in the deoptimizer to re-materialize the value in
        // the accumulator, we clobber the accumulator after the IC call. It
        // doesn't really matter what we write to the accumulator here, since we
        // restore to the correct value on the outside. Storing the result means we
        // don't need to keep unnecessary state alive across the callstub.
        self.clobber_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // set_keyed_property <object> <key> <slot>
        //
        // Calls the KeyedStoreIC at FeedbackVector slot <slot> for <object> and
        // the key <key> with the value in the accumulator. This could trigger
        // the setter and the set traps if necessary.
    }
}

impl rt::Destroy for SetKeyedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetKeyedPropertyAssembler) { SetKeyedPropertyAssembler::destroy(&*this) }
}

/// define_keyed_own_property <object> <key> <flags> <slot>
///
/// Calls the define_keyed_own_ic at FeedbackVector slot <slot> for <object> and
/// the key <key> with the value in the accumulator. Whether set_function_name
/// is stored in DefineKeyedOwnPropertyFlags <flags>.
///
/// This is similar to set_keyed_property, but avoids checking the prototype
/// chain, and in the case of private names, throws if the private name already
/// exists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineKeyedOwnPropertyAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DefineKeyedOwnPropertyAssembler, base: InterpreterAssembler);

impl DefineKeyedOwnPropertyAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // define_keyed_own_property <object> <key> <flags> <slot>
        //
        // Calls the define_keyed_own_ic at FeedbackVector slot <slot> for <object> and
        // the key <key> with the value in the accumulator. Whether set_function_name
        // is stored in DefineKeyedOwnPropertyFlags <flags>.
        //
        // This is similar to set_keyed_property, but avoids checking the prototype
        // chain, and in the case of private names, throws if the private name already
        // exists.
        rt::object!(assembler = Self::construct(state, Bytecode::DefineKeyedOwnProperty, scale));
        state.set_initial_debug_information(
            c"DefineKeyedOwnProperty".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            801,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.load_register_at_operand_index(0);
        let name = self.load_register_at_operand_index(1);
        let value = self.get_accumulator();
        let flags = self.smi_from_int32(self.unchecked_cast_t_node::<Int32T, Uint32T>(self.bytecode_operand_flag8(2)));
        let slot = self.bytecode_operand_feedback_slot_tagged_index(3);
        let maybe_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let context = self.get_context();
        let result = self.call_builtin::<Object, Smi, TaggedIndex, HeapObject>(
            builtin::DefineKeyedOwnIC,
            TNode::from_t_node_context(context),
            object,
            name,
            value,
            flags,
            slot,
            maybe_vector,
        );
        // To avoid special logic in the deoptimizer to re-materialize the value in
        // the accumulator, we clobber the accumulator after the IC call. It
        // doesn't really matter what we write to the accumulator here, since we
        // restore to the correct value on the outside. Storing the result means we
        // don't need to keep unnecessary state alive across the callstub.
        self.clobber_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // define_keyed_own_property <object> <key> <flags> <slot>
        //
        // Calls the define_keyed_own_ic at FeedbackVector slot <slot> for <object> and
        // the key <key> with the value in the accumulator. Whether set_function_name
        // is stored in DefineKeyedOwnPropertyFlags <flags>.
        //
        // This is similar to set_keyed_property, but avoids checking the prototype
        // chain, and in the case of private names, throws if the private name already
        // exists.
    }
}

impl rt::Destroy for DefineKeyedOwnPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefineKeyedOwnPropertyAssembler) { DefineKeyedOwnPropertyAssembler::destroy(&*this) }
}

/// StaInArrayLiteral <array> <index> <slot>
///
/// Calls the StoreInArrayLiteralIC at FeedbackVector slot <slot> for <array> and
/// the key <index> with the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaInArrayLiteralAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(StaInArrayLiteralAssembler, base: InterpreterAssembler);

impl StaInArrayLiteralAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // StaInArrayLiteral <array> <index> <slot>
        //
        // Calls the StoreInArrayLiteralIC at FeedbackVector slot <slot> for <array> and
        // the key <index> with the value in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::StaInArrayLiteral, scale));
        state.set_initial_debug_information(
            c"StaInArrayLiteral".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            827,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let array = self.load_register_at_operand_index(0);
        let index = self.load_register_at_operand_index(1);
        let value = self.get_accumulator();
        let slot = self.bytecode_operand_feedback_slot_tagged_index(2);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let context = self.get_context();
        let result = self.call_builtin_with_5_args::<Object, Object, Object, Object, TaggedIndex, HeapObject>(
            builtin::StoreInArrayLiteralIC,
            TNode::from_t_node_context(context),
            array,
            index,
            value,
            slot,
            feedback_vector,
        );
        // To avoid special logic in the deoptimizer to re-materialize the value in
        // the accumulator, we clobber the accumulator after the IC call. It
        // doesn't really matter what we write to the accumulator here, since we
        // restore to the correct value on the outside. Storing the result means we
        // don't need to keep unnecessary state alive across the callstub.
        self.clobber_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // StaInArrayLiteral <array> <index> <slot>
        //
        // Calls the StoreInArrayLiteralIC at FeedbackVector slot <slot> for <array> and
        // the key <index> with the value in the accumulator.
    }
}

impl rt::Destroy for StaInArrayLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaInArrayLiteralAssembler) { StaInArrayLiteralAssembler::destroy(&*this) }
}

/// define_keyed_own_property_in_literal <object> <name> <flags> <slot>
///
/// Define a property <name> with value from the accumulator in <object>.
/// Property attributes and whether set_function_name are stored in
/// DefineKeyedOwnPropertyInLiteralFlags <flags>.
///
/// This definition is not observable and is used only for definitions
/// in object or class literals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineKeyedOwnPropertyInLiteralAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DefineKeyedOwnPropertyInLiteralAssembler, base: InterpreterAssembler);

impl DefineKeyedOwnPropertyInLiteralAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // define_keyed_own_property_in_literal <object> <name> <flags> <slot>
        //
        // Define a property <name> with value from the accumulator in <object>.
        // Property attributes and whether set_function_name are stored in
        // DefineKeyedOwnPropertyInLiteralFlags <flags>.
        //
        // This definition is not observable and is used only for definitions
        // in object or class literals.
        rt::object!(assembler = Self::construct(state, Bytecode::DefineKeyedOwnPropertyInLiteral, scale));
        state.set_initial_debug_information(
            c"DefineKeyedOwnPropertyInLiteral".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            855,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.load_register_at_operand_index(0);
        let name = self.load_register_at_operand_index(1);
        let value = self.get_accumulator();
        let flags = self.smi_from_int32(self.unchecked_cast_t_node::<Int32T, Uint32T>(self.bytecode_operand_flag8(2)));
        let slot = self.bytecode_operand_feedback_slot_tagged_index(3);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let context = self.get_context();
        self.call_runtime_object_heap_object(
            FunctionId::DefineKeyedOwnPropertyInLiteral,
            TNode::from_t_node_context(context),
            object,
            name,
            value,
            flags,
            feedback_vector,
            slot,
        );
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // define_keyed_own_property_in_literal <object> <name> <flags> <slot>
        //
        // Define a property <name> with value from the accumulator in <object>.
        // Property attributes and whether set_function_name are stored in
        // DefineKeyedOwnPropertyInLiteralFlags <flags>.
        //
        // This definition is not observable and is used only for definitions
        // in object or class literals.
    }
}

impl rt::Destroy for DefineKeyedOwnPropertyInLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefineKeyedOwnPropertyInLiteralAssembler) {
        DefineKeyedOwnPropertyInLiteralAssembler::destroy(&*this)
    }
}

/// lda_module_variable <cell_index> <depth>
///
/// Load the contents of a module variable into the accumulator.  The variable is
/// identified by <cell_index>.  <depth> is the depth of the current context
/// relative to the module context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaModuleVariableAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LdaModuleVariableAssembler, base: InterpreterAssembler);

impl LdaModuleVariableAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // lda_module_variable <cell_index> <depth>
        //
        // Load the contents of a module variable into the accumulator.  The variable is
        // identified by <cell_index>.  <depth> is the depth of the current context
        // relative to the module context.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaModuleVariable, scale));
        state.set_initial_debug_information(
            c"LdaModuleVariable".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            876,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let cell_index = self.bytecode_operand_imm_int_ptr(0);
        let depth = self.bytecode_operand_u_imm(1);
        let module_context = self.get_context_at_depth(self.get_context(), depth);
        let module = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(module_context, ContextField::EXTENSION_INDEX as i32),
            Object,
            SourceTextModule
        );
        rt::object!(if_export = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_import = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(end = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(
            TNode::from_t_node(self.int_ptr_greater_than(
                TNode::from_t_node_int_ptr_t(cell_index),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            if_export,
            if_import,
            BranchHint::None,
        );
        self.bind(if_export);
        let regular_exports = self.load_object_field_as::<FixedArray, MachineTypeOf_2<FixedArray>>(
            TNode::<HeapObject>::from_t_node_source_text_module(module),
            offset_of!(SourceTextModule, regular_exports) as i32,
        );
        // The actual array index is (cell_index - 1).
        let export_index = self.int_ptr_sub(cell_index, self.int_ptr_constant(1));
        let cell = cast!(
            self,
            self.load_fixed_array_element_t_node::<IntPtrT>(regular_exports, export_index, 0, CheckBounds::Always),
            Object,
            Cell
        );
        self.set_accumulator(
            self.load_object_field(TNode::<HeapObject>::from_t_node_cell(cell), offset_of!(Cell, maybe_value) as i32),
        );
        self.goto(end);
        self.bind(if_import);
        let regular_imports = self.load_object_field_as::<FixedArray, MachineTypeOf_2<FixedArray>>(
            TNode::<HeapObject>::from_t_node_source_text_module(module),
            offset_of!(SourceTextModule, regular_imports) as i32,
        );
        // The actual array index is (-cell_index - 1).
        let import_index = self.int_ptr_sub(self.int_ptr_constant(-1), cell_index);
        let cell = cast!(
            self,
            self.load_fixed_array_element_t_node::<IntPtrT>(regular_imports, import_index, 0, CheckBounds::Always),
            Object,
            Cell
        );
        self.set_accumulator(
            self.load_object_field(TNode::<HeapObject>::from_t_node_cell(cell), offset_of!(Cell, maybe_value) as i32),
        );
        self.goto(end);
        self.bind(end);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // lda_module_variable <cell_index> <depth>
        //
        // Load the contents of a module variable into the accumulator.  The variable is
        // identified by <cell_index>.  <depth> is the depth of the current context
        // relative to the module context.
    }
}

impl rt::Destroy for LdaModuleVariableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaModuleVariableAssembler) { LdaModuleVariableAssembler::destroy(&*this) }
}

/// sta_module_variable <cell_index> <depth>
///
/// Store accumulator to the module variable identified by <cell_index>.
/// <depth> is the depth of the current context relative to the module context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaModuleVariableAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(StaModuleVariableAssembler, base: InterpreterAssembler);

impl StaModuleVariableAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // sta_module_variable <cell_index> <depth>
        //
        // Store accumulator to the module variable identified by <cell_index>.
        // <depth> is the depth of the current context relative to the module context.
        rt::object!(assembler = Self::construct(state, Bytecode::StaModuleVariable, scale));
        state.set_initial_debug_information(
            c"StaModuleVariable".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            920,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        let cell_index = self.bytecode_operand_imm_int_ptr(0);
        let depth = self.bytecode_operand_u_imm(1);
        let module_context = self.get_context_at_depth(self.get_context(), depth);
        let module = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(module_context, ContextField::EXTENSION_INDEX as i32),
            Object,
            SourceTextModule
        );
        rt::object!(if_export = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_import = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(end = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(
            TNode::from_t_node(self.int_ptr_greater_than(
                TNode::from_t_node_int_ptr_t(cell_index),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            if_export,
            if_import,
            BranchHint::None,
        );
        self.bind(if_export);
        let regular_exports = self.load_object_field_as::<FixedArray, MachineTypeOf_2<FixedArray>>(
            TNode::<HeapObject>::from_t_node_source_text_module(module),
            offset_of!(SourceTextModule, regular_exports) as i32,
        );
        // The actual array index is (cell_index - 1).
        let export_index = self.int_ptr_sub(cell_index, self.int_ptr_constant(1));
        let cell = cast!(
            self,
            self.load_fixed_array_element_t_node::<IntPtrT>(regular_exports, export_index, 0, CheckBounds::Always),
            Object,
            HeapObject
        );
        self.store_object_field_object(cell, offset_of!(Cell, maybe_value) as i32, value);
        self.goto(end);
        self.bind(if_import);
        // Not supported (probably never).
        self.abort(AbortReason::UnsupportedModuleOperation);
        self.goto(end);
        self.bind(end);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // sta_module_variable <cell_index> <depth>
        //
        // Store accumulator to the module variable identified by <cell_index>.
        // <depth> is the depth of the current context relative to the module context.
    }
}

impl rt::Destroy for StaModuleVariableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaModuleVariableAssembler) { StaModuleVariableAssembler::destroy(&*this) }
}

/// push_context <context>
///
/// Saves the current context in <context>, and pushes the accumulator as the
/// new current context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushContextAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(PushContextAssembler, base: InterpreterAssembler);

impl PushContextAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // push_context <context>
        //
        // Saves the current context in <context>, and pushes the accumulator as the
        // new current context.
        rt::object!(assembler = Self::construct(state, Bytecode::PushContext, scale));
        state.set_initial_debug_information(
            c"PushContext".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            960,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let new_context = cast!(self, self.get_accumulator(), Object, Context);
        let old_context = self.get_context();
        self.store_register_at_operand_index(TNode::from_t_node_context(old_context), 0);
        self.set_context(new_context);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // push_context <context>
        //
        // Saves the current context in <context>, and pushes the accumulator as the
        // new current context.
    }
}

impl rt::Destroy for PushContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PushContextAssembler) { PushContextAssembler::destroy(&*this) }
}

/// pop_context <context>
///
/// Pops the current context and sets <context> as the new context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PopContextAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(PopContextAssembler, base: InterpreterAssembler);

impl PopContextAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // pop_context <context>
        //
        // Pops the current context and sets <context> as the new context.
        rt::object!(assembler = Self::construct(state, Bytecode::PopContext, scale));
        state.set_initial_debug_information(
            c"PopContext".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            971,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = cast!(self, self.load_register_at_operand_index(0), Object, Context);
        self.set_context(context);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // pop_context <context>
        //
        // Pops the current context and sets <context> as the new context.
    }
}

impl rt::Destroy for PopContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PopContextAssembler) { PopContextAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBinaryOpAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(InterpreterBinaryOpAssembler, base: InterpreterAssembler);

impl InterpreterBinaryOpAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, operand_scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn binary_op_with_embedded_feedback_without_dispatch(&self, generator: rt::MemberFn) {
        let lhs = self.load_register_at_operand_index(0);
        let rhs = self.get_accumulator();
        let context = self.get_context();
        let bytecode_array = self.bytecode_array_tagged_pointer();
        let feedback_offset = self.bytecode_operand_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::temp!(t, function_3<TNode<Context>>);
            rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Smi>>);
            generator.get::<unsafe fn(
                *mut BinaryOpAssembler,
                *const function_3<TNode<Context>>,
                usize,
                usize,
                *const function<*const __policy_storage, *mut TNode<Smi>>,
                bool,
            ) -> TNode<Object>, _>(binop_asm)(
                generator.adjust(binop_asm).raw(),
                ({
                    *t.p().m() = rt::function!(move || context);
                    t.live()
                })
                .raw(),
                rt::same_bytes(lhs),
                rt::same_bytes(rhs),
                ({
                    binop_asm.make_embedded_feedback_updater(t_2.p(), bytecode_array, feedback_offset);
                    t_2.live()
                })
                .raw(),
                /* rhs_known_smi= */ false,
            )
        };
        self.set_accumulator(result);
    }

    #[inline]
    pub unsafe fn binary_op_with_embedded_feedback(&self, generator: rt::MemberFn) {
        self.binary_op_with_embedded_feedback_without_dispatch(generator);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn binary_op_with_feedback_without_dispatch(&self, generator: rt::MemberFn) {
        let lhs = self.load_register_at_operand_index(0);
        let rhs = self.get_accumulator();
        let context = self.get_context();
        let slot_index = self.bytecode_operand_feedback_slot(1);
        let maybe_feedback_vector = self.load_feedback_vector_or_undefined_if_jitless();
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::temp!(t, function_3<TNode<Context>>);
            rt::temp!(t_2, function_3<TNode<HeapObject>>);
            generator.get::<unsafe fn(
                *mut BinaryOpAssembler,
                *const function_3<TNode<Context>>,
                usize,
                usize,
                usize,
                *const function_3<TNode<HeapObject>>,
                i32,
                bool,
            ) -> TNode<Object>, _>(binop_asm)(
                generator.adjust(binop_asm).raw(),
                ({
                    *t.p().m() = rt::function!(move || context);
                    t.live()
                })
                .raw(),
                rt::same_bytes(lhs),
                rt::same_bytes(rhs),
                rt::same_bytes(slot_index),
                ({
                    t_2.p().construct(BinaryOpWithFeedbackWithoutDispatchClosure { maybe_feedback_vector });
                    t_2.live()
                })
                .raw(),
                BINARY_OP_WITH_FEEDBACK_WITHOUT_DISPATCH_MODE as i32,
                false,
            )
        };
        self.set_accumulator(result);
    }
}

pub const BINARY_OP_WITH_FEEDBACK_WITHOUT_DISPATCH_MODE: UpdateFeedbackMode = UpdateFeedbackMode::OptionalFeedback;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpWithFeedbackWithoutDispatchClosure {
    pub maybe_feedback_vector: TNode<Union<FeedbackVector, Undefined>>,
}

impl BinaryOpWithFeedbackWithoutDispatchClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<Union<FeedbackVector, Undefined>> { self.maybe_feedback_vector }
}

impl InterpreterBinaryOpAssembler {
    #[inline]
    pub unsafe fn binary_op_smi_with_embedded_feedback(&self, generator: rt::MemberFn) {
        let lhs = self.get_accumulator();
        let rhs = self.bytecode_operand_imm_smi(0);
        let context = self.get_context();
        let bytecode_array = self.bytecode_array_tagged_pointer();
        let feedback_offset = self.bytecode_operand_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::temp!(t, function_3<TNode<Context>>);
            rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Smi>>);
            generator.get::<unsafe fn(
                *mut BinaryOpAssembler,
                *const function_3<TNode<Context>>,
                usize,
                usize,
                *const function<*const __policy_storage, *mut TNode<Smi>>,
                bool,
            ) -> TNode<Object>, _>(binop_asm)(
                generator.adjust(binop_asm).raw(),
                ({
                    *t.p().m() = rt::function!(move || context);
                    t.live()
                })
                .raw(),
                rt::same_bytes(lhs),
                rt::same_bytes(TNode::<Object>::from_t_node_smi(rhs)),
                ({
                    binop_asm.make_embedded_feedback_updater(t_2.p(), bytecode_array, feedback_offset);
                    t_2.live()
                })
                .raw(),
                /* rhs_known_smi= */ true,
            )
        };
        self.set_accumulator(result);
        self.dispatch();
    }
}

/// Add <src>
///
/// Add register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

rt::derives!(AddAssembler, base: InterpreterBinaryOpAssembler);

impl AddAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Add <src>
        //
        // Add register <src> to accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Add, scale));
        state.set_initial_debug_information(c"Add".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1053);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.binary_op_with_embedded_feedback(rt::MemberFn::new(
            BinaryOpAssembler::generate_add_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    *const function<*const __policy_storage, *mut TNode<Smi>>,
                    bool,
                ) -> TNode<Object>,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(self, state, bytecode, scale);
        // Add <src>
        //
        // Add register <src> to accumulator.
    }
}

impl rt::Destroy for AddAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddAssembler) { AddAssembler::destroy(&*this) }
}

/// add_string_constant_internalize <src>
///
/// Add register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddStringConstantInternalizeAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

rt::derives!(AddStringConstantInternalizeAssembler, base: InterpreterBinaryOpAssembler);

impl AddStringConstantInternalizeAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // add_string_constant_internalize <src>
        //
        // Add register <src> to accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Add_StringConstant_Internalize, scale));
        state.set_initial_debug_information(
            c"Add_StringConstant_Internalize".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1060,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let as_variant = self.unchecked_cast_t_node::<Int32T, Uint32T>(self.bytecode_operand_flag8(2));
        let lhs_is_sc = self.int32_constant(AddStringConstantAndInternalizeVariant::LhsIsStringConstant as i32);
        rt::object!(
            if_lhs_is_string_constant =
                CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rhs_is_string_constant =
                CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(
            TNode::from_t_node(
                self.word32_equal_word32_t(
                    TNode::from_t_node_int32_t(as_variant),
                    TNode::from_t_node_int32_t(lhs_is_sc),
                ),
            ),
            if_lhs_is_string_constant,
            if_rhs_is_string_constant,
            BranchHint::None,
        );
        self.bind(if_lhs_is_string_constant);
        self.binary_op_with_feedback_without_dispatch(rt::MemberFn::new(
            BinaryOpAssembler::generate_add_lhs_is_string_constant_internalize_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    usize,
                    *const function_3<TNode<HeapObject>>,
                    i32,
                    bool,
                ) -> TNode<Object>,
        ));
        self.goto(done);
        self.bind(if_rhs_is_string_constant);
        self.binary_op_with_feedback_without_dispatch(rt::MemberFn::new(
            BinaryOpAssembler::generate_add_rhs_is_string_constant_internalize_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    usize,
                    *const function_3<TNode<HeapObject>>,
                    i32,
                    bool,
                ) -> TNode<Object>,
        ));
        self.goto(done);
        self.bind(done);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(self, state, bytecode, scale);
        // add_string_constant_internalize <src>
        //
        // Add register <src> to accumulator.
    }
}

impl rt::Destroy for AddStringConstantInternalizeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddStringConstantInternalizeAssembler) {
        AddStringConstantInternalizeAssembler::destroy(&*this)
    }
}

/// Sub <src>
///
/// Subtract register <src> from accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

rt::derives!(SubAssembler, base: InterpreterBinaryOpAssembler);

impl SubAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Sub <src>
        //
        // Subtract register <src> from accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Sub, scale));
        state.set_initial_debug_information(c"Sub".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1096);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.binary_op_with_embedded_feedback(rt::MemberFn::new(
            BinaryOpAssembler::generate_subtract_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    *const function<*const __policy_storage, *mut TNode<Smi>>,
                    bool,
                ) -> TNode<Object>,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(self, state, bytecode, scale);
        // Sub <src>
        //
        // Subtract register <src> from accumulator.
    }
}

impl rt::Destroy for SubAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubAssembler) { SubAssembler::destroy(&*this) }
}

/// Mul <src>
///
/// Multiply accumulator by register <src>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MulAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

rt::derives!(MulAssembler, base: InterpreterBinaryOpAssembler);

impl MulAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Mul <src>
        //
        // Multiply accumulator by register <src>.
        rt::object!(assembler = Self::construct(state, Bytecode::Mul, scale));
        state.set_initial_debug_information(c"Mul".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1104);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.binary_op_with_embedded_feedback(rt::MemberFn::new(
            BinaryOpAssembler::generate_multiply_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    *const function<*const __policy_storage, *mut TNode<Smi>>,
                    bool,
                ) -> TNode<Object>,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(self, state, bytecode, scale);
        // Mul <src>
        //
        // Multiply accumulator by register <src>.
    }
}

impl rt::Destroy for MulAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MulAssembler) { MulAssembler::destroy(&*this) }
}

/// Div <src>
///
/// Divide register <src> by accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

rt::derives!(DivAssembler, base: InterpreterBinaryOpAssembler);

impl DivAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Div <src>
        //
        // Divide register <src> by accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Div, scale));
        state.set_initial_debug_information(c"Div".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1112);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.binary_op_with_embedded_feedback(rt::MemberFn::new(
            BinaryOpAssembler::generate_divide_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    *const function<*const __policy_storage, *mut TNode<Smi>>,
                    bool,
                ) -> TNode<Object>,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(self, state, bytecode, scale);
        // Div <src>
        //
        // Divide register <src> by accumulator.
    }
}

impl rt::Destroy for DivAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivAssembler) { DivAssembler::destroy(&*this) }
}

/// Mod <src>
///
/// Modulo register <src> by accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

rt::derives!(ModAssembler, base: InterpreterBinaryOpAssembler);

impl ModAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Mod <src>
        //
        // Modulo register <src> by accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Mod, scale));
        state.set_initial_debug_information(c"Mod".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1119);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.binary_op_with_embedded_feedback(rt::MemberFn::new(
            BinaryOpAssembler::generate_modulus_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    *const function<*const __policy_storage, *mut TNode<Smi>>,
                    bool,
                ) -> TNode<Object>,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(self, state, bytecode, scale);
        // Mod <src>
        //
        // Modulo register <src> by accumulator.
    }
}

impl rt::Destroy for ModAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModAssembler) { ModAssembler::destroy(&*this) }
}

/// Exp <src>
///
/// Exponentiate register <src> (base) with accumulator (exponent).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

rt::derives!(ExpAssembler, base: InterpreterBinaryOpAssembler);

impl ExpAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Exp <src>
        //
        // Exponentiate register <src> (base) with accumulator (exponent).
        rt::object!(assembler = Self::construct(state, Bytecode::Exp, scale));
        state.set_initial_debug_information(c"Exp".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1127);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.binary_op_with_embedded_feedback(rt::MemberFn::new(
            BinaryOpAssembler::generate_exponentiate_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    *const function<*const __policy_storage, *mut TNode<Smi>>,
                    bool,
                ) -> TNode<Object>,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(self, state, bytecode, scale);
        // Exp <src>
        //
        // Exponentiate register <src> (base) with accumulator (exponent).
    }
}

impl rt::Destroy for ExpAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpAssembler) { ExpAssembler::destroy(&*this) }
}

/// AddSmi <imm>
///
/// Adds an immediate value <imm> to the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

rt::derives!(AddSmiAssembler, base: InterpreterBinaryOpAssembler);

impl AddSmiAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // AddSmi <imm>
        //
        // Adds an immediate value <imm> to the value in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::AddSmi, scale));
        state.set_initial_debug_information(c"AddSmi".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1135);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.binary_op_smi_with_embedded_feedback(rt::MemberFn::new(
            BinaryOpAssembler::generate_add_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    *const function<*const __policy_storage, *mut TNode<Smi>>,
                    bool,
                ) -> TNode<Object>,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(self, state, bytecode, scale);
        // AddSmi <imm>
        //
        // Adds an immediate value <imm> to the value in the accumulator.
    }
}

impl rt::Destroy for AddSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddSmiAssembler) { AddSmiAssembler::destroy(&*this) }
}

/// SubSmi <imm>
///
/// Subtracts an immediate value <imm> from the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

rt::derives!(SubSmiAssembler, base: InterpreterBinaryOpAssembler);

impl SubSmiAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // SubSmi <imm>
        //
        // Subtracts an immediate value <imm> from the value in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::SubSmi, scale));
        state.set_initial_debug_information(c"SubSmi".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1142);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.binary_op_smi_with_embedded_feedback(rt::MemberFn::new(
            BinaryOpAssembler::generate_subtract_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    *const function<*const __policy_storage, *mut TNode<Smi>>,
                    bool,
                ) -> TNode<Object>,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(self, state, bytecode, scale);
        // SubSmi <imm>
        //
        // Subtracts an immediate value <imm> from the value in the accumulator.
    }
}

impl rt::Destroy for SubSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubSmiAssembler) { SubSmiAssembler::destroy(&*this) }
}

/// MulSmi <imm>
///
/// Multiplies an immediate value <imm> to the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MulSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

rt::derives!(MulSmiAssembler, base: InterpreterBinaryOpAssembler);

impl MulSmiAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // MulSmi <imm>
        //
        // Multiplies an immediate value <imm> to the value in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::MulSmi, scale));
        state.set_initial_debug_information(c"MulSmi".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1150);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.binary_op_smi_with_embedded_feedback(rt::MemberFn::new(
            BinaryOpAssembler::generate_multiply_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    *const function<*const __policy_storage, *mut TNode<Smi>>,
                    bool,
                ) -> TNode<Object>,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(self, state, bytecode, scale);
        // MulSmi <imm>
        //
        // Multiplies an immediate value <imm> to the value in the accumulator.
    }
}

impl rt::Destroy for MulSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MulSmiAssembler) { MulSmiAssembler::destroy(&*this) }
}

/// DivSmi <imm>
///
/// Divides the value in the accumulator by immediate value <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

rt::derives!(DivSmiAssembler, base: InterpreterBinaryOpAssembler);

impl DivSmiAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // DivSmi <imm>
        //
        // Divides the value in the accumulator by immediate value <imm>.
        rt::object!(assembler = Self::construct(state, Bytecode::DivSmi, scale));
        state.set_initial_debug_information(c"DivSmi".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1158);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.binary_op_smi_with_embedded_feedback(rt::MemberFn::new(
            BinaryOpAssembler::generate_divide_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    *const function<*const __policy_storage, *mut TNode<Smi>>,
                    bool,
                ) -> TNode<Object>,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(self, state, bytecode, scale);
        // DivSmi <imm>
        //
        // Divides the value in the accumulator by immediate value <imm>.
    }
}

impl rt::Destroy for DivSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivSmiAssembler) { DivSmiAssembler::destroy(&*this) }
}

/// ModSmi <imm>
///
/// Modulo accumulator by immediate value <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

rt::derives!(ModSmiAssembler, base: InterpreterBinaryOpAssembler);

impl ModSmiAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ModSmi <imm>
        //
        // Modulo accumulator by immediate value <imm>.
        rt::object!(assembler = Self::construct(state, Bytecode::ModSmi, scale));
        state.set_initial_debug_information(c"ModSmi".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1166);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.binary_op_smi_with_embedded_feedback(rt::MemberFn::new(
            BinaryOpAssembler::generate_modulus_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    *const function<*const __policy_storage, *mut TNode<Smi>>,
                    bool,
                ) -> TNode<Object>,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(self, state, bytecode, scale);
        // ModSmi <imm>
        //
        // Modulo accumulator by immediate value <imm>.
    }
}

impl rt::Destroy for ModSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModSmiAssembler) { ModSmiAssembler::destroy(&*this) }
}

/// ExpSmi <imm>
///
/// Exponentiate accumulator (base) with immediate value <imm> (exponent).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

rt::derives!(ExpSmiAssembler, base: InterpreterBinaryOpAssembler);

impl ExpSmiAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ExpSmi <imm>
        //
        // Exponentiate accumulator (base) with immediate value <imm> (exponent).
        rt::object!(assembler = Self::construct(state, Bytecode::ExpSmi, scale));
        state.set_initial_debug_information(c"ExpSmi".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1174);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.binary_op_smi_with_embedded_feedback(rt::MemberFn::new(
            BinaryOpAssembler::generate_exponentiate_with_feedback_plain
                as unsafe fn(
                    *mut BinaryOpAssembler,
                    *const function_3<TNode<Context>>,
                    usize,
                    usize,
                    *const function<*const __policy_storage, *mut TNode<Smi>>,
                    bool,
                ) -> TNode<Object>,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(self, state, bytecode, scale);
        // ExpSmi <imm>
        //
        // Exponentiate accumulator (base) with immediate value <imm> (exponent).
    }
}

impl rt::Destroy for ExpSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpSmiAssembler) { ExpSmiAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBitwiseBinaryOpAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(InterpreterBitwiseBinaryOpAssembler, base: InterpreterAssembler);

impl InterpreterBitwiseBinaryOpAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, operand_scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn bitwise_binary_op_with_embedded_feedback(&self, bitwise_op: Operation) {
        let left = self.load_register_at_operand_index(0);
        let right = self.get_accumulator();
        let context = self.get_context();
        let bytecode_array = self.bytecode_array_tagged_pointer();
        let feedback_offset = self.bytecode_operand_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_bitwise_binary_op_with_feedback(
                bitwise_op,
                left,
                right,
                t.p(),
                t_2,
                /* rhs_known_smi= */ false,
            )
        };
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn bitwise_binary_smi_op_with_embedded_feedback(&self, bitwise_op: Operation) {
        let left = self.get_accumulator();
        let right = self.bytecode_operand_imm_smi(0);
        let context = self.get_context();
        let bytecode_array = self.bytecode_array_tagged_pointer();
        let feedback_offset = self.bytecode_operand_offset(EMBEDDED_FEEDBACK_OPERAND_INDEX);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            let a = TNode::<Object>::from_t_node_smi(right);
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_bitwise_binary_op_with_feedback(
                bitwise_op,
                left,
                a,
                t.p(),
                t_2,
                /* rhs_known_smi= */ true,
            )
        };
        self.set_accumulator(result);
        self.dispatch();
    }
}

/// BitwiseOr <src>
///
/// BitwiseOr register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

rt::derives!(BitwiseOrAssembler, base: InterpreterBitwiseBinaryOpAssembler);

impl BitwiseOrAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // BitwiseOr <src>
        //
        // BitwiseOr register <src> to accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseOr, scale));
        state.set_initial_debug_information(
            c"BitwiseOr".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1228,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.bitwise_binary_op_with_embedded_feedback(Operation::BitwiseOr); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBitwiseBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(self, state, bytecode, scale);
        // BitwiseOr <src>
        //
        // BitwiseOr register <src> to accumulator.
    }
}

impl rt::Destroy for BitwiseOrAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrAssembler) { BitwiseOrAssembler::destroy(&*this) }
}

/// BitwiseXor <src>
///
/// BitwiseXor register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

rt::derives!(BitwiseXorAssembler, base: InterpreterBitwiseBinaryOpAssembler);

impl BitwiseXorAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // BitwiseXor <src>
        //
        // BitwiseXor register <src> to accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseXor, scale));
        state.set_initial_debug_information(
            c"BitwiseXor".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1235,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.bitwise_binary_op_with_embedded_feedback(Operation::BitwiseXor); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBitwiseBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(self, state, bytecode, scale);
        // BitwiseXor <src>
        //
        // BitwiseXor register <src> to accumulator.
    }
}

impl rt::Destroy for BitwiseXorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorAssembler) { BitwiseXorAssembler::destroy(&*this) }
}

/// BitwiseAnd <src>
///
/// BitwiseAnd register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

rt::derives!(BitwiseAndAssembler, base: InterpreterBitwiseBinaryOpAssembler);

impl BitwiseAndAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // BitwiseAnd <src>
        //
        // BitwiseAnd register <src> to accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseAnd, scale));
        state.set_initial_debug_information(
            c"BitwiseAnd".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1242,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.bitwise_binary_op_with_embedded_feedback(Operation::BitwiseAnd); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBitwiseBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(self, state, bytecode, scale);
        // BitwiseAnd <src>
        //
        // BitwiseAnd register <src> to accumulator.
    }
}

impl rt::Destroy for BitwiseAndAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndAssembler) { BitwiseAndAssembler::destroy(&*this) }
}

/// ShiftLeft <src>
///
/// Left shifts register <src> by the count specified in the accumulator.
/// Register <src> is converted to an int32 and the accumulator to uint32
/// before the operation. 5 lsb bits from the accumulator are used as count
/// i.e. <src> << (accumulator & 0x1F).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

rt::derives!(ShiftLeftAssembler, base: InterpreterBitwiseBinaryOpAssembler);

impl ShiftLeftAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ShiftLeft <src>
        //
        // Left shifts register <src> by the count specified in the accumulator.
        // Register <src> is converted to an int32 and the accumulator to uint32
        // before the operation. 5 lsb bits from the accumulator are used as count
        // i.e. <src> << (accumulator & 0x1F).
        rt::object!(assembler = Self::construct(state, Bytecode::ShiftLeft, scale));
        state.set_initial_debug_information(
            c"ShiftLeft".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1252,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.bitwise_binary_op_with_embedded_feedback(Operation::ShiftLeft); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBitwiseBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(self, state, bytecode, scale);
        // ShiftLeft <src>
        //
        // Left shifts register <src> by the count specified in the accumulator.
        // Register <src> is converted to an int32 and the accumulator to uint32
        // before the operation. 5 lsb bits from the accumulator are used as count
        // i.e. <src> << (accumulator & 0x1F).
    }
}

impl rt::Destroy for ShiftLeftAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftAssembler) { ShiftLeftAssembler::destroy(&*this) }
}

/// ShiftRight <src>
///
/// Right shifts register <src> by the count specified in the accumulator.
/// Result is sign extended. Register <src> is converted to an int32 and the
/// accumulator to uint32 before the operation. 5 lsb bits from the accumulator
/// are used as count i.e. <src> >> (accumulator & 0x1F).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

rt::derives!(ShiftRightAssembler, base: InterpreterBitwiseBinaryOpAssembler);

impl ShiftRightAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ShiftRight <src>
        //
        // Right shifts register <src> by the count specified in the accumulator.
        // Result is sign extended. Register <src> is converted to an int32 and the
        // accumulator to uint32 before the operation. 5 lsb bits from the accumulator
        // are used as count i.e. <src> >> (accumulator & 0x1F).
        rt::object!(assembler = Self::construct(state, Bytecode::ShiftRight, scale));
        state.set_initial_debug_information(
            c"ShiftRight".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1262,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.bitwise_binary_op_with_embedded_feedback(Operation::ShiftRight); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBitwiseBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(self, state, bytecode, scale);
        // ShiftRight <src>
        //
        // Right shifts register <src> by the count specified in the accumulator.
        // Result is sign extended. Register <src> is converted to an int32 and the
        // accumulator to uint32 before the operation. 5 lsb bits from the accumulator
        // are used as count i.e. <src> >> (accumulator & 0x1F).
    }
}

impl rt::Destroy for ShiftRightAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightAssembler) { ShiftRightAssembler::destroy(&*this) }
}

/// ShiftRightLogical <src>
///
/// Right Shifts register <src> by the count specified in the accumulator.
/// Result is zero-filled. The accumulator and register <src> are converted to
/// uint32 before the operation 5 lsb bits from the accumulator are used as
/// count i.e. <src> << (accumulator & 0x1F).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

rt::derives!(ShiftRightLogicalAssembler, base: InterpreterBitwiseBinaryOpAssembler);

impl ShiftRightLogicalAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ShiftRightLogical <src>
        //
        // Right Shifts register <src> by the count specified in the accumulator.
        // Result is zero-filled. The accumulator and register <src> are converted to
        // uint32 before the operation 5 lsb bits from the accumulator are used as
        // count i.e. <src> << (accumulator & 0x1F).
        rt::object!(assembler = Self::construct(state, Bytecode::ShiftRightLogical, scale));
        state.set_initial_debug_information(
            c"ShiftRightLogical".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1272,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.bitwise_binary_op_with_embedded_feedback(Operation::ShiftRightLogical); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBitwiseBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(self, state, bytecode, scale);
        // ShiftRightLogical <src>
        //
        // Right Shifts register <src> by the count specified in the accumulator.
        // Result is zero-filled. The accumulator and register <src> are converted to
        // uint32 before the operation 5 lsb bits from the accumulator are used as
        // count i.e. <src> << (accumulator & 0x1F).
    }
}

impl rt::Destroy for ShiftRightLogicalAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalAssembler) { ShiftRightLogicalAssembler::destroy(&*this) }
}

/// BitwiseOrSmi <imm>
///
/// BitwiseOrSmi accumulator with <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

rt::derives!(BitwiseOrSmiAssembler, base: InterpreterBitwiseBinaryOpAssembler);

impl BitwiseOrSmiAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // BitwiseOrSmi <imm>
        //
        // BitwiseOrSmi accumulator with <imm>.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseOrSmi, scale));
        state.set_initial_debug_information(
            c"BitwiseOrSmi".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1279,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.bitwise_binary_smi_op_with_embedded_feedback(Operation::BitwiseOr); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBitwiseBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(self, state, bytecode, scale);
        // BitwiseOrSmi <imm>
        //
        // BitwiseOrSmi accumulator with <imm>.
    }
}

impl rt::Destroy for BitwiseOrSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrSmiAssembler) { BitwiseOrSmiAssembler::destroy(&*this) }
}

/// BitwiseXorSmi <imm>
///
/// BitwiseXorSmi accumulator with <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

rt::derives!(BitwiseXorSmiAssembler, base: InterpreterBitwiseBinaryOpAssembler);

impl BitwiseXorSmiAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // BitwiseXorSmi <imm>
        //
        // BitwiseXorSmi accumulator with <imm>.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseXorSmi, scale));
        state.set_initial_debug_information(
            c"BitwiseXorSmi".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1286,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.bitwise_binary_smi_op_with_embedded_feedback(Operation::BitwiseXor); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBitwiseBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(self, state, bytecode, scale);
        // BitwiseXorSmi <imm>
        //
        // BitwiseXorSmi accumulator with <imm>.
    }
}

impl rt::Destroy for BitwiseXorSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorSmiAssembler) { BitwiseXorSmiAssembler::destroy(&*this) }
}

/// BitwiseAndSmi <imm>
///
/// BitwiseAndSmi accumulator with <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

rt::derives!(BitwiseAndSmiAssembler, base: InterpreterBitwiseBinaryOpAssembler);

impl BitwiseAndSmiAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // BitwiseAndSmi <imm>
        //
        // BitwiseAndSmi accumulator with <imm>.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseAndSmi, scale));
        state.set_initial_debug_information(
            c"BitwiseAndSmi".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1293,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.bitwise_binary_smi_op_with_embedded_feedback(Operation::BitwiseAnd); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBitwiseBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(self, state, bytecode, scale);
        // BitwiseAndSmi <imm>
        //
        // BitwiseAndSmi accumulator with <imm>.
    }
}

impl rt::Destroy for BitwiseAndSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndSmiAssembler) { BitwiseAndSmiAssembler::destroy(&*this) }
}

/// BitwiseNot <feedback_index>
///
/// Perform bitwise-not on the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(BitwiseNotAssembler, base: InterpreterAssembler);

impl BitwiseNotAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // BitwiseNot <feedback_index>
        //
        // Perform bitwise-not on the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseNot, scale));
        state.set_initial_debug_information(
            c"BitwiseNot".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1302,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        let context = self.get_context();
        let bytecode_array = self.bytecode_array_tagged_pointer();
        let feedback_offset = self.bytecode_operand_offset(UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX);
        rt::object!(unary_op_asm = UnaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t = unary_op_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            unary_op_asm.generate_bitwise_not_with_feedback(context, value, t)
        };
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // BitwiseNot <feedback_index>
        //
        // Perform bitwise-not on the accumulator.
    }
}

impl rt::Destroy for BitwiseNotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotAssembler) { BitwiseNotAssembler::destroy(&*this) }
}

/// ShiftLeftSmi <imm>
///
/// Left shifts accumulator by the count specified in <imm>.
/// The accumulator is converted to an int32 before the operation. The 5
/// lsb bits from <imm> are used as count i.e. <src> << (<imm> & 0x1F).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

rt::derives!(ShiftLeftSmiAssembler, base: InterpreterBitwiseBinaryOpAssembler);

impl ShiftLeftSmiAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ShiftLeftSmi <imm>
        //
        // Left shifts accumulator by the count specified in <imm>.
        // The accumulator is converted to an int32 before the operation. The 5
        // lsb bits from <imm> are used as count i.e. <src> << (<imm> & 0x1F).
        rt::object!(assembler = Self::construct(state, Bytecode::ShiftLeftSmi, scale));
        state.set_initial_debug_information(
            c"ShiftLeftSmi".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1326,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.bitwise_binary_smi_op_with_embedded_feedback(Operation::ShiftLeft); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBitwiseBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(self, state, bytecode, scale);
        // ShiftLeftSmi <imm>
        //
        // Left shifts accumulator by the count specified in <imm>.
        // The accumulator is converted to an int32 before the operation. The 5
        // lsb bits from <imm> are used as count i.e. <src> << (<imm> & 0x1F).
    }
}

impl rt::Destroy for ShiftLeftSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftSmiAssembler) { ShiftLeftSmiAssembler::destroy(&*this) }
}

/// ShiftRightSmi <imm>
///
/// Right shifts accumulator by the count specified in <imm>. Result is sign
/// extended. The accumulator is converted to an int32 before the operation. The
/// 5 lsb bits from <imm> are used as count i.e. <src> >> (<imm> & 0x1F).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

rt::derives!(ShiftRightSmiAssembler, base: InterpreterBitwiseBinaryOpAssembler);

impl ShiftRightSmiAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ShiftRightSmi <imm>
        //
        // Right shifts accumulator by the count specified in <imm>. Result is sign
        // extended. The accumulator is converted to an int32 before the operation. The
        // 5 lsb bits from <imm> are used as count i.e. <src> >> (<imm> & 0x1F).
        rt::object!(assembler = Self::construct(state, Bytecode::ShiftRightSmi, scale));
        state.set_initial_debug_information(
            c"ShiftRightSmi".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1335,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.bitwise_binary_smi_op_with_embedded_feedback(Operation::ShiftRight); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBitwiseBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(self, state, bytecode, scale);
        // ShiftRightSmi <imm>
        //
        // Right shifts accumulator by the count specified in <imm>. Result is sign
        // extended. The accumulator is converted to an int32 before the operation. The
        // 5 lsb bits from <imm> are used as count i.e. <src> >> (<imm> & 0x1F).
    }
}

impl rt::Destroy for ShiftRightSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightSmiAssembler) { ShiftRightSmiAssembler::destroy(&*this) }
}

/// ShiftRightLogicalSmi <imm>
///
/// Right shifts accumulator by the count specified in <imm>. Result is zero
/// extended. The accumulator is converted to an int32 before the operation. The
/// 5 lsb bits from <imm> are used as count i.e. <src> >>> (<imm> & 0x1F).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

rt::derives!(ShiftRightLogicalSmiAssembler, base: InterpreterBitwiseBinaryOpAssembler);

impl ShiftRightLogicalSmiAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ShiftRightLogicalSmi <imm>
        //
        // Right shifts accumulator by the count specified in <imm>. Result is zero
        // extended. The accumulator is converted to an int32 before the operation. The
        // 5 lsb bits from <imm> are used as count i.e. <src> >>> (<imm> & 0x1F).
        rt::object!(assembler = Self::construct(state, Bytecode::ShiftRightLogicalSmi, scale));
        state.set_initial_debug_information(
            c"ShiftRightLogicalSmi".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1344,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.bitwise_binary_smi_op_with_embedded_feedback(Operation::ShiftRightLogical);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterBitwiseBinaryOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(self, state, bytecode, scale);
        // ShiftRightLogicalSmi <imm>
        //
        // Right shifts accumulator by the count specified in <imm>. Result is zero
        // extended. The accumulator is converted to an int32 before the operation. The
        // 5 lsb bits from <imm> are used as count i.e. <src> >>> (<imm> & 0x1F).
    }
}

impl rt::Destroy for ShiftRightLogicalSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalSmiAssembler) { ShiftRightLogicalSmiAssembler::destroy(&*this) }
}

/// Negate <feedback_index>
///
/// Perform arithmetic negation on the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(NegateAssembler, base: InterpreterAssembler);

impl NegateAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Negate <feedback_index>
        //
        // Perform arithmetic negation on the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Negate, scale));
        state.set_initial_debug_information(c"Negate".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1351);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        let context = self.get_context();
        let bytecode_array = self.bytecode_array_tagged_pointer();
        let feedback_offset = self.bytecode_operand_offset(UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX);
        rt::object!(unary_op_asm = UnaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t = unary_op_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            unary_op_asm.generate_negate_with_feedback(context, value, t)
        };
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Negate <feedback_index>
        //
        // Perform arithmetic negation on the accumulator.
    }
}

impl rt::Destroy for NegateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateAssembler) { NegateAssembler::destroy(&*this) }
}

/// ToName <dst>
///
/// Convert the object referenced by the accumulator to a name.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNameAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ToNameAssembler, base: InterpreterAssembler);

impl ToNameAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ToName <dst>
        //
        // Convert the object referenced by the accumulator to a name.
        rt::object!(assembler = Self::construct(state, Bytecode::ToName, scale));
        state.set_initial_debug_information(c"ToName".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1371);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.get_accumulator();
        let context = self.get_context();
        let result =
            self.call_builtin_with_arg::<Object, Object>(builtin::ToName, TNode::from_t_node_context(context), object);
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ToName <dst>
        //
        // Convert the object referenced by the accumulator to a name.
    }
}

impl rt::Destroy for ToNameAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNameAssembler) { ToNameAssembler::destroy(&*this) }
}

/// ToNumber <slot>
///
/// Convert the object referenced by the accumulator to a number.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ToNumberAssembler, base: InterpreterAssembler);

impl ToNumberAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ToNumber <slot>
        //
        // Convert the object referenced by the accumulator to a number.
        rt::object!(assembler = Self::construct(state, Bytecode::ToNumber, scale));
        state.set_initial_debug_information(
            c"ToNumber".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1382,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.to_number_or_numeric(ObjectConversion::ToNumber); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ToNumber <slot>
        //
        // Convert the object referenced by the accumulator to a number.
    }
}

impl rt::Destroy for ToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumberAssembler) { ToNumberAssembler::destroy(&*this) }
}

/// ToNumeric <slot>
///
/// Convert the object referenced by the accumulator to a numeric.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumericAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ToNumericAssembler, base: InterpreterAssembler);

impl ToNumericAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ToNumeric <slot>
        //
        // Convert the object referenced by the accumulator to a numeric.
        rt::object!(assembler = Self::construct(state, Bytecode::ToNumeric, scale));
        state.set_initial_debug_information(
            c"ToNumeric".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1389,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.to_number_or_numeric(ObjectConversion::ToNumeric); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ToNumeric <slot>
        //
        // Convert the object referenced by the accumulator to a numeric.
    }
}

impl rt::Destroy for ToNumericAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumericAssembler) { ToNumericAssembler::destroy(&*this) }
}

/// ToObject <dst>
///
/// Convert the object referenced by the accumulator to a JSReceiver.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToObjectAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ToObjectAssembler, base: InterpreterAssembler);

impl ToObjectAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ToObject <dst>
        //
        // Convert the object referenced by the accumulator to a JSReceiver.
        rt::object!(assembler = Self::construct(state, Bytecode::ToObject, scale));
        state.set_initial_debug_information(
            c"ToObject".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1396,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        let context = self.get_context();
        let result = self.call_builtin_with_arg::<Object, Object>(
            builtin::ToObject,
            TNode::from_t_node_context(context),
            accumulator,
        );
        self.store_register_at_operand_index(result, 0);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ToObject <dst>
        //
        // Convert the object referenced by the accumulator to a JSReceiver.
    }
}

impl rt::Destroy for ToObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToObjectAssembler) { ToObjectAssembler::destroy(&*this) }
}

/// ToString
///
/// Convert the accumulator to a String.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ToStringAssembler, base: InterpreterAssembler);

impl ToStringAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ToString
        //
        // Convert the accumulator to a String.
        rt::object!(assembler = Self::construct(state, Bytecode::ToString, scale));
        state.set_initial_debug_information(
            c"ToString".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1407,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        self.set_accumulator(TNode::from_t_node_string(
            self.to_string_inline(self.get_context(), self.get_accumulator()),
        ));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ToString
        //
        // Convert the accumulator to a String.
    }
}

impl rt::Destroy for ToStringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToStringAssembler) { ToStringAssembler::destroy(&*this) }
}

/// ToString
///
/// Convert the accumulator to a String.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ToBooleanAssembler, base: InterpreterAssembler);

impl ToBooleanAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ToString
        //
        // Convert the accumulator to a String.
        rt::object!(assembler = Self::construct(state, Bytecode::ToBoolean, scale));
        state.set_initial_debug_information(
            c"ToBoolean".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1415,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        rt::object!(
            TypedCodeAssemblerVariable<Boolean>,
            result = TypedCodeAssemblerVariable::<Boolean>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 }>(
                self.p().cast()
            )
        );
        rt::object!(if_true = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_false = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(end = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_if_to_boolean_is_true(value, if_true, if_false);
        self.bind(if_true);
        result.assign(TNode::<Boolean>::from_t_node_true_read_only(self.true_constant()));
        self.goto(end);
        self.bind(if_false);
        result.assign(TNode::<Boolean>::from_t_node_false_read_only(self.false_constant()));
        self.goto(end);
        self.bind(end);
        self.set_accumulator(TNode::from_t_node_boolean(result.value()));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ToString
        //
        // Convert the accumulator to a String.
    }
}

impl rt::Destroy for ToBooleanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBooleanAssembler) { ToBooleanAssembler::destroy(&*this) }
}

/// Inc <feedback_index>
///
/// Increments value in the accumulator by one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(IncAssembler, base: InterpreterAssembler);

impl IncAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Inc <feedback_index>
        //
        // Increments value in the accumulator by one.
        rt::object!(assembler = Self::construct(state, Bytecode::Inc, scale));
        state.set_initial_debug_information(c"Inc".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1438);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        let context = self.get_context();
        let bytecode_array = self.bytecode_array_tagged_pointer();
        let feedback_offset = self.bytecode_operand_offset(UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX);
        rt::object!(unary_op_asm = UnaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t = unary_op_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            unary_op_asm.generate_increment_with_feedback(context, value, t)
        };
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Inc <feedback_index>
        //
        // Increments value in the accumulator by one.
    }
}

impl rt::Destroy for IncAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncAssembler) { IncAssembler::destroy(&*this) }
}

/// Dec <feedback_index>
///
/// Decrements value in the accumulator by one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DecAssembler, base: InterpreterAssembler);

impl DecAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Dec <feedback_index>
        //
        // Decrements value in the accumulator by one.
        rt::object!(assembler = Self::construct(state, Bytecode::Dec, scale));
        state.set_initial_debug_information(c"Dec".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1458);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        let context = self.get_context();
        let bytecode_array = self.bytecode_array_tagged_pointer();
        let feedback_offset = self.bytecode_operand_offset(UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX);
        rt::object!(unary_op_asm = UnaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t = unary_op_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            unary_op_asm.generate_decrement_with_feedback(context, value, t)
        };
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Dec <feedback_index>
        //
        // Decrements value in the accumulator by one.
    }
}

impl rt::Destroy for DecAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecAssembler) { DecAssembler::destroy(&*this) }
}

/// ToBooleanLogicalNot
///
/// Perform logical-not on the accumulator, first casting the
/// accumulator to a boolean value if required.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanLogicalNotAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ToBooleanLogicalNotAssembler, base: InterpreterAssembler);

impl ToBooleanLogicalNotAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ToBooleanLogicalNot
        //
        // Perform logical-not on the accumulator, first casting the
        // accumulator to a boolean value if required.
        rt::object!(assembler = Self::construct(state, Bytecode::ToBooleanLogicalNot, scale));
        state.set_initial_debug_information(
            c"ToBooleanLogicalNot".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1479,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        rt::object!(
            TypedCodeAssemblerVariable<Boolean>,
            result = TypedCodeAssemblerVariable::<Boolean>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 }>(
                self.p().cast()
            )
        );
        rt::object!(if_true = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_false = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(end = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_if_to_boolean_is_true(value, if_true, if_false);
        self.bind(if_true);
        result.assign(TNode::<Boolean>::from_t_node_false_read_only(self.false_constant()));
        self.goto(end);
        self.bind(if_false);
        result.assign(TNode::<Boolean>::from_t_node_true_read_only(self.true_constant()));
        self.goto(end);
        self.bind(end);
        self.set_accumulator(TNode::from_t_node_boolean(result.value()));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ToBooleanLogicalNot
        //
        // Perform logical-not on the accumulator, first casting the
        // accumulator to a boolean value if required.
    }
}

impl rt::Destroy for ToBooleanLogicalNotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBooleanLogicalNotAssembler) { ToBooleanLogicalNotAssembler::destroy(&*this) }
}

/// LogicalNot
///
/// Perform logical-not on the accumulator, which must already be a boolean
/// value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalNotAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(LogicalNotAssembler, base: InterpreterAssembler);

impl LogicalNotAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // LogicalNot
        //
        // Perform logical-not on the accumulator, which must already be a boolean
        // value.
        rt::object!(assembler = Self::construct(state, Bytecode::LogicalNot, scale));
        state.set_initial_debug_information(
            c"LogicalNot".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1503,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        rt::object!(
            TypedCodeAssemblerVariable<Boolean>,
            result = TypedCodeAssemblerVariable::<Boolean>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 }>(
                self.p().cast()
            )
        );
        rt::object!(if_true = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_false = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(end = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        let true_value = TNode::from_t_node_read_only(self.true_constant());
        let false_value = TNode::from_t_node_read_only(self.false_constant());
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(value),
                TNode::from_t_node_true(true_value),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_148_VALUE.p() }),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        self.bind(if_true);
        result.assign(TNode::<Boolean>::from_t_node_false(false_value));
        self.goto(end);
        self.bind(if_false);
        result.assign(TNode::<Boolean>::from_t_node_true(true_value));
        self.goto(end);
        self.bind(end);
        self.set_accumulator(TNode::from_t_node_boolean(result.value()));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // LogicalNot
        //
        // Perform logical-not on the accumulator, which must already be a boolean
        // value.
    }
}

impl rt::Destroy for LogicalNotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogicalNotAssembler) { LogicalNotAssembler::destroy(&*this) }
}

/// type_of
///
/// Load the accumulator with the string representating type of the
/// object in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeOfAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(TypeOfAssembler, base: InterpreterAssembler);

impl TypeOfAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // type_of
        //
        // Load the accumulator with the string representating type of the
        // object in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TypeOf, scale));
        state.set_initial_debug_information(c"TypeOf".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1530);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        let slot_id = self.bytecode_operand_feedback_slot(0);
        let maybe_feedback_vector = self.load_feedback_vector();
        let result = self.typeof_(
            value,
            optional_3::from_value_2(slot_id),
            optional_3::from_value_3::<_, Union<FeedbackVector, Undefined>>(maybe_feedback_vector),
        );
        self.set_accumulator(TNode::from_t_node_string(result));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // type_of
        //
        // Load the accumulator with the string representating type of the
        // object in the accumulator.
    }
}

impl rt::Destroy for TypeOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeOfAssembler) { TypeOfAssembler::destroy(&*this) }
}

/// DeletePropertyStrict
///
/// Delete the property specified in the accumulator from the object
/// referenced by the register operand following strict mode semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeletePropertyStrictAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DeletePropertyStrictAssembler, base: InterpreterAssembler);

impl DeletePropertyStrictAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // DeletePropertyStrict
        //
        // Delete the property specified in the accumulator from the object
        // referenced by the register operand following strict mode semantics.
        rt::object!(assembler = Self::construct(state, Bytecode::DeletePropertyStrict, scale));
        state.set_initial_debug_information(
            c"DeletePropertyStrict".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1544,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.load_register_at_operand_index(0);
        let key = self.get_accumulator();
        let context = self.get_context();
        let result = self.call_builtin_with_3_args::<Object, Object, Object, Smi>(
            builtin::DeleteProperty,
            TNode::from_t_node_context(context),
            object,
            key,
            self.smi_constant_smi(Smi::from_enum_language_mode(LanguageMode::Strict)),
        );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // DeletePropertyStrict
        //
        // Delete the property specified in the accumulator from the object
        // referenced by the register operand following strict mode semantics.
    }
}

impl rt::Destroy for DeletePropertyStrictAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeletePropertyStrictAssembler) { DeletePropertyStrictAssembler::destroy(&*this) }
}

/// DeletePropertySloppy
///
/// Delete the property specified in the accumulator from the object
/// referenced by the register operand following sloppy mode semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeletePropertySloppyAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DeletePropertySloppyAssembler, base: InterpreterAssembler);

impl DeletePropertySloppyAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // DeletePropertySloppy
        //
        // Delete the property specified in the accumulator from the object
        // referenced by the register operand following sloppy mode semantics.
        rt::object!(assembler = Self::construct(state, Bytecode::DeletePropertySloppy, scale));
        state.set_initial_debug_information(
            c"DeletePropertySloppy".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1559,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.load_register_at_operand_index(0);
        let key = self.get_accumulator();
        let context = self.get_context();
        let result = self.call_builtin_with_3_args::<Object, Object, Object, Smi>(
            builtin::DeleteProperty,
            TNode::from_t_node_context(context),
            object,
            key,
            self.smi_constant_smi(Smi::from_enum_language_mode(LanguageMode::Sloppy)),
        );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // DeletePropertySloppy
        //
        // Delete the property specified in the accumulator from the object
        // referenced by the register operand following sloppy mode semantics.
    }
}

impl rt::Destroy for DeletePropertySloppyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeletePropertySloppyAssembler) { DeletePropertySloppyAssembler::destroy(&*this) }
}

/// get_super_constructor
///
/// Get the super constructor from the object referenced by the accumulator.
/// The result is stored in register |reg|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetSuperConstructorAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(GetSuperConstructorAssembler, base: InterpreterAssembler);

impl GetSuperConstructorAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // get_super_constructor
        //
        // Get the super constructor from the object referenced by the accumulator.
        // The result is stored in register |reg|.
        rt::object!(assembler = Self::construct(state, Bytecode::GetSuperConstructor, scale));
        state.set_initial_debug_information(
            c"GetSuperConstructor".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1574,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let active_function = cast!(self, self.get_accumulator(), Object, JSFunction);
        let result = TNode::<Object>::from_t_node_heap_object(self.get_super_constructor(active_function));
        self.store_register_at_operand_index(result, 0);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // get_super_constructor
        //
        // Get the super constructor from the object referenced by the accumulator.
        // The result is stored in register |reg|.
    }
}

impl rt::Destroy for GetSuperConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetSuperConstructorAssembler) { GetSuperConstructorAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterJSCallAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(InterpreterJSCallAssembler, base: InterpreterAssembler);

impl InterpreterJSCallAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, operand_scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, operand_scale);
    }

    /// Generates code to perform a JS call that collects type feedback.
    #[inline]
    pub unsafe fn js_call(&self, receiver_mode: ConvertReceiverMode) {
        let function = cast!(self, self.load_register_at_operand_index(0), Object, JSAny);
        let args = self.get_register_list_at_operand_index(1);
        let context = self.get_context();
        // Collect the {function} feedback.
        rt::scoped!(
            function_3<TNode<JSAny>>,
            receiver = rt::function!(move || if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
                TNode::<JSAny>::from_t_node_undefined_read_only(self.undefined_constant())
            } else {
                cast!(self, self.load_register_at_operand_index(1), Object, JSAny)
            })
        );
        let slot_id = self.bytecode_operand_feedback_slot(3);
        let maybe_feedback_vector = self.load_feedback_vector();
        self.base_torque_generated_exported_macros_assembler.CollectCallFeedback(
            function,
            Ptr::to(&mut rt::scoped(function_3::new_copy(receiver.p())).0),
            context,
            maybe_feedback_vector,
            slot_id,
        );
        // Call the function and dispatch to the next handler.
        self.call_js_and_dispatch(function, context, args.p(), receiver_mode);
    }

    /// Generates code to perform a JS call with a known number of arguments that
    /// collects type feedback.
    #[inline]
    pub unsafe fn js_call_n(&self, arg_count: i32, receiver_mode: ConvertReceiverMode) {
        // Indices and counts of operands on the bytecode.
        let first_argument_operand_index: i32 = 1;
        let receiver_operand_count: i32 =
            if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) { 0 } else { 1 };
        let receiver_and_arg_operand_count = receiver_operand_count.wrapping_add(arg_count);
        let function = cast!(self, self.load_register_at_operand_index(0), Object, JSAny);
        let context = self.get_context();
        // Collect the {function} feedback.
        rt::scoped!(
            function_3<TNode<JSAny>>,
            receiver = rt::function!(move || if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
                TNode::<JSAny>::from_t_node_undefined_read_only(self.undefined_constant())
            } else {
                cast!(self, self.load_register_at_operand_index(1), Object, JSAny)
            })
        );
        let slot_operand_index = first_argument_operand_index.wrapping_add(receiver_and_arg_operand_count);
        let slot_id = self.bytecode_operand_feedback_slot(slot_operand_index);
        let maybe_feedback_vector = self.load_feedback_vector();
        self.base_torque_generated_exported_macros_assembler.CollectCallFeedback(
            function,
            Ptr::to(&mut rt::scoped(function_3::new_copy(receiver.p())).0),
            context,
            maybe_feedback_vector,
            slot_id,
        );
        match receiver_and_arg_operand_count {
            0 => {
                self.call_js_and_dispatch_word32_t(
                    function,
                    context,
                    TNode::from_t_node_int32_t(self.int32_constant(arg_count)),
                    receiver_mode,
                );
            }
            1 => {
                self.call_js_and_dispatch_word32_t_with_arg(
                    function,
                    context,
                    TNode::from_t_node_int32_t(self.int32_constant(arg_count)),
                    receiver_mode,
                    self.load_register_at_operand_index(first_argument_operand_index),
                );
            }
            2 => {
                self.call_js_and_dispatch_word32_t_with_2_args(
                    function,
                    context,
                    TNode::from_t_node_int32_t(self.int32_constant(arg_count)),
                    receiver_mode,
                    self.load_register_at_operand_index(first_argument_operand_index),
                    self.load_register_at_operand_index(first_argument_operand_index + 1),
                );
            }
            3 => {
                self.call_js_and_dispatch_word32_t_with_3_args(
                    function,
                    context,
                    TNode::from_t_node_int32_t(self.int32_constant(arg_count)),
                    receiver_mode,
                    self.load_register_at_operand_index(first_argument_operand_index),
                    self.load_register_at_operand_index(first_argument_operand_index + 1),
                    self.load_register_at_operand_index(first_argument_operand_index + 2),
                );
            }
            _ => {
                unreachable!();
            }
        }
    }
}

/// Call <callable> <receiver> <arg_count> <feedback_slot_id>
///
/// Call a JSfunction or Callable in |callable| with the |receiver| and
/// |arg_count| arguments in subsequent registers. Collect type feedback
/// into |feedback_slot_id|
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallAnyReceiverAssembler {
    pub base: InterpreterJSCallAssembler,
}

rt::derives!(CallAnyReceiverAssembler, base: InterpreterJSCallAssembler);

impl CallAnyReceiverAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Call <callable> <receiver> <arg_count> <feedback_slot_id>
        //
        // Call a JSfunction or Callable in |callable| with the |receiver| and
        // |arg_count| arguments in subsequent registers. Collect type feedback
        // into |feedback_slot_id|
        rt::object!(assembler = Self::construct(state, Bytecode::CallAnyReceiver, scale));
        state.set_initial_debug_information(
            c"CallAnyReceiver".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1673,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.js_call(ConvertReceiverMode::Any); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterJSCallAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(self, state, bytecode, scale);
        // Call <callable> <receiver> <arg_count> <feedback_slot_id>
        //
        // Call a JSfunction or Callable in |callable| with the |receiver| and
        // |arg_count| arguments in subsequent registers. Collect type feedback
        // into |feedback_slot_id|
    }
}

impl rt::Destroy for CallAnyReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallAnyReceiverAssembler) { CallAnyReceiverAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallPropertyAssembler {
    pub base: InterpreterJSCallAssembler,
}

rt::derives!(CallPropertyAssembler, base: InterpreterJSCallAssembler);

impl CallPropertyAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallProperty, scale));
        state.set_initial_debug_information(
            c"CallProperty".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1677,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.js_call(ConvertReceiverMode::NotNullOrUndefined); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterJSCallAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(self, state, bytecode, scale);
    }
}

impl rt::Destroy for CallPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallPropertyAssembler) { CallPropertyAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProperty0Assembler {
    pub base: InterpreterJSCallAssembler,
}

rt::derives!(CallProperty0Assembler, base: InterpreterJSCallAssembler);

impl CallProperty0Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallProperty0, scale));
        state.set_initial_debug_information(
            c"CallProperty0".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1681,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.js_call_n(0, ConvertReceiverMode::NotNullOrUndefined); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterJSCallAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(self, state, bytecode, scale);
    }
}

impl rt::Destroy for CallProperty0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProperty0Assembler) { CallProperty0Assembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProperty1Assembler {
    pub base: InterpreterJSCallAssembler,
}

rt::derives!(CallProperty1Assembler, base: InterpreterJSCallAssembler);

impl CallProperty1Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallProperty1, scale));
        state.set_initial_debug_information(
            c"CallProperty1".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1685,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.js_call_n(1, ConvertReceiverMode::NotNullOrUndefined); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterJSCallAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(self, state, bytecode, scale);
    }
}

impl rt::Destroy for CallProperty1Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProperty1Assembler) { CallProperty1Assembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProperty2Assembler {
    pub base: InterpreterJSCallAssembler,
}

rt::derives!(CallProperty2Assembler, base: InterpreterJSCallAssembler);

impl CallProperty2Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallProperty2, scale));
        state.set_initial_debug_information(
            c"CallProperty2".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1689,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.js_call_n(2, ConvertReceiverMode::NotNullOrUndefined); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterJSCallAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(self, state, bytecode, scale);
    }
}

impl rt::Destroy for CallProperty2Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProperty2Assembler) { CallProperty2Assembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallUndefinedReceiverAssembler {
    pub base: InterpreterJSCallAssembler,
}

rt::derives!(CallUndefinedReceiverAssembler, base: InterpreterJSCallAssembler);

impl CallUndefinedReceiverAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallUndefinedReceiver, scale));
        state.set_initial_debug_information(
            c"CallUndefinedReceiver".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1693,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.js_call(ConvertReceiverMode::NullOrUndefined); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterJSCallAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(self, state, bytecode, scale);
    }
}

impl rt::Destroy for CallUndefinedReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallUndefinedReceiverAssembler) { CallUndefinedReceiverAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallUndefinedReceiver0Assembler {
    pub base: InterpreterJSCallAssembler,
}

rt::derives!(CallUndefinedReceiver0Assembler, base: InterpreterJSCallAssembler);

impl CallUndefinedReceiver0Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallUndefinedReceiver0, scale));
        state.set_initial_debug_information(
            c"CallUndefinedReceiver0".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1697,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.js_call_n(0, ConvertReceiverMode::NullOrUndefined); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterJSCallAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(self, state, bytecode, scale);
    }
}

impl rt::Destroy for CallUndefinedReceiver0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallUndefinedReceiver0Assembler) { CallUndefinedReceiver0Assembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallUndefinedReceiver1Assembler {
    pub base: InterpreterJSCallAssembler,
}

rt::derives!(CallUndefinedReceiver1Assembler, base: InterpreterJSCallAssembler);

impl CallUndefinedReceiver1Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallUndefinedReceiver1, scale));
        state.set_initial_debug_information(
            c"CallUndefinedReceiver1".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1701,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.js_call_n(1, ConvertReceiverMode::NullOrUndefined); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterJSCallAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(self, state, bytecode, scale);
    }
}

impl rt::Destroy for CallUndefinedReceiver1Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallUndefinedReceiver1Assembler) { CallUndefinedReceiver1Assembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallUndefinedReceiver2Assembler {
    pub base: InterpreterJSCallAssembler,
}

rt::derives!(CallUndefinedReceiver2Assembler, base: InterpreterJSCallAssembler);

impl CallUndefinedReceiver2Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallUndefinedReceiver2, scale));
        state.set_initial_debug_information(
            c"CallUndefinedReceiver2".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1705,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.js_call_n(2, ConvertReceiverMode::NullOrUndefined); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterJSCallAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(self, state, bytecode, scale);
    }
}

impl rt::Destroy for CallUndefinedReceiver2Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallUndefinedReceiver2Assembler) { CallUndefinedReceiver2Assembler::destroy(&*this) }
}

/// CallRuntime <function_id> <first_arg> <arg_count>
///
/// Call the runtime function |function_id| with the first argument in
/// register |first_arg| and |arg_count| arguments in subsequent
/// registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CallRuntimeAssembler, base: InterpreterAssembler);

impl CallRuntimeAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // CallRuntime <function_id> <first_arg> <arg_count>
        //
        // Call the runtime function |function_id| with the first argument in
        // register |first_arg| and |arg_count| arguments in subsequent
        // registers.
        rt::object!(assembler = Self::construct(state, Bytecode::CallRuntime, scale));
        state.set_initial_debug_information(
            c"CallRuntime".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1714,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let function_id = self.bytecode_operand_runtime_id(0);
        let args = self.get_register_list_at_operand_index(1);
        let context = self.get_context();
        let result = self.call_runtime_n::<Object>(function_id, context, args.p(), 1);
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // CallRuntime <function_id> <first_arg> <arg_count>
        //
        // Call the runtime function |function_id| with the first argument in
        // register |first_arg| and |arg_count| arguments in subsequent
        // registers.
    }
}

impl rt::Destroy for CallRuntimeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallRuntimeAssembler) { CallRuntimeAssembler::destroy(&*this) }
}

/// invoke_intrinsic <function_id> <first_arg> <arg_count>
///
/// Implements the semantic equivalent of calling the runtime function
/// |function_id| with the first argument in |first_arg| and |arg_count|
/// arguments in subsequent registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeIntrinsicAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(InvokeIntrinsicAssembler, base: InterpreterAssembler);

impl InvokeIntrinsicAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // invoke_intrinsic <function_id> <first_arg> <arg_count>
        //
        // Implements the semantic equivalent of calling the runtime function
        // |function_id| with the first argument in |first_arg| and |arg_count|
        // arguments in subsequent registers.
        rt::object!(assembler = Self::construct(state, Bytecode::InvokeIntrinsic, scale));
        state.set_initial_debug_information(
            c"InvokeIntrinsic".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1728,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let function_id = self.bytecode_operand_intrinsic_id(0);
        let args = self.get_register_list_at_operand_index(1);
        let context = self.get_context();
        let result = generate_invoke_intrinsic(self.p().cast(), function_id, context, args.p());
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // invoke_intrinsic <function_id> <first_arg> <arg_count>
        //
        // Implements the semantic equivalent of calling the runtime function
        // |function_id| with the first argument in |first_arg| and |arg_count|
        // arguments in subsequent registers.
    }
}

impl rt::Destroy for InvokeIntrinsicAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut InvokeIntrinsicAssembler) { InvokeIntrinsicAssembler::destroy(&*this) }
}

/// call_runtime_for_pair <function_id> <first_arg> <arg_count> <first_return>
///
/// Call the runtime function |function_id| which returns a pair, with the
/// first argument in register |first_arg| and |arg_count| arguments in
/// subsequent registers. Returns the result in <first_return> and
/// <first_return + 1>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeForPairAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CallRuntimeForPairAssembler, base: InterpreterAssembler);

impl CallRuntimeForPairAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // call_runtime_for_pair <function_id> <first_arg> <arg_count> <first_return>
        //
        // Call the runtime function |function_id| which returns a pair, with the
        // first argument in register |first_arg| and |arg_count| arguments in
        // subsequent registers. Returns the result in <first_return> and
        // <first_return + 1>
        rt::object!(assembler = Self::construct(state, Bytecode::CallRuntimeForPair, scale));
        state.set_initial_debug_information(
            c"CallRuntimeForPair".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1744,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        // Call the runtime function.
        let function_id = self.bytecode_operand_runtime_id(0);
        let args = self.get_register_list_at_operand_index(1);
        let context = self.get_context();
        let result_pair = self.call_runtime_n::<PairT<Object, Object>>(function_id, context, args.p(), 2);
        // Store the results in <first_return> and <first_return + 1>
        let result0 = self.projection::<0, Object, Object, Object>(result_pair);
        let result1 = self.projection::<1, Object, Object, Object>(result_pair);
        self.store_register_pair_at_operand_index(result0, result1, 3);
        self.clobber_accumulator(result0);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // call_runtime_for_pair <function_id> <first_arg> <arg_count> <first_return>
        //
        // Call the runtime function |function_id| which returns a pair, with the
        // first argument in register |first_arg| and |arg_count| arguments in
        // subsequent registers. Returns the result in <first_return> and
        // <first_return + 1>
    }
}

impl rt::Destroy for CallRuntimeForPairAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallRuntimeForPairAssembler) { CallRuntimeForPairAssembler::destroy(&*this) }
}

/// call_js_runtime <context_index> <receiver> <arg_count>
///
/// Call the JS runtime function that has the |context_index| with the receiver
/// in register |receiver| and |arg_count| arguments in subsequent registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallJSRuntimeAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CallJSRuntimeAssembler, base: InterpreterAssembler);

impl CallJSRuntimeAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // call_js_runtime <context_index> <receiver> <arg_count>
        //
        // Call the JS runtime function that has the |context_index| with the receiver
        // in register |receiver| and |arg_count| arguments in subsequent registers.
        rt::object!(assembler = Self::construct(state, Bytecode::CallJSRuntime, scale));
        state.set_initial_debug_information(
            c"CallJSRuntime".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1763,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context_index =
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_native_context_index(0)));
        let args = self.get_register_list_at_operand_index(1);
        // Get the function to call from the native context.
        let context = self.get_context();
        let native_context = self.load_native_context(context);
        let function = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell(TNode::from_t_node_native_context(native_context), context_index),
            Object,
            JSAny
        );
        // Call the function.
        self.call_js_and_dispatch(function, context, args.p(), ConvertReceiverMode::NullOrUndefined);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // call_js_runtime <context_index> <receiver> <arg_count>
        //
        // Call the JS runtime function that has the |context_index| with the receiver
        // in register |receiver| and |arg_count| arguments in subsequent registers.
    }
}

impl rt::Destroy for CallJSRuntimeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallJSRuntimeAssembler) { CallJSRuntimeAssembler::destroy(&*this) }
}

/// CallWithSpread <callable> <first_arg> <arg_count>
///
/// Call a JSfunction or Callable in |callable| with the receiver in
/// |first_arg| and |arg_count - 1| arguments in subsequent registers. The
/// final argument is always a spread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpreadAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CallWithSpreadAssembler, base: InterpreterAssembler);

impl CallWithSpreadAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // CallWithSpread <callable> <first_arg> <arg_count>
        //
        // Call a JSfunction or Callable in |callable| with the receiver in
        // |first_arg| and |arg_count - 1| arguments in subsequent registers. The
        // final argument is always a spread.
        //
        rt::object!(assembler = Self::construct(state, Bytecode::CallWithSpread, scale));
        state.set_initial_debug_information(
            c"CallWithSpread".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1784,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let callable = cast!(self, self.load_register_at_operand_index(0), Object, JSAny);
        let args = self.get_register_list_at_operand_index(1);
        let slot_id = self.bytecode_operand_feedback_slot(3);
        let context = self.get_context();
        // Call into Runtime function CallWithSpread which does everything.
        self.call_js_with_spread_and_dispatch(callable, context, args.p(), slot_id);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // CallWithSpread <callable> <first_arg> <arg_count>
        //
        // Call a JSfunction or Callable in |callable| with the receiver in
        // |first_arg| and |arg_count - 1| arguments in subsequent registers. The
        // final argument is always a spread.
        //
    }
}

impl rt::Destroy for CallWithSpreadAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithSpreadAssembler) { CallWithSpreadAssembler::destroy(&*this) }
}

/// ConstructWithSpread <constructor> <first_arg> <arg_count>
///
/// Call the constructor in |constructor| with the first argument in register
/// |first_arg| and |arg_count| arguments in subsequent registers. The final
/// argument is always a spread. The new.target is in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ConstructWithSpreadAssembler, base: InterpreterAssembler);

impl ConstructWithSpreadAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ConstructWithSpread <constructor> <first_arg> <arg_count>
        //
        // Call the constructor in |constructor| with the first argument in register
        // |first_arg| and |arg_count| arguments in subsequent registers. The final
        // argument is always a spread. The new.target is in the accumulator.
        //
        rt::object!(assembler = Self::construct(state, Bytecode::ConstructWithSpread, scale));
        state.set_initial_debug_information(
            c"ConstructWithSpread".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1800,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let new_target = cast!(self, self.get_accumulator(), Object, JSAny);
        let constructor = cast!(self, self.load_register_at_operand_index(0), Object, JSAny);
        let args = self.get_register_list_at_operand_index(1);
        let slot_id = self.bytecode_operand_feedback_slot(3);
        let context = self.get_context();
        let result = self.construct_with_spread(constructor, context, new_target, args.p(), slot_id);
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ConstructWithSpread <constructor> <first_arg> <arg_count>
        //
        // Call the constructor in |constructor| with the first argument in register
        // |first_arg| and |arg_count| arguments in subsequent registers. The final
        // argument is always a spread. The new.target is in the accumulator.
        //
    }
}

impl rt::Destroy for ConstructWithSpreadAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithSpreadAssembler) { ConstructWithSpreadAssembler::destroy(&*this) }
}

/// construct_forward_all_args <constructor>
///
/// Call the constructor in |constructor|, forwarding all arguments in the
/// current frame. The new.target is in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgsAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ConstructForwardAllArgsAssembler, base: InterpreterAssembler);

impl ConstructForwardAllArgsAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // construct_forward_all_args <constructor>
        //
        // Call the constructor in |constructor|, forwarding all arguments in the
        // current frame. The new.target is in the accumulator.
        //
        rt::object!(assembler = Self::construct(state, Bytecode::ConstructForwardAllArgs, scale));
        state.set_initial_debug_information(
            c"ConstructForwardAllArgs".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1817,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let new_target = cast!(self, self.get_accumulator(), Object, JSAny);
        let constructor = cast!(self, self.load_register_at_operand_index(0), Object, JSAny);
        let slot_id = self.bytecode_operand_feedback_slot_tagged_index(1);
        let context = self.get_context();
        let result = self.construct_forward_all_args(constructor, context, new_target, slot_id);
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // construct_forward_all_args <constructor>
        //
        // Call the constructor in |constructor|, forwarding all arguments in the
        // current frame. The new.target is in the accumulator.
        //
    }
}

impl rt::Destroy for ConstructForwardAllArgsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructForwardAllArgsAssembler) { ConstructForwardAllArgsAssembler::destroy(&*this) }
}

/// Construct <constructor> <first_arg> <arg_count>
///
/// Call operator construct with |constructor| and the first argument in
/// register |first_arg| and |arg_count| arguments in subsequent
/// registers. The new.target is in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ConstructAssembler, base: InterpreterAssembler);

impl ConstructAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Construct <constructor> <first_arg> <arg_count>
        //
        // Call operator construct with |constructor| and the first argument in
        // register |first_arg| and |arg_count| arguments in subsequent
        // registers. The new.target is in the accumulator.
        //
        rt::object!(assembler = Self::construct(state, Bytecode::Construct, scale));
        state.set_initial_debug_information(
            c"Construct".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1834,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let new_target = cast!(self, self.get_accumulator(), Object, JSAny);
        let constructor = cast!(self, self.load_register_at_operand_index(0), Object, JSAny);
        let args = self.get_register_list_at_operand_index(1);
        let slot_id = self.bytecode_operand_feedback_slot(3);
        let maybe_feedback_vector = self.load_feedback_vector();
        let context = self.get_context();
        let result = InterpreterAssembler::construct_js_any(
            self,
            constructor,
            context,
            new_target,
            args.p(),
            slot_id,
            maybe_feedback_vector,
        );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Construct <constructor> <first_arg> <arg_count>
        //
        // Call operator construct with |constructor| and the first argument in
        // register |first_arg| and |arg_count| arguments in subsequent
        // registers. The new.target is in the accumulator.
        //
    }
}

impl rt::Destroy for ConstructAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructAssembler) { ConstructAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCompareOpAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(InterpreterCompareOpAssembler, base: InterpreterAssembler);

impl InterpreterCompareOpAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, operand_scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn compare_op_with_embedded_feedback(&self, compare_op: Operation) {
        let lhs = self.load_register_at_operand_index(0);
        let rhs = self.get_accumulator();
        let context = self.get_context();
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.p().cast())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.p().cast())
        );
        rt::object!(if_exception = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.p().cast(),
                    if_exception,
                    var_exception
                )
            );
            match compare_op {
                Operation::StrictEqual => self.strict_equal(lhs, rhs, var_type_feedback),
                Operation::Equal => self.equal(lhs, rhs, context, var_type_feedback),
                Operation::LessThan
                | Operation::GreaterThan
                | Operation::LessThanOrEqual
                | Operation::GreaterThanOrEqual => {
                    self.relational_comparison(compare_op, lhs, rhs, context, var_type_feedback)
                }
                _ => unreachable!(),
            }
        };
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        self.set_accumulator(TNode::from_t_node_boolean(result));
        self.dispatch();
        self.bind(if_exception);
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(context),
            var_exception.value(),
        );
        self.unreachable();
    }
}

/// TestEqual <src> <feedback_index>
///
/// Test if the value in the <src> register equals the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEqualAssembler {
    pub base: InterpreterCompareOpAssembler,
}

rt::derives!(TestEqualAssembler, base: InterpreterCompareOpAssembler);

impl TestEqualAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // TestEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register equals the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestEqual, scale));
        state.set_initial_debug_information(
            c"TestEqual".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1903,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.compare_op_with_embedded_feedback(Operation::Equal); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCompareOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::construct(self, state, bytecode, scale);
        // TestEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register equals the accumulator.
    }
}

impl rt::Destroy for TestEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestEqualAssembler) { TestEqualAssembler::destroy(&*this) }
}

/// TestEqualStrict <src> <feedback_index>
///
/// Test if the value in the <src> register is strictly equal to the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEqualStrictAssembler {
    pub base: InterpreterCompareOpAssembler,
}

rt::derives!(TestEqualStrictAssembler, base: InterpreterCompareOpAssembler);

impl TestEqualStrictAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // TestEqualStrict <src> <feedback_index>
        //
        // Test if the value in the <src> register is strictly equal to the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestEqualStrict, scale));
        state.set_initial_debug_information(
            c"TestEqualStrict".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1910,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.compare_op_with_embedded_feedback(Operation::StrictEqual); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCompareOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::construct(self, state, bytecode, scale);
        // TestEqualStrict <src> <feedback_index>
        //
        // Test if the value in the <src> register is strictly equal to the accumulator.
    }
}

impl rt::Destroy for TestEqualStrictAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestEqualStrictAssembler) { TestEqualStrictAssembler::destroy(&*this) }
}

/// TestLessThan <src> <feedback_index>
///
/// Test if the value in the <src> register is less than the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestLessThanAssembler {
    pub base: InterpreterCompareOpAssembler,
}

rt::derives!(TestLessThanAssembler, base: InterpreterCompareOpAssembler);

impl TestLessThanAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // TestLessThan <src> <feedback_index>
        //
        // Test if the value in the <src> register is less than the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestLessThan, scale));
        state.set_initial_debug_information(
            c"TestLessThan".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1917,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.compare_op_with_embedded_feedback(Operation::LessThan); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCompareOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::construct(self, state, bytecode, scale);
        // TestLessThan <src> <feedback_index>
        //
        // Test if the value in the <src> register is less than the accumulator.
    }
}

impl rt::Destroy for TestLessThanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestLessThanAssembler) { TestLessThanAssembler::destroy(&*this) }
}

/// TestGreaterThan <src> <feedback_index>
///
/// Test if the value in the <src> register is greater than the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGreaterThanAssembler {
    pub base: InterpreterCompareOpAssembler,
}

rt::derives!(TestGreaterThanAssembler, base: InterpreterCompareOpAssembler);

impl TestGreaterThanAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // TestGreaterThan <src> <feedback_index>
        //
        // Test if the value in the <src> register is greater than the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestGreaterThan, scale));
        state.set_initial_debug_information(
            c"TestGreaterThan".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1924,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.compare_op_with_embedded_feedback(Operation::GreaterThan); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCompareOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::construct(self, state, bytecode, scale);
        // TestGreaterThan <src> <feedback_index>
        //
        // Test if the value in the <src> register is greater than the accumulator.
    }
}

impl rt::Destroy for TestGreaterThanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestGreaterThanAssembler) { TestGreaterThanAssembler::destroy(&*this) }
}

/// TestLessThanOrEqual <src> <feedback_index>
///
/// Test if the value in the <src> register is less than or equal to the
/// accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestLessThanOrEqualAssembler {
    pub base: InterpreterCompareOpAssembler,
}

rt::derives!(TestLessThanOrEqualAssembler, base: InterpreterCompareOpAssembler);

impl TestLessThanOrEqualAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // TestLessThanOrEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register is less than or equal to the
        // accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestLessThanOrEqual, scale));
        state.set_initial_debug_information(
            c"TestLessThanOrEqual".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1932,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.compare_op_with_embedded_feedback(Operation::LessThanOrEqual); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCompareOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::construct(self, state, bytecode, scale);
        // TestLessThanOrEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register is less than or equal to the
        // accumulator.
    }
}

impl rt::Destroy for TestLessThanOrEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestLessThanOrEqualAssembler) { TestLessThanOrEqualAssembler::destroy(&*this) }
}

/// TestGreaterThanOrEqual <src> <feedback_index>
///
/// Test if the value in the <src> register is greater than or equal to the
/// accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGreaterThanOrEqualAssembler {
    pub base: InterpreterCompareOpAssembler,
}

rt::derives!(TestGreaterThanOrEqualAssembler, base: InterpreterCompareOpAssembler);

impl TestGreaterThanOrEqualAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // TestGreaterThanOrEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register is greater than or equal to the
        // accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestGreaterThanOrEqual, scale));
        state.set_initial_debug_information(
            c"TestGreaterThanOrEqual".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1940,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.compare_op_with_embedded_feedback(Operation::GreaterThanOrEqual); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCompareOpAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::construct(self, state, bytecode, scale);
        // TestGreaterThanOrEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register is greater than or equal to the
        // accumulator.
    }
}

impl rt::Destroy for TestGreaterThanOrEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestGreaterThanOrEqualAssembler) { TestGreaterThanOrEqualAssembler::destroy(&*this) }
}

/// TestReferenceEqual <src>
///
/// Test if the value in the <src> register is equal to the accumulator
/// by means of simple comparison. For SMIs and simple reference comparisons.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestReferenceEqualAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(TestReferenceEqualAssembler, base: InterpreterAssembler);

impl TestReferenceEqualAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // TestReferenceEqual <src>
        //
        // Test if the value in the <src> register is equal to the accumulator
        // by means of simple comparison. For SMIs and simple reference comparisons.
        rt::object!(assembler = Self::construct(state, Bytecode::TestReferenceEqual, scale));
        state.set_initial_debug_information(
            c"TestReferenceEqual".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1948,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let lhs = self.load_register_at_operand_index(0);
        let rhs = self.get_accumulator();
        let result = self.select_boolean_constant(self.tagged_equal(
            TNode::from_t_node_object(lhs),
            TNode::from_t_node_object(rhs),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1123_VALUE.p() }),
        ));
        self.set_accumulator(TNode::from_t_node_boolean(result));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // TestReferenceEqual <src>
        //
        // Test if the value in the <src> register is equal to the accumulator
        // by means of simple comparison. For SMIs and simple reference comparisons.
    }
}

impl rt::Destroy for TestReferenceEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestReferenceEqualAssembler) { TestReferenceEqualAssembler::destroy(&*this) }
}

/// TestIn <src> <feedback_slot>
///
/// Test if the object referenced by the register operand is a property of the
/// object referenced by the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(TestInAssembler, base: InterpreterAssembler);

impl TestInAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // TestIn <src> <feedback_slot>
        //
        // Test if the object referenced by the register operand is a property of the
        // object referenced by the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestIn, scale));
        state.set_initial_debug_information(c"TestIn".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 1960);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let name = self.load_register_at_operand_index(0);
        let object = self.get_accumulator();
        let slot = self.bytecode_operand_feedback_slot_tagged_index(1);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let context = self.get_context();
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.p().cast())
        );
        var_result.assign(self.call_builtin_with_4_args::<Object, Object, Object, TaggedIndex, HeapObject>(
            builtin::KeyedHasIC,
            TNode::from_t_node_context(context),
            object,
            name,
            slot,
            feedback_vector,
        ));
        self.set_accumulator(var_result.value());
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // TestIn <src> <feedback_slot>
        //
        // Test if the object referenced by the register operand is a property of the
        // object referenced by the accumulator.
    }
}

impl rt::Destroy for TestInAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestInAssembler) { TestInAssembler::destroy(&*this) }
}

/// TestInstanceOf <src> <feedback_slot>
///
/// Test if the object referenced by the <src> register is an an instance of type
/// referenced by the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInstanceOfAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(TestInstanceOfAssembler, base: InterpreterAssembler);

impl TestInstanceOfAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // TestInstanceOf <src> <feedback_slot>
        //
        // Test if the object referenced by the <src> register is an an instance of type
        // referenced by the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestInstanceOf, scale));
        state.set_initial_debug_information(
            c"TestInstanceOf".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1978,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.load_register_at_operand_index(0);
        let callable = cast!(self, self.get_accumulator(), Object, JSAny);
        let context = self.get_context();
        let maybe_feedback_vector = self.load_feedback_vector();
        let slot_id = self.bytecode_operand_feedback_slot(1);
        self.base_torque_generated_exported_macros_assembler.CollectInstanceOfFeedback(
            callable,
            context,
            maybe_feedback_vector,
            slot_id,
        );
        self.set_accumulator(TNode::from_t_node_boolean(self.instance_of(object, callable, context)));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // TestInstanceOf <src> <feedback_slot>
        //
        // Test if the object referenced by the <src> register is an an instance of type
        // referenced by the accumulator.
    }
}

impl rt::Destroy for TestInstanceOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestInstanceOfAssembler) { TestInstanceOfAssembler::destroy(&*this) }
}

/// TestUndetectable
///
/// Test if the value in the accumulator is undetectable (null, undefined or
/// document.all).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestUndetectableAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(TestUndetectableAssembler, base: InterpreterAssembler);

impl TestUndetectableAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // TestUndetectable
        //
        // Test if the value in the accumulator is undetectable (null, undefined or
        // document.all).
        rt::object!(assembler = Self::construct(state, Bytecode::TestUndetectable, scale));
        state.set_initial_debug_information(
            c"TestUndetectable".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            1998,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        rt::object!(return_false = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(end = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        let object = self.get_accumulator();
        // If the object is an Smi then return false.
        self.set_accumulator(TNode::from_t_node_false_read_only(self.false_constant()));
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))), end, GotoHint::None);
        // If it is a HeapObject, load the map and check for undetectable bit.
        let result = self
            .select_boolean_constant(self.is_undetectable_map(self.load_map(cast!(self, object, Object, HeapObject))));
        self.set_accumulator(TNode::from_t_node_boolean(result));
        self.goto(end);
        self.bind(end);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // TestUndetectable
        //
        // Test if the value in the accumulator is undetectable (null, undefined or
        // document.all).
    }
}

impl rt::Destroy for TestUndetectableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestUndetectableAssembler) { TestUndetectableAssembler::destroy(&*this) }
}

/// TestNull
///
/// Test if the value in accumulator is strictly equal to null.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestNullAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(TestNullAssembler, base: InterpreterAssembler);

impl TestNullAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // TestNull
        //
        // Test if the value in accumulator is strictly equal to null.
        rt::object!(assembler = Self::construct(state, Bytecode::TestNull, scale));
        state.set_initial_debug_information(
            c"TestNull".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2019,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.get_accumulator();
        let result = self.select_boolean_constant(self.tagged_equal(
            TNode::from_t_node_object(object),
            TNode::from_t_node_null_read_only(self.null_constant()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_394_VALUE.p() }),
        ));
        self.set_accumulator(TNode::from_t_node_boolean(result));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // TestNull
        //
        // Test if the value in accumulator is strictly equal to null.
    }
}

impl rt::Destroy for TestNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestNullAssembler) { TestNullAssembler::destroy(&*this) }
}

/// TestUndefined
///
/// Test if the value in the accumulator is strictly equal to undefined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestUndefinedAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(TestUndefinedAssembler, base: InterpreterAssembler);

impl TestUndefinedAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // TestUndefined
        //
        // Test if the value in the accumulator is strictly equal to undefined.
        rt::object!(assembler = Self::construct(state, Bytecode::TestUndefined, scale));
        state.set_initial_debug_information(
            c"TestUndefined".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2030,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.get_accumulator();
        let result = self.select_boolean_constant(self.tagged_equal(
            TNode::from_t_node_object(object),
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_753_VALUE.p() }),
        ));
        self.set_accumulator(TNode::from_t_node_boolean(result));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // TestUndefined
        //
        // Test if the value in the accumulator is strictly equal to undefined.
    }
}

impl rt::Destroy for TestUndefinedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestUndefinedAssembler) { TestUndefinedAssembler::destroy(&*this) }
}

/// TestTypeOf <literal_flag>
///
/// Tests if the object in the <accumulator> is typeof the literal represented
/// by |literal_flag|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTypeOfAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(TestTypeOfAssembler, base: InterpreterAssembler);

impl TestTypeOfAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // TestTypeOf <literal_flag>
        //
        // Tests if the object in the <accumulator> is typeof the literal represented
        // by |literal_flag|.
        rt::object!(assembler = Self::construct(state, Bytecode::TestTypeOf, scale));
        state.set_initial_debug_information(
            c"TestTypeOf".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2042,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.get_accumulator();
        let literal_flag = self.bytecode_operand_flag8(0);
        rt::object!(if_number = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_string = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_symbol = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_boolean = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_bigint = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_undefined = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_function = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_object = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_other = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        let mut labels: [Ptr<CodeAssemblerLabel>; 9] =
            [if_number, if_string, if_symbol, if_boolean, if_bigint, if_undefined, if_function, if_object, if_other];
        let mut cases: [i32; 9] = [
            LiteralFlag::Number as i32,
            LiteralFlag::String as i32,
            LiteralFlag::Symbol as i32,
            LiteralFlag::Boolean as i32,
            LiteralFlag::BigInt as i32,
            LiteralFlag::Undefined as i32,
            LiteralFlag::Function as i32,
            LiteralFlag::Object as i32,
            LiteralFlag::Other as i32,
        ];
        rt::object!(if_true = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_false = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(end = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        // We just use the final label as the default and properly CSA_DCHECK
        // that the {literal_flag} is valid here; this significantly improves
        // the generated code (compared to having a default label that aborts).
        let num_cases = rt::len(cases.p()) as u32;
        self.switch_i32(
            literal_flag.to_node_ptr(),
            labels[8],
            cases.p().cast(),
            labels.p().cast(),
            (num_cases - 1) as usize,
        );
        self.bind(if_number);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"IfNumber".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_949_VALUE.p() }),
        ));
        self.goto_if_number(object, if_true);
        self.goto(if_false);
        self.bind(if_string);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"IfString".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_363_VALUE.p() }),
        ));
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))),
            if_false,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_string(cast!(self, object, Object, HeapObject))),
            if_true,
            if_false,
            BranchHint::None,
        );
        self.bind(if_symbol);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"IfSymbol".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1134_VALUE.p() }),
        ));
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))),
            if_false,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler.IsSymbol(cast!(self, object, Object, HeapObject)),
            ),
            if_true,
            if_false,
            BranchHint::None,
        );
        self.bind(if_boolean);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"IfBoolean".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_657_VALUE.p() }),
        ));
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(object),
                TNode::from_t_node_true_read_only(self.true_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1402_VALUE.p() }),
            )),
            if_true,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(object),
                TNode::from_t_node_false_read_only(self.false_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_984_VALUE.p() }),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        self.bind(if_bigint);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"IfBigInt".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_330_VALUE.p() }),
        ));
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))),
            if_false,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_bigint(cast!(self, object, Object, HeapObject))),
            if_true,
            if_false,
            BranchHint::None,
        );
        self.bind(if_undefined);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"IfUndefined".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_176_VALUE.p() }),
        ));
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))),
            if_false,
            GotoHint::None,
        );
        // Check it is not null and the map has the undetectable bit set.
        self.goto_if(
            TNode::from_t_node(self.is_null(
                object,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_18_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_undetectable_map(self.load_map(cast!(self, object, Object, HeapObject)))),
            if_true,
            if_false,
            BranchHint::None,
        );
        self.bind(if_function);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"IfFunction".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1959_VALUE.p() }),
        ));
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))),
            if_false,
            GotoHint::None,
        );
        // Check if callable bit is set and not undetectable.
        let map_bitfield = self.load_map_bit_field(self.load_map(cast!(self, object, Object, HeapObject)));
        let callable_undetectable = self.word32_and(
            map_bitfield,
            self.int32_constant(
                BitField::<bool, 1, 1, u8>::MASK_BOOL as i32 | BitField::<bool, 0, 1, u8>::MASK_BOOL as i32,
            ),
        );
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(callable_undetectable),
                TNode::from_t_node_int32_t(self.int32_constant(BitField::<bool, 0, 1, u8>::MASK_BOOL as i32)),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        self.bind(if_object);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"IfObject".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1448_VALUE.p() }),
        ));
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))),
            if_false,
            GotoHint::None,
        );
        // If the object is null then return true.
        self.goto_if(
            TNode::from_t_node(self.is_null(
                object,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1151_VALUE.p() }),
            )),
            if_true,
            GotoHint::None,
        );
        // Check if the object is a receiver type and is not undefined or callable.
        let map = self.load_map(cast!(self, object, Object, HeapObject));
        self.goto_if_not(TNode::from_t_node(self.is_js_receiver_map(map)), if_false, GotoHint::None);
        let map_bitfield = self.load_map_bit_field(map);
        let callable_undetectable = self.word32_and(
            map_bitfield,
            self.int32_constant(
                BitField::<bool, 1, 1, u8>::MASK_BOOL as i32 | BitField::<bool, 0, 1, u8>::MASK_BOOL as i32,
            ),
        );
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(callable_undetectable),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        self.bind(if_other);
        // Typeof doesn't return any other string value.
        self.goto(if_false);
        self.bind(if_false);
        self.set_accumulator(TNode::from_t_node_false_read_only(self.false_constant()));
        self.goto(end);
        self.bind(if_true);
        self.set_accumulator(TNode::from_t_node_true_read_only(self.true_constant()));
        self.goto(end);
        self.bind(end);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // TestTypeOf <literal_flag>
        //
        // Tests if the object in the <accumulator> is typeof the literal represented
        // by |literal_flag|.
    }
}

impl rt::Destroy for TestTypeOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestTypeOfAssembler) { TestTypeOfAssembler::destroy(&*this) }
}

/// Jump <imm>
///
/// Jump by the number of bytes represented by the immediate operand |imm|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpAssembler, base: InterpreterAssembler);

impl JumpAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Jump <imm>
        //
        // Jump by the number of bytes represented by the immediate operand |imm|.
        rt::object!(assembler = Self::construct(state, Bytecode::Jump, scale));
        state.set_initial_debug_information(c"Jump".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 2160);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let relative_jump = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_u_imm_word(0)));
        self.jump(relative_jump);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Jump <imm>
        //
        // Jump by the number of bytes represented by the immediate operand |imm|.
    }
}

impl rt::Destroy for JumpAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpAssembler) { JumpAssembler::destroy(&*this) }
}

/// JumpConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpConstantAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpConstantAssembler, base: InterpreterAssembler);

impl JumpConstantAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpConstant, scale));
        state.set_initial_debug_information(
            c"JumpConstant".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2169,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let relative_jump = self.load_and_untag_constant_pool_entry_at_operand_index(0);
        self.jump(relative_jump);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool.
    }
}

impl rt::Destroy for JumpConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpConstantAssembler) { JumpConstantAssembler::destroy(&*this) }
}

/// jump_if_true <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the
/// accumulator contains true. This only works for boolean inputs, and
/// will misbehave if passed arbitrary input values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfTrueAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfTrueAssembler, base: InterpreterAssembler);

impl JumpIfTrueAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // jump_if_true <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the
        // accumulator contains true. This only works for boolean inputs, and
        // will misbehave if passed arbitrary input values.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfTrue, scale));
        state.set_initial_debug_information(
            c"JumpIfTrue".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2179,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.jump_if_tagged_equal_i32(accumulator, TNode::from_t_node_true_read_only(self.true_constant()), 0);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // jump_if_true <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the
        // accumulator contains true. This only works for boolean inputs, and
        // will misbehave if passed arbitrary input values.
    }
}

impl rt::Destroy for JumpIfTrueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfTrueAssembler) { JumpIfTrueAssembler::destroy(&*this) }
}

/// JumpIfTrueConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the accumulator contains true. This only works for boolean inputs,
/// and will misbehave if passed arbitrary input values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfTrueConstantAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfTrueConstantAssembler, base: InterpreterAssembler);

impl JumpIfTrueConstantAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpIfTrueConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the accumulator contains true. This only works for boolean inputs,
        // and will misbehave if passed arbitrary input values.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfTrueConstant, scale));
        state.set_initial_debug_information(
            c"JumpIfTrueConstant".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2190,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.jump_if_tagged_equal_constant(accumulator, TNode::from_t_node_true_read_only(self.true_constant()), 0);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpIfTrueConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the accumulator contains true. This only works for boolean inputs,
        // and will misbehave if passed arbitrary input values.
    }
}

impl rt::Destroy for JumpIfTrueConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfTrueConstantAssembler) { JumpIfTrueConstantAssembler::destroy(&*this) }
}

/// jump_if_false <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the
/// accumulator contains false. This only works for boolean inputs, and
/// will misbehave if passed arbitrary input values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfFalseAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfFalseAssembler, base: InterpreterAssembler);

impl JumpIfFalseAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // jump_if_false <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the
        // accumulator contains false. This only works for boolean inputs, and
        // will misbehave if passed arbitrary input values.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfFalse, scale));
        state.set_initial_debug_information(
            c"JumpIfFalse".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2201,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.jump_if_tagged_equal_i32(accumulator, TNode::from_t_node_false_read_only(self.false_constant()), 0);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // jump_if_false <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the
        // accumulator contains false. This only works for boolean inputs, and
        // will misbehave if passed arbitrary input values.
    }
}

impl rt::Destroy for JumpIfFalseAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfFalseAssembler) { JumpIfFalseAssembler::destroy(&*this) }
}

/// JumpIfFalseConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the accumulator contains false. This only works for boolean inputs,
/// and will misbehave if passed arbitrary input values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfFalseConstantAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfFalseConstantAssembler, base: InterpreterAssembler);

impl JumpIfFalseConstantAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpIfFalseConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the accumulator contains false. This only works for boolean inputs,
        // and will misbehave if passed arbitrary input values.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfFalseConstant, scale));
        state.set_initial_debug_information(
            c"JumpIfFalseConstant".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2212,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.jump_if_tagged_equal_constant(accumulator, TNode::from_t_node_false_read_only(self.false_constant()), 0);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpIfFalseConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the accumulator contains false. This only works for boolean inputs,
        // and will misbehave if passed arbitrary input values.
    }
}

impl rt::Destroy for JumpIfFalseConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfFalseConstantAssembler) { JumpIfFalseConstantAssembler::destroy(&*this) }
}

/// JumpIfToBooleanTrue <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is true when the object is cast to boolean.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfToBooleanTrueAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfToBooleanTrueAssembler, base: InterpreterAssembler);

impl JumpIfToBooleanTrueAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpIfToBooleanTrue <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is true when the object is cast to boolean.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfToBooleanTrue, scale));
        state.set_initial_debug_information(
            c"JumpIfToBooleanTrue".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2222,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        rt::object!(if_true = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_false = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_if_to_boolean_is_true(value, if_true, if_false);
        self.bind(if_true);
        let relative_jump = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_u_imm_word(0)));
        self.jump(relative_jump);
        self.bind(if_false);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpIfToBooleanTrue <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is true when the object is cast to boolean.
    }
}

impl rt::Destroy for JumpIfToBooleanTrueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfToBooleanTrueAssembler) { JumpIfToBooleanTrueAssembler::destroy(&*this) }
}

/// JumpIfToBooleanTrueConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is true when the object is
/// cast to boolean.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfToBooleanTrueConstantAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfToBooleanTrueConstantAssembler, base: InterpreterAssembler);

impl JumpIfToBooleanTrueConstantAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpIfToBooleanTrueConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is true when the object is
        // cast to boolean.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfToBooleanTrueConstant, scale));
        state.set_initial_debug_information(
            c"JumpIfToBooleanTrueConstant".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2238,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        rt::object!(if_true = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_false = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_if_to_boolean_is_true(value, if_true, if_false);
        self.bind(if_true);
        let relative_jump = self.load_and_untag_constant_pool_entry_at_operand_index(0);
        self.jump(relative_jump);
        self.bind(if_false);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpIfToBooleanTrueConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is true when the object is
        // cast to boolean.
    }
}

impl rt::Destroy for JumpIfToBooleanTrueConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfToBooleanTrueConstantAssembler) {
        JumpIfToBooleanTrueConstantAssembler::destroy(&*this)
    }
}

/// JumpIfToBooleanFalse <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is false when the object is cast to boolean.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfToBooleanFalseAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfToBooleanFalseAssembler, base: InterpreterAssembler);

impl JumpIfToBooleanFalseAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpIfToBooleanFalse <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is false when the object is cast to boolean.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfToBooleanFalse, scale));
        state.set_initial_debug_information(
            c"JumpIfToBooleanFalse".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2253,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        rt::object!(if_true = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_false = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_if_to_boolean_is_true(value, if_true, if_false);
        self.bind(if_true);
        self.dispatch();
        self.bind(if_false);
        let relative_jump = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_u_imm_word(0)));
        self.jump(relative_jump);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpIfToBooleanFalse <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is false when the object is cast to boolean.
    }
}

impl rt::Destroy for JumpIfToBooleanFalseAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfToBooleanFalseAssembler) { JumpIfToBooleanFalseAssembler::destroy(&*this) }
}

/// JumpIfToBooleanFalseConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is false when the object is
/// cast to boolean.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfToBooleanFalseConstantAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfToBooleanFalseConstantAssembler, base: InterpreterAssembler);

impl JumpIfToBooleanFalseConstantAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpIfToBooleanFalseConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is false when the object is
        // cast to boolean.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfToBooleanFalseConstant, scale));
        state.set_initial_debug_information(
            c"JumpIfToBooleanFalseConstant".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2269,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        rt::object!(if_true = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_false = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_if_to_boolean_is_true(value, if_true, if_false);
        self.bind(if_true);
        self.dispatch();
        self.bind(if_false);
        let relative_jump = self.load_and_untag_constant_pool_entry_at_operand_index(0);
        self.jump(relative_jump);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpIfToBooleanFalseConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is false when the object is
        // cast to boolean.
    }
}

impl rt::Destroy for JumpIfToBooleanFalseConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfToBooleanFalseConstantAssembler) {
        JumpIfToBooleanFalseConstantAssembler::destroy(&*this)
    }
}

/// jump_if_null <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is the null constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfNullAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfNullAssembler, base: InterpreterAssembler);

impl JumpIfNullAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // jump_if_null <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the null constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfNull, scale));
        state.set_initial_debug_information(
            c"JumpIfNull".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2284,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.jump_if_tagged_equal_i32(accumulator, TNode::from_t_node_null_read_only(self.null_constant()), 0);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // jump_if_null <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the null constant.
    }
}

impl rt::Destroy for JumpIfNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNullAssembler) { JumpIfNullAssembler::destroy(&*this) }
}

/// JumpIfNullConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is the null constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfNullConstantAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfNullConstantAssembler, base: InterpreterAssembler);

impl JumpIfNullConstantAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpIfNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the null constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfNullConstant, scale));
        state.set_initial_debug_information(
            c"JumpIfNullConstant".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2293,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.jump_if_tagged_equal_constant(accumulator, TNode::from_t_node_null_read_only(self.null_constant()), 0);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpIfNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the null constant.
    }
}

impl rt::Destroy for JumpIfNullConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNullConstantAssembler) { JumpIfNullConstantAssembler::destroy(&*this) }
}

/// jump_if_not_null <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is not the null constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfNotNullAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfNotNullAssembler, base: InterpreterAssembler);

impl JumpIfNotNullAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // jump_if_not_null <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is not the null constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfNotNull, scale));
        state.set_initial_debug_information(
            c"JumpIfNotNull".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2302,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.jump_if_tagged_not_equal_i32(accumulator, TNode::from_t_node_null_read_only(self.null_constant()), 0);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // jump_if_not_null <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is not the null constant.
    }
}

impl rt::Destroy for JumpIfNotNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNotNullAssembler) { JumpIfNotNullAssembler::destroy(&*this) }
}

/// JumpIfNotNullConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is not the null constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfNotNullConstantAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfNotNullConstantAssembler, base: InterpreterAssembler);

impl JumpIfNotNullConstantAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpIfNotNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is not the null constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfNotNullConstant, scale));
        state.set_initial_debug_information(
            c"JumpIfNotNullConstant".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2311,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.jump_if_tagged_not_equal_constant(accumulator, TNode::from_t_node_null_read_only(self.null_constant()), 0);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpIfNotNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is not the null constant.
    }
}

impl rt::Destroy for JumpIfNotNullConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNotNullConstantAssembler) { JumpIfNotNullConstantAssembler::destroy(&*this) }
}

/// jump_if_undefined <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is the undefined constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfUndefinedAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfUndefinedAssembler, base: InterpreterAssembler);

impl JumpIfUndefinedAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // jump_if_undefined <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the undefined constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfUndefined, scale));
        state.set_initial_debug_information(
            c"JumpIfUndefined".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2320,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.jump_if_tagged_equal_i32(
            accumulator,
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // jump_if_undefined <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the undefined constant.
    }
}

impl rt::Destroy for JumpIfUndefinedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfUndefinedAssembler) { JumpIfUndefinedAssembler::destroy(&*this) }
}

/// JumpIfUndefinedConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is the undefined constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfUndefinedConstantAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfUndefinedConstantAssembler, base: InterpreterAssembler);

impl JumpIfUndefinedConstantAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpIfUndefinedConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the undefined constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfUndefinedConstant, scale));
        state.set_initial_debug_information(
            c"JumpIfUndefinedConstant".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2329,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.jump_if_tagged_equal_constant(
            accumulator,
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpIfUndefinedConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the undefined constant.
    }
}

impl rt::Destroy for JumpIfUndefinedConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfUndefinedConstantAssembler) { JumpIfUndefinedConstantAssembler::destroy(&*this) }
}

/// jump_if_not_undefined <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is not the undefined constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfNotUndefinedAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfNotUndefinedAssembler, base: InterpreterAssembler);

impl JumpIfNotUndefinedAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // jump_if_not_undefined <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is not the undefined constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfNotUndefined, scale));
        state.set_initial_debug_information(
            c"JumpIfNotUndefined".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2338,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.jump_if_tagged_not_equal_i32(
            accumulator,
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // jump_if_not_undefined <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is not the undefined constant.
    }
}

impl rt::Destroy for JumpIfNotUndefinedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNotUndefinedAssembler) { JumpIfNotUndefinedAssembler::destroy(&*this) }
}

/// JumpIfNotUndefinedConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is not the undefined
/// constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfNotUndefinedConstantAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfNotUndefinedConstantAssembler, base: InterpreterAssembler);

impl JumpIfNotUndefinedConstantAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpIfNotUndefinedConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is not the undefined
        // constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfNotUndefinedConstant, scale));
        state.set_initial_debug_information(
            c"JumpIfNotUndefinedConstant".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2348,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.jump_if_tagged_not_equal_constant(
            accumulator,
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpIfNotUndefinedConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is not the undefined
        // constant.
    }
}

impl rt::Destroy for JumpIfNotUndefinedConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNotUndefinedConstantAssembler) {
        JumpIfNotUndefinedConstantAssembler::destroy(&*this)
    }
}

/// jump_if_undefined_or_null <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is the undefined constant or the null constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfUndefinedOrNullAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfUndefinedOrNullAssembler, base: InterpreterAssembler);

impl JumpIfUndefinedOrNullAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // jump_if_undefined_or_null <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the undefined constant or the null constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfUndefinedOrNull, scale));
        state.set_initial_debug_information(
            c"JumpIfUndefinedOrNull".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2357,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        rt::object!(do_jump = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                accumulator,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_214_VALUE.p() }),
            )),
            do_jump,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_null(
                accumulator,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_154_VALUE.p() }),
            )),
            do_jump,
            GotoHint::None,
        );
        self.dispatch();
        self.bind(do_jump);
        let relative_jump = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_u_imm_word(0)));
        self.jump(relative_jump);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // jump_if_undefined_or_null <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the undefined constant or the null constant.
    }
}

impl rt::Destroy for JumpIfUndefinedOrNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfUndefinedOrNullAssembler) { JumpIfUndefinedOrNullAssembler::destroy(&*this) }
}

/// JumpIfUndefinedOrNullConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is the undefined constant or
/// the null constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfUndefinedOrNullConstantAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfUndefinedOrNullConstantAssembler, base: InterpreterAssembler);

impl JumpIfUndefinedOrNullConstantAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpIfUndefinedOrNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the undefined constant or
        // the null constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfUndefinedOrNullConstant, scale));
        state.set_initial_debug_information(
            c"JumpIfUndefinedOrNullConstant".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2375,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        rt::object!(do_jump = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                accumulator,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1454_VALUE.p() }),
            )),
            do_jump,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_null(
                accumulator,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1911_VALUE.p() }),
            )),
            do_jump,
            GotoHint::None,
        );
        self.dispatch();
        self.bind(do_jump);
        let relative_jump = self.load_and_untag_constant_pool_entry_at_operand_index(0);
        self.jump(relative_jump);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpIfUndefinedOrNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the undefined constant or
        // the null constant.
    }
}

impl rt::Destroy for JumpIfUndefinedOrNullConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfUndefinedOrNullConstantAssembler) {
        JumpIfUndefinedOrNullConstantAssembler::destroy(&*this)
    }
}

/// jump_if_js_receiver <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is a JSReceiver.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfJSReceiverAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfJSReceiverAssembler, base: InterpreterAssembler);

impl JumpIfJSReceiverAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // jump_if_js_receiver <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is a JSReceiver.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfJSReceiver, scale));
        state.set_initial_debug_information(
            c"JumpIfJSReceiver".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2392,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        rt::object!(if_object = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_notobject = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        rt::object!(if_notsmi = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(accumulator))),
            if_notobject,
            if_notsmi,
            BranchHint::None,
        );
        self.bind(if_notsmi);
        self.branch_integral_t(
            TNode::from_t_node(self.is_js_receiver(cast!(self, accumulator, Object, HeapObject))),
            if_object,
            if_notobject,
            BranchHint::None,
        );
        self.bind(if_object);
        let relative_jump = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_u_imm_word(0)));
        self.jump(relative_jump);
        self.bind(if_notobject);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // jump_if_js_receiver <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is a JSReceiver.
    }
}

impl rt::Destroy for JumpIfJSReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfJSReceiverAssembler) { JumpIfJSReceiverAssembler::destroy(&*this) }
}

/// JumpIfJSReceiverConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is a JSReceiver.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfJSReceiverConstantAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfJSReceiverConstantAssembler, base: InterpreterAssembler);

impl JumpIfJSReceiverConstantAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpIfJSReceiverConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is a JSReceiver.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfJSReceiverConstant, scale));
        state.set_initial_debug_information(
            c"JumpIfJSReceiverConstant".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2412,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        rt::object!(if_object = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_notobject = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_notsmi = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(accumulator))),
            if_notobject,
            if_notsmi,
            BranchHint::None,
        );
        self.bind(if_notsmi);
        self.branch_integral_t(
            TNode::from_t_node(self.is_js_receiver(cast!(self, accumulator, Object, HeapObject))),
            if_object,
            if_notobject,
            BranchHint::None,
        );
        self.bind(if_object);
        let relative_jump = self.load_and_untag_constant_pool_entry_at_operand_index(0);
        self.jump(relative_jump);
        self.bind(if_notobject);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpIfJSReceiverConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is a JSReceiver.
    }
}

impl rt::Destroy for JumpIfJSReceiverConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfJSReceiverConstantAssembler) {
        JumpIfJSReceiverConstantAssembler::destroy(&*this)
    }
}

/// jump_if_for_in_done <imm> <index> <cache_length>
///
/// Jump by the number of bytes represented by an immediate operand if the end of
/// the enumerable properties has been reached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfForInDoneAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfForInDoneAssembler, base: InterpreterAssembler);

impl JumpIfForInDoneAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // jump_if_for_in_done <imm> <index> <cache_length>
        //
        // Jump by the number of bytes represented by an immediate operand if the end of
        // the enumerable properties has been reached.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfForInDone, scale));
        state.set_initial_debug_information(
            c"JumpIfForInDone".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2433,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let index = self.load_register_at_operand_index(1);
        let cache_length = self.load_register_at_operand_index(2);
        // Check if {index} is at {cache_length} already.
        rt::object!(if_done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_not_done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(end = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(index),
                TNode::from_t_node_object(cache_length),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1004_VALUE.p() }),
            )),
            if_done,
            if_not_done,
            BranchHint::None,
        );
        self.bind(if_done);
        let relative_jump = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_u_imm_word(0)));
        self.jump(relative_jump);
        self.bind(if_not_done);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // jump_if_for_in_done <imm> <index> <cache_length>
        //
        // Jump by the number of bytes represented by an immediate operand if the end of
        // the enumerable properties has been reached.
    }
}

impl rt::Destroy for JumpIfForInDoneAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfForInDoneAssembler) { JumpIfForInDoneAssembler::destroy(&*this) }
}

/// JumpIfForInDoneConstant <idx> <index> <cache_length>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the end of the enumerable properties has been reached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfForInDoneConstantAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpIfForInDoneConstantAssembler, base: InterpreterAssembler);

impl JumpIfForInDoneConstantAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpIfForInDoneConstant <idx> <index> <cache_length>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the end of the enumerable properties has been reached.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfForInDoneConstant, scale));
        state.set_initial_debug_information(
            c"JumpIfForInDoneConstant".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2453,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let index = self.load_register_at_operand_index(1);
        let cache_length = self.load_register_at_operand_index(2);
        // Check if {index} is at {cache_length} already.
        rt::object!(if_done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_not_done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(end = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(index),
                TNode::from_t_node_object(cache_length),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2063_VALUE.p() }),
            )),
            if_done,
            if_not_done,
            BranchHint::None,
        );
        self.bind(if_done);
        let relative_jump = self.load_and_untag_constant_pool_entry_at_operand_index(0);
        self.jump(relative_jump);
        self.bind(if_not_done);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpIfForInDoneConstant <idx> <index> <cache_length>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the end of the enumerable properties has been reached.
    }
}

impl rt::Destroy for JumpIfForInDoneConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfForInDoneConstantAssembler) { JumpIfForInDoneConstantAssembler::destroy(&*this) }
}

/// JumpLoop <imm> <loop_depth>
///
/// Jump by the number of bytes represented by the immediate operand |imm|. Also
/// performs a loop nesting check, a stack check, and potentially triggers OSR.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpLoopAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(JumpLoopAssembler, base: InterpreterAssembler);

impl JumpLoopAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // JumpLoop <imm> <loop_depth>
        //
        // Jump by the number of bytes represented by the immediate operand |imm|. Also
        // performs a loop nesting check, a stack check, and potentially triggers OSR.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpLoop, scale));
        state.set_initial_debug_information(
            c"JumpLoop".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2473,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let relative_jump = self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(
            self.signed(TNode::from_t_node_uint32_t(self.bytecode_operand_u_imm(0))),
        ));
        self.clobber_accumulator(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            maybe_feedback_vector = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(self.p().cast())
        );
        rt::object!(ok = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(fbv_loaded = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        // Load FeedbackVector from Cache.
        maybe_feedback_vector
            .assign(TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector()));
        // If cache is empty, try to load from function closure.
        self.goto_if_not(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(maybe_feedback_vector.value()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_467_VALUE.p() }),
            )),
            fbv_loaded,
            GotoHint::None,
        );
        maybe_feedback_vector.assign(TNode::<HeapObject>::from_t_node_feedback_vector(
            CodeStubAssembler::load_feedback_vector_with_if_no_feedback_vector(self, self.load_function_closure(), ok),
        ));
        // Update feedback vector stack cache.
        self.store_register(TNode::from_t_node_heap_object(maybe_feedback_vector.value()), Register::feedback_vector());
        self.goto(fbv_loaded);
        self.bind(fbv_loaded);
        let feedback_vector = cast!(self, maybe_feedback_vector.value(), HeapObject, FeedbackVector);
        let osr_state = self.load_osr_state(feedback_vector);
        let loop_depth = self.bytecode_operand_imm(1);
        rt::object!(
            maybe_osr_because_osr_state =
                CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred)
        );
        // The quick initial OSR check. If it passes, we proceed on to more expensive
        // OSR logic.
        self.goto_if_not(
            TNode::from_t_node(self.uint32_greater_than_or_equal(
                TNode::from_t_node_int32_t(loop_depth),
                TNode::from_t_node_int8_t(osr_state),
            )),
            maybe_osr_because_osr_state,
            GotoHint::None,
        );
        // Perhaps we've got cached baseline code?
        rt::object!(
            maybe_osr_because_baseline =
                CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        let sfi = self.load_object_field_as::<SharedFunctionInfo, MachineTypeOf_2<SharedFunctionInfo>>(
            TNode::from_t_node_js_function(self.load_function_closure()),
            offset_of!(JSFunction, shared_function_info) as i32,
        );
        self.goto_if_shared_function_info_has_baseline_code(sfi, maybe_osr_because_baseline);
        self.goto(ok);
        self.bind(ok);
        // The backward jump can trigger a budget interrupt, which can handle stack
        // interrupts, so we don't need to explicitly handle them here.
        self.jump_backward(relative_jump);
        self.bind(maybe_osr_because_baseline);
        let context = self.get_context();
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_feedback_slot(2)));
        self.on_stack_replacement(
            context,
            feedback_vector,
            relative_jump,
            loop_depth,
            slot_index,
            osr_state,
            OnStackReplacementParams::BaselineCodeIsCached,
        );
        self.bind(maybe_osr_because_osr_state);
        let context = self.get_context();
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_feedback_slot(2)));
        self.on_stack_replacement(
            context,
            feedback_vector,
            relative_jump,
            loop_depth,
            slot_index,
            osr_state,
            OnStackReplacementParams::Default,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // JumpLoop <imm> <loop_depth>
        //
        // Jump by the number of bytes represented by the immediate operand |imm|. Also
        // performs a loop nesting check, a stack check, and potentially triggers OSR.
    }
}

impl rt::Destroy for JumpLoopAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpLoopAssembler) { JumpLoopAssembler::destroy(&*this) }
}

/// switch_on_smi_no_feedback <table_start> <table_length> <case_value_base>
///
/// Jump by the number of bytes defined by a Smi in a table in the constant pool,
/// where the table starts at |table_start| and has |table_length| entries.
/// The table is indexed by the accumulator, minus |case_value_base|. If the
/// case_value falls outside of the table |table_length|, fall-through to the
/// next bytecode.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchOnSmiNoFeedbackAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(SwitchOnSmiNoFeedbackAssembler, base: InterpreterAssembler);

impl SwitchOnSmiNoFeedbackAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // switch_on_smi_no_feedback <table_start> <table_length> <case_value_base>
        //
        // Jump by the number of bytes defined by a Smi in a table in the constant pool,
        // where the table starts at |table_start| and has |table_length| entries.
        // The table is indexed by the accumulator, minus |case_value_base|. If the
        // case_value falls outside of the table |table_length|, fall-through to the
        // next bytecode.
        rt::object!(assembler = Self::construct(state, Bytecode::SwitchOnSmiNoFeedback, scale));
        state.set_initial_debug_information(
            c"SwitchOnSmiNoFeedback".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2553,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        // The accumulator must be a Smi.
        let acc = self.get_accumulator();
        let table_start = self.bytecode_operand_constant_pool_index(0);
        let table_length = self.bytecode_operand_u_imm_word(1);
        let case_value_base = self.bytecode_operand_imm_int_ptr(2);
        rt::object!(fall_through = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        // TODO(leszeks): Use this as an alternative to adding extra bytecodes ahead
        // of a jump-table optimized switch statement, using this code, in lieu of the
        // current case_value line.
        // TNode<IntPtrT> acc_intptr = try_tagged_to_int32_as_int_ptr(acc, &fall_through);
        // TNode<IntPtrT> case_value = IntPtrSub(acc_intptr, case_value_base);

        let case_value = self.int_ptr_sub(self.smi_untag(cast!(self, acc, Object, Smi)), case_value_base);
        self.goto_if(
            TNode::from_t_node(self.int_ptr_less_than(
                TNode::from_t_node_int_ptr_t(case_value),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            fall_through,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.int_ptr_greater_than_or_equal(
                TNode::from_t_node_int_ptr_t(case_value),
                TNode::from_t_node_uint_ptr_t(table_length),
            )),
            fall_through,
            GotoHint::None,
        );
        let entry = self
            .int_ptr_add_word_t(TNode::from_t_node_uint_ptr_t(table_start), TNode::from_t_node_int_ptr_t(case_value));
        let constant_entry = self.load_constant_pool_entry(entry);
        self.fast_check(self.tagged_is_smi(TNode::from_t_node_object(constant_entry)));
        let relative_jump = self.smi_untag(cast!(self, constant_entry, Object, Smi));
        self.jump(relative_jump);
        self.bind(fall_through);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // switch_on_smi_no_feedback <table_start> <table_length> <case_value_base>
        //
        // Jump by the number of bytes defined by a Smi in a table in the constant pool,
        // where the table starts at |table_start| and has |table_length| entries.
        // The table is indexed by the accumulator, minus |case_value_base|. If the
        // case_value falls outside of the table |table_length|, fall-through to the
        // next bytecode.
    }
}

impl rt::Destroy for SwitchOnSmiNoFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SwitchOnSmiNoFeedbackAssembler) { SwitchOnSmiNoFeedbackAssembler::destroy(&*this) }
}

/// CreateRegExpLiteral <pattern_idx> <literal_idx> <flags>
///
/// Creates a regular expression literal for literal index <literal_idx> with
/// <flags> and the pattern in <pattern_idx>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateRegExpLiteralAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateRegExpLiteralAssembler, base: InterpreterAssembler);

impl CreateRegExpLiteralAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // CreateRegExpLiteral <pattern_idx> <literal_idx> <flags>
        //
        // Creates a regular expression literal for literal index <literal_idx> with
        // <flags> and the pattern in <pattern_idx>.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateRegExpLiteral, scale));
        state.set_initial_debug_information(
            c"CreateRegExpLiteral".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2589,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let pattern = cast!(self, self.load_constant_pool_entry_at_operand_index(0), Object, String);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let slot = self.bytecode_operand_feedback_slot_tagged_index(1);
        let flags = self.smi_from_int32(self.unchecked_cast_t_node::<Int32T, Uint32T>(self.bytecode_operand_flag16(2)));
        let context = self.get_context();
        rt::object!(
            TypedCodeAssemblerVariable<JSRegExp>,
            result = TypedCodeAssemblerVariable::<JSRegExp>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP as u8 },
            >(self.p().cast())
        );
        rt::object!(constructor_assembler = ConstructorBuiltinsAssembler::construct(self.state()));
        result.assign(constructor_assembler.create_regexp_literal(
            feedback_vector,
            slot,
            TNode::from_t_node_string(pattern),
            flags,
            context,
        ));
        self.set_accumulator(TNode::from_t_node_js_regexp(result.value()));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // CreateRegExpLiteral <pattern_idx> <literal_idx> <flags>
        //
        // Creates a regular expression literal for literal index <literal_idx> with
        // <flags> and the pattern in <pattern_idx>.
    }
}

impl rt::Destroy for CreateRegExpLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateRegExpLiteralAssembler) { CreateRegExpLiteralAssembler::destroy(&*this) }
}

/// CreateArrayLiteral <element_idx> <literal_idx> <flags>
///
/// Creates an array literal for literal index <literal_idx> with
/// CreateArrayLiteral flags <flags> and constant elements in <element_idx>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayLiteralAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateArrayLiteralAssembler, base: InterpreterAssembler);

impl CreateArrayLiteralAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // CreateArrayLiteral <element_idx> <literal_idx> <flags>
        //
        // Creates an array literal for literal index <literal_idx> with
        // CreateArrayLiteral flags <flags> and constant elements in <element_idx>.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateArrayLiteral, scale));
        state.set_initial_debug_information(
            c"CreateArrayLiteral".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2610,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let slot = self.bytecode_operand_feedback_slot_tagged_index(1);
        let context = self.get_context();
        let bytecode_flags = self.bytecode_operand_flag8(2);
        rt::object!(
            fast_shallow_clone = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(slow_clone = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        rt::object!(call_runtime = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        let flags_raw =
            self.decode_word_from_word32::<i32, 0, 5, u8, 0, 0>(TNode::from_t_node_uint32_t(bytecode_flags));
        let flags = self.smi_tag(self.signed_word_t(TNode::from_t_node_uint_ptr_t(flags_raw)));
        let array_boilerplate_description = self.load_constant_pool_entry_at_operand_index(0);
        //  No feedback, so handle it as a slow case.
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1181_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_set_word32_2::<{ BitField::<bool, 5, 1, u8>::MASK_BOOL }>(
                TNode::from_t_node_uint32_t(bytecode_flags),
            )),
            fast_shallow_clone,
            slow_clone,
            BranchHint::None,
        );
        self.bind(fast_shallow_clone);
        {
            rt::object!(constructor_assembler = ConstructorBuiltinsAssembler::construct(self.state()));
            let result = constructor_assembler.create_shallow_array_literal(
                cast!(self, feedback_vector, HeapObject, FeedbackVector),
                slot,
                context,
                AllocationSiteMode::TRACK_ALLOCATION_SITE,
                call_runtime,
            );
            self.set_accumulator(TNode::from_t_node_js_array(result));
            self.dispatch();
        }
        self.bind(slow_clone);
        let result = cast!(
            self,
            self.call_builtin_with_4_args::<Object, HeapObject, TaggedIndex, Object, Smi>(
                builtin::CreateArrayFromSlowBoilerplate,
                TNode::from_t_node_context(context),
                feedback_vector,
                slot,
                array_boilerplate_description,
                flags
            ),
            Object,
            JSArray
        );
        self.set_accumulator(TNode::from_t_node_js_array(result));
        self.dispatch();
        self.bind(call_runtime);
        let result = self.call_runtime_t_node_t_node::<HeapObject, TaggedIndex, Smi>(
            FunctionId::CreateArrayLiteral,
            TNode::from_t_node_context(context),
            feedback_vector,
            slot,
            array_boilerplate_description,
            flags,
        );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // CreateArrayLiteral <element_idx> <literal_idx> <flags>
        //
        // Creates an array literal for literal index <literal_idx> with
        // CreateArrayLiteral flags <flags> and constant elements in <element_idx>.
    }
}

impl rt::Destroy for CreateArrayLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateArrayLiteralAssembler) { CreateArrayLiteralAssembler::destroy(&*this) }
}

/// CreateEmptyArrayLiteral <literal_idx>
///
/// Creates an empty JSArray literal for literal index <literal_idx>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEmptyArrayLiteralAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateEmptyArrayLiteralAssembler, base: InterpreterAssembler);

impl CreateEmptyArrayLiteralAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // CreateEmptyArrayLiteral <literal_idx>
        //
        // Creates an empty JSArray literal for literal index <literal_idx>.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateEmptyArrayLiteral, scale));
        state.set_initial_debug_information(
            c"CreateEmptyArrayLiteral".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2665,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let maybe_feedback_vector = self.load_feedback_vector();
        let slot = self.bytecode_operand_feedback_slot_tagged_index(0);
        let context = self.get_context();
        rt::object!(no_feedback = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        rt::object!(end = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            result = TypedCodeAssemblerVariable::<JSArray>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 }>(
                self.p().cast()
            )
        );
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_feedback_vector_union(maybe_feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_380_VALUE.p() }),
            )),
            no_feedback,
            GotoHint::None,
        );
        rt::object!(constructor_assembler = ConstructorBuiltinsAssembler::construct(self.state()));
        result.assign(constructor_assembler.create_empty_array_literal(
            cast!(self, maybe_feedback_vector, Union<FeedbackVector, Undefined>, FeedbackVector),
            slot,
            context,
        ));
        self.goto(end);
        self.bind(no_feedback);
        let array_map = self.load_js_array_elements_map_elements_kind(
            get_initial_fast_elements_kind(),
            self.load_native_context(context),
        );
        let length = self.smi_constant_i32(0);
        let capacity = self.int_ptr_constant(0);
        result.assign(self.allocate_js_array_int_ptr_t(
            get_initial_fast_elements_kind(),
            array_map,
            capacity,
            length,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        ));
        self.goto(end);
        self.bind(end);
        self.set_accumulator(TNode::from_t_node_js_array(result.value()));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // CreateEmptyArrayLiteral <literal_idx>
        //
        // Creates an empty JSArray literal for literal index <literal_idx>.
    }
}

impl rt::Destroy for CreateEmptyArrayLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateEmptyArrayLiteralAssembler) { CreateEmptyArrayLiteralAssembler::destroy(&*this) }
}

/// create_array_from_iterable
///
/// Spread the given iterable from the accumulator into a new JSArray.
/// TODO(neis): Turn this into an intrinsic when we're running out of bytecodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayFromIterableAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateArrayFromIterableAssembler, base: InterpreterAssembler);

impl CreateArrayFromIterableAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // create_array_from_iterable
        //
        // Spread the given iterable from the accumulator into a new JSArray.
        // TODO(neis): Turn this into an intrinsic when we're running out of bytecodes.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateArrayFromIterable, scale));
        state.set_initial_debug_information(
            c"CreateArrayFromIterable".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2700,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let iterable = self.get_accumulator();
        let context = self.get_context();
        let result = self.call_builtin_with_arg::<Object, Object>(
            builtin::IterableToListWithSymbolLookup,
            TNode::from_t_node_context(context),
            iterable,
        );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // create_array_from_iterable
        //
        // Spread the given iterable from the accumulator into a new JSArray.
        // TODO(neis): Turn this into an intrinsic when we're running out of bytecodes.
    }
}

impl rt::Destroy for CreateArrayFromIterableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateArrayFromIterableAssembler) { CreateArrayFromIterableAssembler::destroy(&*this) }
}

/// CreateObjectLiteral <element_idx> <literal_idx> <flags>
///
/// Creates an object literal for literal index <literal_idx> with
/// CreateObjectLiteralFlags <flags> and constant elements in <element_idx>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateObjectLiteralAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateObjectLiteralAssembler, base: InterpreterAssembler);

impl CreateObjectLiteralAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // CreateObjectLiteral <element_idx> <literal_idx> <flags>
        //
        // Creates an object literal for literal index <literal_idx> with
        // CreateObjectLiteralFlags <flags> and constant elements in <element_idx>.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateObjectLiteral, scale));
        state.set_initial_debug_information(
            c"CreateObjectLiteral".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2713,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let context = self.get_context();
        let slot = self.bytecode_operand_feedback_slot_tagged_index(1);
        let bytecode_flags = self.bytecode_operand_flag8(2);
        let object_boilerplate_description =
            cast!(self, self.load_constant_pool_entry_at_operand_index(0), Object, ObjectBoilerplateDescription);
        let flags_raw =
            self.decode_word_from_word32::<i32, 0, 5, u8, 0, 0>(TNode::from_t_node_uint32_t(bytecode_flags));
        let flags = self.smi_tag(self.signed_word_t(TNode::from_t_node_uint_ptr_t(flags_raw)));
        rt::object!(
            fast_shallow_clone = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(slow_clone = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        rt::object!(call_runtime = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        // No feedback, so handle it as a slow case.

        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_629_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        // Check if we can do a fast clone or have to call the runtime.
        self.branch_integral_t(
            TNode::from_t_node(self.is_set_word32_2::<{ BitField::<bool, 5, 1, u8>::MASK_BOOL }>(
                TNode::from_t_node_uint32_t(bytecode_flags),
            )),
            fast_shallow_clone,
            slow_clone,
            BranchHint::None,
        );
        self.bind(fast_shallow_clone);
        {
            // If we can do a fast clone do the fast-path in CreateShallowObjectLiteral.
            rt::object!(constructor_assembler = ConstructorBuiltinsAssembler::construct(self.state()));
            let result = constructor_assembler.create_shallow_object_literal(
                cast!(self, feedback_vector, HeapObject, FeedbackVector),
                slot,
                call_runtime,
            );
            self.set_accumulator(TNode::from_t_node_heap_object(result));
            self.dispatch();
        }
        self.bind(slow_clone);
        let result = cast!(
            self,
            self.call_builtin_with_4_args::<Object, HeapObject, TaggedIndex, ObjectBoilerplateDescription, Smi>(
                builtin::CreateObjectFromSlowBoilerplate,
                TNode::from_t_node_context(context),
                feedback_vector,
                slot,
                object_boilerplate_description,
                flags
            ),
            Object,
            JSObject
        );
        self.set_accumulator(TNode::from_t_node_js_object(result));
        self.dispatch();
        self.bind(call_runtime);
        let result = self
            .call_runtime_with_4_args_2::<Object, HeapObject, TaggedIndex, ObjectBoilerplateDescription, Smi>(
                FunctionId::CreateObjectLiteral,
                TNode::from_t_node_context(context),
                feedback_vector,
                slot,
                object_boilerplate_description,
                flags,
            );
        self.set_accumulator(result);
        // TODO(klaasb) build a single dispatch once the call is inlined
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // CreateObjectLiteral <element_idx> <literal_idx> <flags>
        //
        // Creates an object literal for literal index <literal_idx> with
        // CreateObjectLiteralFlags <flags> and constant elements in <element_idx>.
    }
}

impl rt::Destroy for CreateObjectLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateObjectLiteralAssembler) { CreateObjectLiteralAssembler::destroy(&*this) }
}

/// CreateEmptyObjectLiteral
///
/// Creates an empty JSObject literal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEmptyObjectLiteralAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateEmptyObjectLiteralAssembler, base: InterpreterAssembler);

impl CreateEmptyObjectLiteralAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // CreateEmptyObjectLiteral
        //
        // Creates an empty JSObject literal.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateEmptyObjectLiteral, scale));
        state.set_initial_debug_information(
            c"CreateEmptyObjectLiteral".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2769,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        rt::object!(constructor_assembler = ConstructorBuiltinsAssembler::construct(self.state()));
        let result = constructor_assembler.create_empty_object_literal(context);
        self.set_accumulator(TNode::from_t_node_js_object(result));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // CreateEmptyObjectLiteral
        //
        // Creates an empty JSObject literal.
    }
}

impl rt::Destroy for CreateEmptyObjectLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateEmptyObjectLiteralAssembler) {
        CreateEmptyObjectLiteralAssembler::destroy(&*this)
    }
}

/// get_private_field <context> <slot_index> <depth> <object> <slot>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPrivateFieldAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(GetPrivateFieldAssembler, base: InterpreterAssembler);

impl GetPrivateFieldAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // get_private_field <context> <slot_index> <depth> <object> <slot>
        rt::object!(assembler = Self::construct(state, Bytecode::GetPrivateField, scale));
        state.set_initial_debug_information(
            c"GetPrivateField".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2779,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = cast!(self, self.load_register_at_operand_index(0), Object, Context);
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(1)));
        let depth = self.bytecode_operand_u_imm(2);
        let symbol_context = self.get_context_at_depth(context, depth);
        let symbol =
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell(symbol_context, slot_index);
        let object = self.load_register_at_operand_index(3);
        let feedback_slot = self.bytecode_operand_feedback_slot_tagged_index(4);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let result = self.call_builtin_with_4_args::<Object, Object, Object, TaggedIndex, HeapObject>(
            builtin::KeyedLoadIC,
            TNode::from_t_node_context(context),
            object,
            symbol,
            feedback_slot,
            feedback_vector,
        );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // get_private_field <context> <slot_index> <depth> <object> <slot>
    }
}

impl rt::Destroy for GetPrivateFieldAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetPrivateFieldAssembler) { GetPrivateFieldAssembler::destroy(&*this) }
}

/// set_private_field <context> <slot_index> <depth> <object> <value> <slot>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrivateFieldAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(SetPrivateFieldAssembler, base: InterpreterAssembler);

impl SetPrivateFieldAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // set_private_field <context> <slot_index> <depth> <object> <value> <slot>
        rt::object!(assembler = Self::construct(state, Bytecode::SetPrivateField, scale));
        state.set_initial_debug_information(
            c"SetPrivateField".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2796,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = cast!(self, self.load_register_at_operand_index(0), Object, Context);
        let slot_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(1)));
        let depth = self.bytecode_operand_u_imm(2);
        let symbol_context = self.get_context_at_depth(context, depth);
        let symbol =
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell(symbol_context, slot_index);
        let object = self.load_register_at_operand_index(3);
        let feedback_slot = self.bytecode_operand_feedback_slot_tagged_index(4);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let result = self.call_builtin_with_5_args::<Object, Object, Object, Object, TaggedIndex, HeapObject>(
            builtin::KeyedStoreIC,
            TNode::from_t_node_context(context),
            object,
            symbol,
            self.get_accumulator(),
            feedback_slot,
            feedback_vector,
        );
        self.clobber_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // set_private_field <context> <slot_index> <depth> <object> <value> <slot>
    }
}

impl rt::Destroy for SetPrivateFieldAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrivateFieldAssembler) { SetPrivateFieldAssembler::destroy(&*this) }
}

/// set_prototype_properties <name_index>
///
/// Merges the boilerpateObject at <name_index> into the prototype of the object
/// currently in accumulator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypePropertiesAssembler {
    pub base: InterpreterLoadGlobalAssembler,
}

rt::derives!(SetPrototypePropertiesAssembler, base: InterpreterLoadGlobalAssembler);

impl SetPrototypePropertiesAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // set_prototype_properties <name_index>
        //
        // Merges the boilerpateObject at <name_index> into the prototype of the object
        // currently in accumulator
        rt::object!(assembler = Self::construct(state, Bytecode::SetPrototypeProperties, scale));
        state.set_initial_debug_information(
            c"SetPrototypeProperties".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2817,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.get_accumulator();
        let context = self.get_context();
        let proto_boilerplate_description =
            cast!(self, self.load_constant_pool_entry_at_operand_index(0), Object, ObjectBoilerplateDescription);
        let start_slot = self.bytecode_operand_feedback_slot_smi(1);
        let feedback_cell_array = self.load_closure_feedback_array(self.load_function_closure());
        // The object (in accumulator) upon whose prototype
        // boilerplate shall be applied
        // ObjectBoilerplateDescription whose properties will be
        // merged in to the above object
        // Array of feedback cells. Needed to instantiate
        // ShareFunctionInfo(s) from the boilerplate
        // Index of the feedback cell of the first ShareFunctionInfo.
        // We may assume all other SFI to be tightly packed.
        let result = self.call_runtime_object_boilerplate_description(
            FunctionId::SetPrototypeProperties,
            TNode::from_t_node_context(context),
            object,
            proto_boilerplate_description,
            feedback_cell_array,
            start_slot,
        );
        self.clobber_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterLoadGlobalAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLoadGlobalAssembler::construct(self, state, bytecode, scale);
        // set_prototype_properties <name_index>
        //
        // Merges the boilerpateObject at <name_index> into the prototype of the object
        // currently in accumulator
    }
}

impl rt::Destroy for SetPrototypePropertiesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypePropertiesAssembler) { SetPrototypePropertiesAssembler::destroy(&*this) }
}

/// clone_object <source_idx> <flags> <feedback_slot>
///
/// Allocates a new JSObject with each enumerable own property copied from
/// {source}, converting getters into data properties.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneObjectAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CloneObjectAssembler, base: InterpreterAssembler);

impl CloneObjectAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // clone_object <source_idx> <flags> <feedback_slot>
        //
        // Allocates a new JSObject with each enumerable own property copied from
        // {source}, converting getters into data properties.
        rt::object!(assembler = Self::construct(state, Bytecode::CloneObject, scale));
        state.set_initial_debug_information(
            c"CloneObject".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2850,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let source = self.load_register_at_operand_index(0);
        let bytecode_flags = self.bytecode_operand_flag8(1);
        let raw_flags =
            self.decode_word_from_word32::<i32, 0, 5, u8, 0, 0>(TNode::from_t_node_uint32_t(bytecode_flags));
        let smi_flags = self.smi_tag(self.signed_word_t(TNode::from_t_node_uint_ptr_t(raw_flags)));
        let slot = self.bytecode_operand_feedback_slot_tagged_index(2);
        let maybe_feedback_vector = self.load_feedback_vector();
        let context = self.get_context();
        let result = self
            .call_builtin_with_4_args::<Object, Object, Smi, TaggedIndex, Union<FeedbackVector, Undefined>>(
                builtin::CloneObjectIC,
                TNode::from_t_node_context(context),
                source,
                smi_flags,
                slot,
                maybe_feedback_vector,
            );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // clone_object <source_idx> <flags> <feedback_slot>
        //
        // Allocates a new JSObject with each enumerable own property copied from
        // {source}, converting getters into data properties.
    }
}

impl rt::Destroy for CloneObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CloneObjectAssembler) { CloneObjectAssembler::destroy(&*this) }
}

/// GetTemplateObject <descriptor_idx> <literal_idx>
///
/// Creates the template to pass for tagged templates and returns it in the
/// accumulator, creating and caching the site object on-demand as per the
/// specification.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemplateObjectAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(GetTemplateObjectAssembler, base: InterpreterAssembler);

impl GetTemplateObjectAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // GetTemplateObject <descriptor_idx> <literal_idx>
        //
        // Creates the template to pass for tagged templates and returns it in the
        // accumulator, creating and caching the site object on-demand as per the
        // specification.
        rt::object!(assembler = Self::construct(state, Bytecode::GetTemplateObject, scale));
        state.set_initial_debug_information(
            c"GetTemplateObject".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2872,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        let closure = self.load_function_closure();
        let shared_info = self.load_object_field_as::<SharedFunctionInfo, MachineTypeOf_2<SharedFunctionInfo>>(
            TNode::from_t_node_js_function(closure),
            offset_of!(JSFunction, shared_function_info) as i32,
        );
        let description = self.load_constant_pool_entry_at_operand_index(0);
        let slot = self.bytecode_operand_feedback_slot(1);
        let maybe_feedback_vector = self.load_feedback_vector();
        let result = self
            .call_builtin_with_4_args::<Object, SharedFunctionInfo, Object, UintPtrT, Union<FeedbackVector, Undefined>>(
                builtin::GetTemplateObject,
                TNode::from_t_node_context(context),
                shared_info,
                description,
                slot,
                maybe_feedback_vector,
            );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // GetTemplateObject <descriptor_idx> <literal_idx>
        //
        // Creates the template to pass for tagged templates and returns it in the
        // accumulator, creating and caching the site object on-demand as per the
        // specification.
    }
}

impl rt::Destroy for GetTemplateObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetTemplateObjectAssembler) { GetTemplateObjectAssembler::destroy(&*this) }
}

/// CreateClosure <index> <slot> <flags>
///
/// Creates a new closure for SharedFunctionInfo at position |index| in the
/// constant pool. Uses the FastNewClosure builtin if FastNewClosureBit is set
/// in |flags|, otherwise calls the runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateClosureAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateClosureAssembler, base: InterpreterAssembler);

impl CreateClosureAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // CreateClosure <index> <slot> <flags>
        //
        // Creates a new closure for SharedFunctionInfo at position |index| in the
        // constant pool. Uses the FastNewClosure builtin if FastNewClosureBit is set
        // in |flags|, otherwise calls the runtime.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateClosure, scale));
        state.set_initial_debug_information(
            c"CreateClosure".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2893,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let shared = self.load_constant_pool_entry_at_operand_index(0);
        let flags = self.bytecode_operand_flag8(2);
        let context = self.get_context();
        let slot = self.bytecode_operand_feedback_slot(1);
        let feedback_cell_array = self.load_closure_feedback_array(self.load_function_closure());
        let feedback_cell = self
            .load_array_element::<ClosureFeedbackCellArray, UintPtrT, FeedbackCell, MachineTypeOf_2<FeedbackCell>>(
                feedback_cell_array,
                slot,
                0,
            );
        rt::object!(if_fast = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_slow = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        self.branch_integral_t(
            TNode::from_t_node(
                self.is_set_word32_2::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }>(TNode::from_t_node_uint32_t(flags)),
            ),
            if_fast,
            if_slow,
            BranchHint::None,
        );
        self.bind(if_fast);
        let result = self.call_builtin_with_2_args::<Object, Object, FeedbackCell>(
            builtin::FastNewClosure,
            TNode::from_t_node_context(context),
            shared,
            feedback_cell,
        );
        self.set_accumulator(result);
        self.dispatch();
        self.bind(if_slow);
        let result = self.call_runtime_t_node_object::<FeedbackCell>(
            FunctionId::NewClosure,
            TNode::from_t_node_context(context),
            shared,
            feedback_cell,
        );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // CreateClosure <index> <slot> <flags>
        //
        // Creates a new closure for SharedFunctionInfo at position |index| in the
        // constant pool. Uses the FastNewClosure builtin if FastNewClosureBit is set
        // in |flags|, otherwise calls the runtime.
    }
}

impl rt::Destroy for CreateClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateClosureAssembler) { CreateClosureAssembler::destroy(&*this) }
}

/// create_block_context <index>
///
/// Creates a new block context with the scope info constant at |index|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateBlockContextAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateBlockContextAssembler, base: InterpreterAssembler);

impl CreateBlockContextAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // create_block_context <index>
        //
        // Creates a new block context with the scope info constant at |index|.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateBlockContext, scale));
        state.set_initial_debug_information(
            c"CreateBlockContext".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2928,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let scope_info = cast!(self, self.load_constant_pool_entry_at_operand_index(0), Object, ScopeInfo);
        let context = self.get_context();
        self.set_accumulator(self.call_runtime_with_arg_2::<Object, ScopeInfo>(
            FunctionId::PushBlockContext,
            TNode::from_t_node_context(context),
            scope_info,
        ));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // create_block_context <index>
        //
        // Creates a new block context with the scope info constant at |index|.
    }
}

impl rt::Destroy for CreateBlockContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateBlockContextAssembler) { CreateBlockContextAssembler::destroy(&*this) }
}

/// create_catch_context <exception> <scope_info_idx>
///
/// Creates a new context for a catch block with the |exception| in a register
/// and the ScopeInfo at |scope_info_idx|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateCatchContextAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateCatchContextAssembler, base: InterpreterAssembler);

impl CreateCatchContextAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // create_catch_context <exception> <scope_info_idx>
        //
        // Creates a new context for a catch block with the |exception| in a register
        // and the ScopeInfo at |scope_info_idx|.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateCatchContext, scale));
        state.set_initial_debug_information(
            c"CreateCatchContext".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2939,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let exception = self.load_register_at_operand_index(0);
        let scope_info = cast!(self, self.load_constant_pool_entry_at_operand_index(1), Object, ScopeInfo);
        let context = self.get_context();
        self.set_accumulator(self.call_runtime_t_node_object::<ScopeInfo>(
            FunctionId::PushCatchContext,
            TNode::from_t_node_context(context),
            exception,
            scope_info,
        ));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // create_catch_context <exception> <scope_info_idx>
        //
        // Creates a new context for a catch block with the |exception| in a register
        // and the ScopeInfo at |scope_info_idx|.
    }
}

impl rt::Destroy for CreateCatchContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateCatchContextAssembler) { CreateCatchContextAssembler::destroy(&*this) }
}

/// CreateFunctionContext <scope_info_idx> <slots>
///
/// Creates a new context with number of |slots| for the function closure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateFunctionContextAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateFunctionContextAssembler, base: InterpreterAssembler);

impl CreateFunctionContextAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // CreateFunctionContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for the function closure.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateFunctionContext, scale));
        state.set_initial_debug_information(
            c"CreateFunctionContext".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2951,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let scope_info_idx = self.bytecode_operand_constant_pool_index(0);
        let scope_info = cast!(
            self,
            self.load_constant_pool_entry(TNode::from_t_node_uint_ptr_t(scope_info_idx)),
            Object,
            ScopeInfo
        );
        let slots = self.bytecode_operand_u_imm(1);
        let context = self.get_context();
        rt::object!(constructor_assembler = ConstructorBuiltinsAssembler::construct(self.state()));
        self.set_accumulator(TNode::from_t_node_context(constructor_assembler.fast_new_function_context(
            scope_info,
            slots,
            context,
            ScopeType::FUNCTION_SCOPE,
            ContextMode::NoContextCells,
        )));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // CreateFunctionContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for the function closure.
    }
}

impl rt::Destroy for CreateFunctionContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateFunctionContextAssembler) { CreateFunctionContextAssembler::destroy(&*this) }
}

/// CreateFunctionContext <scope_info_idx> <slots>
///
/// Creates a new context with number of |slots| for the function closure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateFunctionContextWithCellsAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateFunctionContextWithCellsAssembler, base: InterpreterAssembler);

impl CreateFunctionContextWithCellsAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // CreateFunctionContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for the function closure.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateFunctionContextWithCells, scale));
        state.set_initial_debug_information(
            c"CreateFunctionContextWithCells".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2966,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let scope_info_idx = self.bytecode_operand_constant_pool_index(0);
        let scope_info = cast!(
            self,
            self.load_constant_pool_entry(TNode::from_t_node_uint_ptr_t(scope_info_idx)),
            Object,
            ScopeInfo
        );
        let slots = self.bytecode_operand_u_imm(1);
        let context = self.get_context();
        rt::object!(constructor_assembler = ConstructorBuiltinsAssembler::construct(self.state()));
        self.set_accumulator(TNode::from_t_node_context(constructor_assembler.fast_new_function_context(
            scope_info,
            slots,
            context,
            ScopeType::FUNCTION_SCOPE,
            ContextMode::HasContextCells,
        )));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // CreateFunctionContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for the function closure.
    }
}

impl rt::Destroy for CreateFunctionContextWithCellsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateFunctionContextWithCellsAssembler) {
        CreateFunctionContextWithCellsAssembler::destroy(&*this)
    }
}

/// create_eval_context <scope_info_idx> <slots>
///
/// Creates a new context with number of |slots| for an eval closure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEvalContextAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateEvalContextAssembler, base: InterpreterAssembler);

impl CreateEvalContextAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // create_eval_context <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for an eval closure.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateEvalContext, scale));
        state.set_initial_debug_information(
            c"CreateEvalContext".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2981,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let scope_info_idx = self.bytecode_operand_constant_pool_index(0);
        let scope_info = cast!(
            self,
            self.load_constant_pool_entry(TNode::from_t_node_uint_ptr_t(scope_info_idx)),
            Object,
            ScopeInfo
        );
        let slots = self.bytecode_operand_u_imm(1);
        let context = self.get_context();
        rt::object!(constructor_assembler = ConstructorBuiltinsAssembler::construct(self.state()));
        self.set_accumulator(TNode::from_t_node_context(constructor_assembler.fast_new_function_context(
            scope_info,
            slots,
            context,
            ScopeType::EVAL_SCOPE,
            ContextMode::NoContextCells,
        )));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // create_eval_context <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for an eval closure.
    }
}

impl rt::Destroy for CreateEvalContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateEvalContextAssembler) { CreateEvalContextAssembler::destroy(&*this) }
}

/// create_with_context <register> <scope_info_idx>
///
/// Creates a new context with the ScopeInfo at |scope_info_idx| for a
/// with-statement with the object in |register|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateWithContextAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateWithContextAssembler, base: InterpreterAssembler);

impl CreateWithContextAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // create_with_context <register> <scope_info_idx>
        //
        // Creates a new context with the ScopeInfo at |scope_info_idx| for a
        // with-statement with the object in |register|.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateWithContext, scale));
        state.set_initial_debug_information(
            c"CreateWithContext".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            2996,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.load_register_at_operand_index(0);
        let scope_info = cast!(self, self.load_constant_pool_entry_at_operand_index(1), Object, ScopeInfo);
        let context = self.get_context();
        self.set_accumulator(self.call_runtime_t_node_object::<ScopeInfo>(
            FunctionId::PushWithContext,
            TNode::from_t_node_context(context),
            object,
            scope_info,
        ));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // create_with_context <register> <scope_info_idx>
        //
        // Creates a new context with the ScopeInfo at |scope_info_idx| for a
        // with-statement with the object in |register|.
    }
}

impl rt::Destroy for CreateWithContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateWithContextAssembler) { CreateWithContextAssembler::destroy(&*this) }
}

/// CreateMappedArguments
///
/// Creates a new mapped arguments object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateMappedArgumentsAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateMappedArgumentsAssembler, base: InterpreterAssembler);

impl CreateMappedArgumentsAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // CreateMappedArguments
        //
        // Creates a new mapped arguments object.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateMappedArguments, scale));
        state.set_initial_debug_information(
            c"CreateMappedArguments".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3008,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let closure = self.load_function_closure();
        let context = self.get_context();
        rt::object!(
            if_duplicate_parameters = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_not_duplicate_parameters =
                CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        // Check if function has duplicate parameters.
        // TODO(rmcilroy): Remove this check when FastNewSloppyArgumentsStub supports
        // duplicate parameters.
        let shared_info = self.load_object_field_as::<SharedFunctionInfo, MachineTypeOf_2<SharedFunctionInfo>>(
            TNode::from_t_node_js_function(closure),
            offset_of!(JSFunction, shared_function_info) as i32,
        );
        let flags = self.load_object_field_as_2::<Uint32T>(
            TNode::from_t_node_shared_function_info(shared_info),
            offset_of!(SharedFunctionInfo, flags) as i32,
        );
        let has_duplicate_parameters =
            self.is_set_word32::<{ <BitField<bool, 11, 1>>::MASK_BOOL }>(TNode::from_t_node_uint32_t(flags));
        self.branch_integral_t(
            TNode::from_t_node(has_duplicate_parameters),
            if_duplicate_parameters,
            if_not_duplicate_parameters,
            BranchHint::None,
        );
        self.bind(if_not_duplicate_parameters);
        let result = TNode::<JSObject>::from_t_node_js_arguments_object(
            self.base_torque_generated_exported_macros_assembler.EmitFastNewSloppyArguments(context, closure),
        );
        self.set_accumulator(TNode::from_t_node_js_object(result));
        self.dispatch();
        self.bind(if_duplicate_parameters);
        let result = self.call_runtime_with_arg_2::<Object, JSFunction>(
            FunctionId::NewSloppyArguments,
            TNode::from_t_node_context(context),
            closure,
        );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // CreateMappedArguments
        //
        // Creates a new mapped arguments object.
    }
}

impl rt::Destroy for CreateMappedArgumentsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateMappedArgumentsAssembler) { CreateMappedArgumentsAssembler::destroy(&*this) }
}

/// CreateUnmappedArguments
///
/// Creates a new unmapped arguments object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateUnmappedArgumentsAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateUnmappedArgumentsAssembler, base: InterpreterAssembler);

impl CreateUnmappedArgumentsAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // CreateUnmappedArguments
        //
        // Creates a new unmapped arguments object.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateUnmappedArguments, scale));
        state.set_initial_debug_information(
            c"CreateUnmappedArguments".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3046,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        let closure = self.load_function_closure();
        rt::local!(builtins_assembler = TorqueGeneratedExportedMacrosAssembler::construct(self.state()));
        let result = TNode::<JSObject>::from_t_node_js_arguments_object(
            builtins_assembler.EmitFastNewStrictArguments(context, closure),
        );
        self.set_accumulator(TNode::from_t_node_js_object(result));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // CreateUnmappedArguments
        //
        // Creates a new unmapped arguments object.
    }
}

impl rt::Destroy for CreateUnmappedArgumentsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateUnmappedArgumentsAssembler) { CreateUnmappedArgumentsAssembler::destroy(&*this) }
}

/// CreateRestParameter
///
/// Creates a new rest parameter array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateRestParameterAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(CreateRestParameterAssembler, base: InterpreterAssembler);

impl CreateRestParameterAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // CreateRestParameter
        //
        // Creates a new rest parameter array.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateRestParameter, scale));
        state.set_initial_debug_information(
            c"CreateRestParameter".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3059,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let closure = self.load_function_closure();
        let context = self.get_context();
        rt::local!(builtins_assembler = TorqueGeneratedExportedMacrosAssembler::construct(self.state()));
        let result =
            TNode::<JSObject>::from_t_node_js_array(builtins_assembler.EmitFastNewRestArguments(context, closure));
        self.set_accumulator(TNode::from_t_node_js_object(result));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // CreateRestParameter
        //
        // Creates a new rest parameter array.
    }
}

impl rt::Destroy for CreateRestParameterAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateRestParameterAssembler) { CreateRestParameterAssembler::destroy(&*this) }
}

/// SetPendingMessage
///
/// Sets the pending message to the value in the accumulator, and returns the
/// previous pending message in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPendingMessageAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(SetPendingMessageAssembler, base: InterpreterAssembler);

impl SetPendingMessageAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // SetPendingMessage
        //
        // Sets the pending message to the value in the accumulator, and returns the
        // previous pending message in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::SetPendingMessage, scale));
        state.set_initial_debug_information(
            c"SetPendingMessage".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3073,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let previous_message = TNode::<HeapObject>::from_t_node_the_hole_union(self.get_pending_message());
        self.set_pending_message(cast!(self, self.get_accumulator(), Object, Union<TheHole, JSMessageObject>));
        self.set_accumulator(TNode::from_t_node_heap_object(previous_message));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // SetPendingMessage
        //
        // Sets the pending message to the value in the accumulator, and returns the
        // previous pending message in the accumulator.
    }
}

impl rt::Destroy for SetPendingMessageAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPendingMessageAssembler) { SetPendingMessageAssembler::destroy(&*this) }
}

/// Throw
///
/// Throws the exception in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ThrowAssembler, base: InterpreterAssembler);

impl ThrowAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Throw
        //
        // Throws the exception in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Throw, scale));
        state.set_initial_debug_information(c"Throw".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 3083);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let exception = self.get_accumulator();
        let context = self.get_context();
        self.call_runtime_with_arg::<Object>(FunctionId::Throw, TNode::from_t_node_context(context), exception);
        // We shouldn't ever return from a throw.
        self.abort(AbortReason::UnexpectedReturnFromThrow);
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Throw
        //
        // Throws the exception in the accumulator.
    }
}

impl rt::Destroy for ThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowAssembler) { ThrowAssembler::destroy(&*this) }
}

/// ReThrow
///
/// Re-throws the exception in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReThrowAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ReThrowAssembler, base: InterpreterAssembler);

impl ReThrowAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ReThrow
        //
        // Re-throws the exception in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::ReThrow, scale));
        state.set_initial_debug_information(
            c"ReThrow".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3095,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let exception = self.get_accumulator();
        let context = self.get_context();
        self.call_runtime_with_arg::<Object>(FunctionId::ReThrow, TNode::from_t_node_context(context), exception);
        // We shouldn't ever return from a throw.
        self.abort(AbortReason::UnexpectedReturnFromThrow);
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ReThrow
        //
        // Re-throws the exception in the accumulator.
    }
}

impl rt::Destroy for ReThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReThrowAssembler) { ReThrowAssembler::destroy(&*this) }
}

/// Abort <abort_reason>
///
/// Aborts execution (via a call to the runtime function).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(AbortAssembler, base: InterpreterAssembler);

impl AbortAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Abort <abort_reason>
        //
        // Aborts execution (via a call to the runtime function).
        rt::object!(assembler = Self::construct(state, Bytecode::Abort, scale));
        state.set_initial_debug_information(c"Abort".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 3107);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let reason = self.bytecode_operand_abort_reason(0);
        self.call_runtime_with_arg_2::<Object, Smi>(
            FunctionId::Abort,
            TNode::from_t_node_smi(self.no_context_constant()),
            self.smi_from_uint32(reason),
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Abort <abort_reason>
        //
        // Aborts execution (via a call to the runtime function).
    }
}

impl rt::Destroy for AbortAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbortAssembler) { AbortAssembler::destroy(&*this) }
}

/// Return
///
/// Return the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ReturnAssembler, base: InterpreterAssembler);

impl ReturnAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Return
        //
        // Return the value in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Return, scale));
        state.set_initial_debug_information(c"Return".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 3116);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let accumulator = self.get_accumulator();
        self.return_(accumulator);
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Return
        //
        // Return the value in the accumulator.
    }
}

impl rt::Destroy for ReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnAssembler) { ReturnAssembler::destroy(&*this) }
}

/// ThrowReferenceErrorIfTdzHole <variable_name>
///
/// Throws an exception if the value in the accumulator is TdzHole.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowReferenceErrorIfTdzHoleAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ThrowReferenceErrorIfTdzHoleAssembler, base: InterpreterAssembler);

impl ThrowReferenceErrorIfTdzHoleAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ThrowReferenceErrorIfTdzHole <variable_name>
        //
        // Throws an exception if the value in the accumulator is TdzHole.
        rt::object!(assembler = Self::construct(state, Bytecode::ThrowReferenceErrorIfTdzHole, scale));
        state.set_initial_debug_information(
            c"ThrowReferenceErrorIfTdzHole".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3124,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        rt::object!(throw_error = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(value),
                TNode::from_t_node_tdz_hole(self.tdz_hole_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1064_VALUE.p() }),
            )),
            throw_error,
            GotoHint::None,
        );
        self.dispatch();
        self.bind(throw_error);
        let name = cast!(self, self.load_constant_pool_entry_at_operand_index(0), Object, Name);
        self.call_runtime_with_arg_2::<Object, Name>(
            FunctionId::ThrowAccessedUninitializedVariable,
            TNode::from_t_node_context(self.get_context()),
            name,
        );
        // We shouldn't ever return from a throw.
        self.abort(AbortReason::UnexpectedReturnFromThrow);
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ThrowReferenceErrorIfTdzHole <variable_name>
        //
        // Throws an exception if the value in the accumulator is TdzHole.
    }
}

impl rt::Destroy for ThrowReferenceErrorIfTdzHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowReferenceErrorIfTdzHoleAssembler) {
        ThrowReferenceErrorIfTdzHoleAssembler::destroy(&*this)
    }
}

/// ThrowSuperNotCalledIfTdzHole
///
/// Throws an exception if the value in the accumulator is TdzHole.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowSuperNotCalledIfTdzHoleAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ThrowSuperNotCalledIfTdzHoleAssembler, base: InterpreterAssembler);

impl ThrowSuperNotCalledIfTdzHoleAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ThrowSuperNotCalledIfTdzHole
        //
        // Throws an exception if the value in the accumulator is TdzHole.
        rt::object!(assembler = Self::construct(state, Bytecode::ThrowSuperNotCalledIfTdzHole, scale));
        state.set_initial_debug_information(
            c"ThrowSuperNotCalledIfTdzHole".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3148,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        rt::object!(throw_error = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(value),
                TNode::from_t_node_tdz_hole(self.tdz_hole_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_261_VALUE.p() }),
            )),
            throw_error,
            GotoHint::None,
        );
        self.dispatch();
        self.bind(throw_error);
        self.call_runtime::<Object>(FunctionId::ThrowSuperNotCalled, TNode::from_t_node_context(self.get_context()));
        // We shouldn't ever return from a throw.
        self.abort(AbortReason::UnexpectedReturnFromThrow);
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ThrowSuperNotCalledIfTdzHole
        //
        // Throws an exception if the value in the accumulator is TdzHole.
    }
}

impl rt::Destroy for ThrowSuperNotCalledIfTdzHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowSuperNotCalledIfTdzHoleAssembler) {
        ThrowSuperNotCalledIfTdzHoleAssembler::destroy(&*this)
    }
}

/// ThrowSuperAlreadyCalledIfNotTdzHole
///
/// Throws SuperAlreadyCalled exception if the value in the accumulator is not
/// TdzHole.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowSuperAlreadyCalledIfNotTdzHoleAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ThrowSuperAlreadyCalledIfNotTdzHoleAssembler, base: InterpreterAssembler);

impl ThrowSuperAlreadyCalledIfNotTdzHoleAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ThrowSuperAlreadyCalledIfNotTdzHole
        //
        // Throws SuperAlreadyCalled exception if the value in the accumulator is not
        // TdzHole.
        rt::object!(assembler = Self::construct(state, Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole, scale));
        state.set_initial_debug_information(
            c"ThrowSuperAlreadyCalledIfNotTdzHole".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3171,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let value = self.get_accumulator();
        rt::object!(throw_error = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        self.goto_if(
            TNode::from_t_node(self.tagged_not_equal(
                TNode::from_t_node_object(value),
                TNode::from_t_node_tdz_hole(self.tdz_hole_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_408_VALUE.p() }),
            )),
            throw_error,
            GotoHint::None,
        );
        self.dispatch();
        self.bind(throw_error);
        self.call_runtime::<Object>(
            FunctionId::ThrowSuperAlreadyCalledError,
            TNode::from_t_node_context(self.get_context()),
        );
        // We shouldn't ever return from a throw.
        self.abort(AbortReason::UnexpectedReturnFromThrow);
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ThrowSuperAlreadyCalledIfNotTdzHole
        //
        // Throws SuperAlreadyCalled exception if the value in the accumulator is not
        // TdzHole.
    }
}

impl rt::Destroy for ThrowSuperAlreadyCalledIfNotTdzHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowSuperAlreadyCalledIfNotTdzHoleAssembler) {
        ThrowSuperAlreadyCalledIfNotTdzHoleAssembler::destroy(&*this)
    }
}

/// ThrowIfNotSuperConstructor <constructor>
///
/// Throws an exception if the value in |constructor| is not in fact a
/// constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowIfNotSuperConstructorAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ThrowIfNotSuperConstructorAssembler, base: InterpreterAssembler);

impl ThrowIfNotSuperConstructorAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ThrowIfNotSuperConstructor <constructor>
        //
        // Throws an exception if the value in |constructor| is not in fact a
        // constructor.
        rt::object!(assembler = Self::construct(state, Bytecode::ThrowIfNotSuperConstructor, scale));
        state.set_initial_debug_information(
            c"ThrowIfNotSuperConstructor".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3194,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let constructor = cast!(self, self.load_register_at_operand_index(0), Object, HeapObject);
        let context = self.get_context();
        rt::object!(
            is_not_constructor = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred)
        );
        let constructor_map = self.load_map(constructor);
        self.goto_if_not(
            TNode::from_t_node(self.is_constructor_map(constructor_map)),
            is_not_constructor,
            GotoHint::None,
        );
        self.dispatch();
        self.bind(is_not_constructor);
        let function = self.load_function_closure();
        self.call_runtime_with_2_args_2::<Object, HeapObject, JSFunction>(
            FunctionId::ThrowNotSuperConstructor,
            TNode::from_t_node_context(context),
            constructor,
            function,
        );
        // We shouldn't ever return from a throw.
        self.abort(AbortReason::UnexpectedReturnFromThrow);
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ThrowIfNotSuperConstructor <constructor>
        //
        // Throws an exception if the value in |constructor| is not in fact a
        // constructor.
    }
}

impl rt::Destroy for ThrowIfNotSuperConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowIfNotSuperConstructorAssembler) {
        ThrowIfNotSuperConstructorAssembler::destroy(&*this)
    }
}

/// find_non_default_constructor_or_construct <this_function> <new_target> <output>
///
/// Walks the prototype chain from <this_function>'s super ctor until we see a
/// non-default ctor. If the walk ends at a default base ctor, creates an
/// instance and stores it in <output[1]> and stores true into output[0].
/// Otherwise, stores the first non-default ctor into <output[1]> and false into
/// <output[0]>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindNonDefaultConstructorOrConstructAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(FindNonDefaultConstructorOrConstructAssembler, base: InterpreterAssembler);

impl FindNonDefaultConstructorOrConstructAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // find_non_default_constructor_or_construct <this_function> <new_target> <output>
        //
        // Walks the prototype chain from <this_function>'s super ctor until we see a
        // non-default ctor. If the walk ends at a default base ctor, creates an
        // instance and stores it in <output[1]> and stores true into output[0].
        // Otherwise, stores the first non-default ctor into <output[1]> and false into
        // <output[0]>.
        rt::object!(assembler = Self::construct(state, Bytecode::FindNonDefaultConstructorOrConstruct, scale));
        state.set_initial_debug_information(
            c"FindNonDefaultConstructorOrConstruct".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3221,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            constructor = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.p().cast())
        );
        rt::object!(
            found_default_base_ctor = CodeAssemblerLabel::construct_with_merged_variable(
                self.p().cast(),
                constructor.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            found_something_else = CodeAssemblerLabel::construct_with_merged_variable(
                self.p().cast(),
                constructor.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let this_function = cast!(self, self.load_register_at_operand_index(0), Object, JSFunction);
        self.find_non_default_constructor(this_function, constructor, found_default_base_ctor, found_something_else);
        self.bind(found_default_base_ctor);
        // Create an object directly, without calling the default base ctor.
        let new_target = self.load_register_at_operand_index(1);
        let instance = self.call_builtin_with_2_args::<Object, Object, Object>(
            builtin::FastNewObject,
            TNode::from_t_node_context(context),
            constructor.value(),
            new_target,
        );
        self.store_register_pair_at_operand_index(TNode::from_t_node_true_read_only(self.true_constant()), instance, 2);
        self.dispatch();
        self.bind(found_something_else);
        // Not a base ctor (or bailed out).
        self.store_register_pair_at_operand_index(
            TNode::from_t_node_false_read_only(self.false_constant()),
            constructor.value(),
            2,
        );
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // find_non_default_constructor_or_construct <this_function> <new_target> <output>
        //
        // Walks the prototype chain from <this_function>'s super ctor until we see a
        // non-default ctor. If the walk ends at a default base ctor, creates an
        // instance and stores it in <output[1]> and stores true into output[0].
        // Otherwise, stores the first non-default ctor into <output[1]> and false into
        // <output[0]>.
    }
}

impl rt::Destroy for FindNonDefaultConstructorOrConstructAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FindNonDefaultConstructorOrConstructAssembler) {
        FindNonDefaultConstructorOrConstructAssembler::destroy(&*this)
    }
}

/// Debugger
///
/// Call runtime to handle debugger statement.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebuggerAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DebuggerAssembler, base: InterpreterAssembler);

impl DebuggerAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Debugger
        //
        // Call runtime to handle debugger statement.
        rt::object!(assembler = Self::construct(state, Bytecode::Debugger, scale));
        state.set_initial_debug_information(
            c"Debugger".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3254,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        let result =
            self.call_runtime::<Object>(FunctionId::HandleDebuggerStatement, TNode::from_t_node_context(context));
        self.clobber_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Debugger
        //
        // Call runtime to handle debugger statement.
    }
}

impl rt::Destroy for DebuggerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebuggerAssembler) { DebuggerAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak0Assembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DebugBreak0Assembler, base: InterpreterAssembler);

impl DebugBreak0Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak0, scale));
        state.set_initial_debug_information(
            c"DebugBreak0".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3276,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        let accumulator = self.get_accumulator();
        let result_pair = self.call_runtime_with_arg::<PairT<Object, Smi>>(
            FunctionId::DebugBreakOnBytecode,
            TNode::from_t_node_context(context),
            accumulator,
        );
        let return_value = self.projection::<0, Object, Smi, Object>(result_pair);
        let original_bytecode = self.smi_untag(self.projection::<1, Object, Smi, Smi>(result_pair));
        self.set_accumulator(return_value);
        self.dispatch_to_bytecode_with_optional_star_lookahead(TNode::from_t_node_int_ptr_t(original_bytecode));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak1Assembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DebugBreak1Assembler, base: InterpreterAssembler);

impl DebugBreak1Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak1, scale));
        state.set_initial_debug_information(
            c"DebugBreak1".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3276,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        let accumulator = self.get_accumulator();
        let result_pair = self.call_runtime_with_arg::<PairT<Object, Smi>>(
            FunctionId::DebugBreakOnBytecode,
            TNode::from_t_node_context(context),
            accumulator,
        );
        let return_value = self.projection::<0, Object, Smi, Object>(result_pair);
        let original_bytecode = self.smi_untag(self.projection::<1, Object, Smi, Smi>(result_pair));
        self.set_accumulator(return_value);
        self.dispatch_to_bytecode_with_optional_star_lookahead(TNode::from_t_node_int_ptr_t(original_bytecode));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak2Assembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DebugBreak2Assembler, base: InterpreterAssembler);

impl DebugBreak2Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak2, scale));
        state.set_initial_debug_information(
            c"DebugBreak2".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3276,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        let accumulator = self.get_accumulator();
        let result_pair = self.call_runtime_with_arg::<PairT<Object, Smi>>(
            FunctionId::DebugBreakOnBytecode,
            TNode::from_t_node_context(context),
            accumulator,
        );
        let return_value = self.projection::<0, Object, Smi, Object>(result_pair);
        let original_bytecode = self.smi_untag(self.projection::<1, Object, Smi, Smi>(result_pair));
        self.set_accumulator(return_value);
        self.dispatch_to_bytecode_with_optional_star_lookahead(TNode::from_t_node_int_ptr_t(original_bytecode));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak3Assembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DebugBreak3Assembler, base: InterpreterAssembler);

impl DebugBreak3Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak3, scale));
        state.set_initial_debug_information(
            c"DebugBreak3".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3276,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        let accumulator = self.get_accumulator();
        let result_pair = self.call_runtime_with_arg::<PairT<Object, Smi>>(
            FunctionId::DebugBreakOnBytecode,
            TNode::from_t_node_context(context),
            accumulator,
        );
        let return_value = self.projection::<0, Object, Smi, Object>(result_pair);
        let original_bytecode = self.smi_untag(self.projection::<1, Object, Smi, Smi>(result_pair));
        self.set_accumulator(return_value);
        self.dispatch_to_bytecode_with_optional_star_lookahead(TNode::from_t_node_int_ptr_t(original_bytecode));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak4Assembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DebugBreak4Assembler, base: InterpreterAssembler);

impl DebugBreak4Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak4, scale));
        state.set_initial_debug_information(
            c"DebugBreak4".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3276,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        let accumulator = self.get_accumulator();
        let result_pair = self.call_runtime_with_arg::<PairT<Object, Smi>>(
            FunctionId::DebugBreakOnBytecode,
            TNode::from_t_node_context(context),
            accumulator,
        );
        let return_value = self.projection::<0, Object, Smi, Object>(result_pair);
        let original_bytecode = self.smi_untag(self.projection::<1, Object, Smi, Smi>(result_pair));
        self.set_accumulator(return_value);
        self.dispatch_to_bytecode_with_optional_star_lookahead(TNode::from_t_node_int_ptr_t(original_bytecode));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak5Assembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DebugBreak5Assembler, base: InterpreterAssembler);

impl DebugBreak5Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak5, scale));
        state.set_initial_debug_information(
            c"DebugBreak5".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3276,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        let accumulator = self.get_accumulator();
        let result_pair = self.call_runtime_with_arg::<PairT<Object, Smi>>(
            FunctionId::DebugBreakOnBytecode,
            TNode::from_t_node_context(context),
            accumulator,
        );
        let return_value = self.projection::<0, Object, Smi, Object>(result_pair);
        let original_bytecode = self.smi_untag(self.projection::<1, Object, Smi, Smi>(result_pair));
        self.set_accumulator(return_value);
        self.dispatch_to_bytecode_with_optional_star_lookahead(TNode::from_t_node_int_ptr_t(original_bytecode));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak6Assembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DebugBreak6Assembler, base: InterpreterAssembler);

impl DebugBreak6Assembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak6, scale));
        state.set_initial_debug_information(
            c"DebugBreak6".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3276,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        let accumulator = self.get_accumulator();
        let result_pair = self.call_runtime_with_arg::<PairT<Object, Smi>>(
            FunctionId::DebugBreakOnBytecode,
            TNode::from_t_node_context(context),
            accumulator,
        );
        let return_value = self.projection::<0, Object, Smi, Object>(result_pair);
        let original_bytecode = self.smi_untag(self.projection::<1, Object, Smi, Smi>(result_pair));
        self.set_accumulator(return_value);
        self.dispatch_to_bytecode_with_optional_star_lookahead(TNode::from_t_node_int_ptr_t(original_bytecode));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreakExtraWideAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DebugBreakExtraWideAssembler, base: InterpreterAssembler);

impl DebugBreakExtraWideAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreakExtraWide, scale));
        state.set_initial_debug_information(
            c"DebugBreakExtraWide".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3276,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        let accumulator = self.get_accumulator();
        let result_pair = self.call_runtime_with_arg::<PairT<Object, Smi>>(
            FunctionId::DebugBreakOnBytecode,
            TNode::from_t_node_context(context),
            accumulator,
        );
        let return_value = self.projection::<0, Object, Smi, Object>(result_pair);
        let original_bytecode = self.smi_untag(self.projection::<1, Object, Smi, Smi>(result_pair));
        self.set_accumulator(return_value);
        self.dispatch_to_bytecode_with_optional_star_lookahead(TNode::from_t_node_int_ptr_t(original_bytecode));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreakWideAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(DebugBreakWideAssembler, base: InterpreterAssembler);

impl DebugBreakWideAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreakWide, scale));
        state.set_initial_debug_information(
            c"DebugBreakWide".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3276,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let context = self.get_context();
        let accumulator = self.get_accumulator();
        let result_pair = self.call_runtime_with_arg::<PairT<Object, Smi>>(
            FunctionId::DebugBreakOnBytecode,
            TNode::from_t_node_context(context),
            accumulator,
        );
        let return_value = self.projection::<0, Object, Smi, Object>(result_pair);
        let original_bytecode = self.smi_untag(self.projection::<1, Object, Smi, Smi>(result_pair));
        self.set_accumulator(return_value);
        self.dispatch_to_bytecode_with_optional_star_lookahead(TNode::from_t_node_int_ptr_t(original_bytecode));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }
}

impl DebugBreak0Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
    }
}

impl DebugBreak1Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
    }
}

impl DebugBreak2Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
    }
}

impl DebugBreak3Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
    }
}

impl DebugBreak4Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
    }
}

impl DebugBreak5Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
    }
}

impl DebugBreak6Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
    }
}

impl DebugBreakExtraWideAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
    }
}

impl DebugBreakWideAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
    }
}

impl rt::Destroy for DebugBreak0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak0Assembler) { DebugBreak0Assembler::destroy(&*this) }
}

impl rt::Destroy for DebugBreak1Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak1Assembler) { DebugBreak1Assembler::destroy(&*this) }
}

impl rt::Destroy for DebugBreak2Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak2Assembler) { DebugBreak2Assembler::destroy(&*this) }
}

impl rt::Destroy for DebugBreak3Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak3Assembler) { DebugBreak3Assembler::destroy(&*this) }
}

impl rt::Destroy for DebugBreak4Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak4Assembler) { DebugBreak4Assembler::destroy(&*this) }
}

impl rt::Destroy for DebugBreak5Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak5Assembler) { DebugBreak5Assembler::destroy(&*this) }
}

impl rt::Destroy for DebugBreak6Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak6Assembler) { DebugBreak6Assembler::destroy(&*this) }
}

impl rt::Destroy for DebugBreakExtraWideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreakExtraWideAssembler) { DebugBreakExtraWideAssembler::destroy(&*this) }
}

impl rt::Destroy for DebugBreakWideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreakWideAssembler) { DebugBreakWideAssembler::destroy(&*this) }
}

/// inc_block_counter <slot>
///
/// Increment the execution count for the given slot. Used for block code
/// coverage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncBlockCounterAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(IncBlockCounterAssembler, base: InterpreterAssembler);

impl IncBlockCounterAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // inc_block_counter <slot>
        //
        // Increment the execution count for the given slot. Used for block code
        // coverage.
        rt::object!(assembler = Self::construct(state, Bytecode::IncBlockCounter, scale));
        state.set_initial_debug_information(
            c"IncBlockCounter".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3283,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let closure = self.load_function_closure();
        let coverage_array_slot = self.bytecode_operand_coverage_slot_smi(0);
        let context = self.get_context();
        self.call_builtin_with_2_args::<Object, JSFunction, Smi>(
            builtin::IncBlockCounter,
            TNode::from_t_node_context(context),
            closure,
            coverage_array_slot,
        );
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // inc_block_counter <slot>
        //
        // Increment the execution count for the given slot. Used for block code
        // coverage.
    }
}

impl rt::Destroy for IncBlockCounterAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncBlockCounterAssembler) { IncBlockCounterAssembler::destroy(&*this) }
}

/// for_in_enumerate <receiver>
///
/// Enumerates the enumerable keys of the |receiver| and either returns the
/// map of the |receiver| if it has a usable enum cache or a fixed array
/// with the keys to enumerate in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInEnumerateAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ForInEnumerateAssembler, base: InterpreterAssembler);

impl ForInEnumerateAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // for_in_enumerate <receiver>
        //
        // Enumerates the enumerable keys of the |receiver| and either returns the
        // map of the |receiver| if it has a usable enum cache or a fixed array
        // with the keys to enumerate in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::ForInEnumerate, scale));
        state.set_initial_debug_information(
            c"ForInEnumerate".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3298,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let receiver = cast!(self, self.load_register_at_operand_index(0), Object, JSReceiver);
        let context = self.get_context();
        rt::object!(if_empty = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_runtime = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        let receiver_map = self.check_enum_cache(receiver, if_empty, if_runtime);
        self.set_accumulator(TNode::from_t_node_map(receiver_map));
        self.dispatch();
        self.bind(if_empty);
        let result = TNode::from_t_node_read_only(self.empty_fixed_array_constant());
        self.set_accumulator(TNode::from_t_node_fixed_array(result));
        self.dispatch();
        self.bind(if_runtime);
        let result = self.call_runtime_with_arg_2::<Object, JSReceiver>(
            FunctionId::ForInEnumerate,
            TNode::from_t_node_context(context),
            receiver,
        );
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // for_in_enumerate <receiver>
        //
        // Enumerates the enumerable keys of the |receiver| and either returns the
        // map of the |receiver| if it has a usable enum cache or a fixed array
        // with the keys to enumerate in the accumulator.
    }
}

impl rt::Destroy for ForInEnumerateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInEnumerateAssembler) { ForInEnumerateAssembler::destroy(&*this) }
}

/// ForInPrepare <cache_info_triple>
///
/// Returns state for for..in loop execution based on the enumerator in
/// the accumulator register, which is the result of calling for_in_enumerate
/// on a JSReceiver object.
/// The result is output in registers |cache_info_triple| to
/// |cache_info_triple + 2|, with the registers holding cache_type, cache_array,
/// and cache_length respectively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInPrepareAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ForInPrepareAssembler, base: InterpreterAssembler);

impl ForInPrepareAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ForInPrepare <cache_info_triple>
        //
        // Returns state for for..in loop execution based on the enumerator in
        // the accumulator register, which is the result of calling for_in_enumerate
        // on a JSReceiver object.
        // The result is output in registers |cache_info_triple| to
        // |cache_info_triple + 2|, with the registers holding cache_type, cache_array,
        // and cache_length respectively.
        rt::object!(assembler = Self::construct(state, Bytecode::ForInPrepare, scale));
        state.set_initial_debug_information(
            c"ForInPrepare".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3331,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        // The {enumerator} is either a Map, a FixedArray, or a ForInEnumeratorHolder.
        let enumerator = cast!(self, self.get_accumulator(), Object, HeapObject);
        let vector_index = self.bytecode_operand_feedback_slot(1);
        let maybe_feedback_vector = self.load_feedback_vector();
        let cache_type = enumerator; // Just to clarify the rename.
        let mut cache_array = TNode::<Union<FixedArray, ForInEnumeratorHolder>>::new();
        let mut cache_length = TNode::<Smi>::new();
        self.for_in_prepare(
            enumerator,
            vector_index,
            TNode::from_t_node_feedback_vector_union(maybe_feedback_vector),
            cache_array.p(),
            cache_length.p(),
            UpdateFeedbackMode::OptionalFeedback,
        );
        self.clobber_accumulator(TNode::from_t_node_smi(self.smi_constant_i32(0)));
        self.store_register_triple_at_operand_index(
            TNode::from_t_node_heap_object(cache_type),
            TNode::<Object>::from_t_node_fixed_array_union_object(cache_array),
            TNode::from_t_node_smi(cache_length),
            0,
        );
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ForInPrepare <cache_info_triple>
        //
        // Returns state for for..in loop execution based on the enumerator in
        // the accumulator register, which is the result of calling for_in_enumerate
        // on a JSReceiver object.
        // The result is output in registers |cache_info_triple| to
        // |cache_info_triple + 2|, with the registers holding cache_type, cache_array,
        // and cache_length respectively.
    }
}

impl rt::Destroy for ForInPrepareAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInPrepareAssembler) { ForInPrepareAssembler::destroy(&*this) }
}

/// ForInNext <receiver> <index> <cache_info_pair>
///
/// Returns the next enumerable property in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInNextAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ForInNextAssembler, base: InterpreterAssembler);

impl ForInNextAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ForInNext <receiver> <index> <cache_info_pair>
        //
        // Returns the next enumerable property in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::ForInNext, scale));
        state.set_initial_debug_information(
            c"ForInNext".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3353,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let receiver = cast!(self, self.load_register_at_operand_index(0), Object, JSAnyNotSmi);
        let index = cast!(self, self.load_register_at_operand_index(1), Object, Smi);
        let mut cache_type = TNode::<Object>::new();
        let mut cache_array = TNode::<Object>::new();
        let mut t = self.load_register_pair_at_operand_index(2);
        Ptr::to(&mut tie_with_2_args(cache_type.p(), cache_array.p())).assign_pair(t.p());
        let vector_index = self.bytecode_operand_feedback_slot(3);
        let maybe_feedback_vector = self.load_feedback_vector();
        // Check if the expected map still matches that of the {receiver}. If so,
        // {cache_array} is the enum cache keys FixedArray.
        rt::object!(
            if_fast_enum_cache = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_fast_enum_cache =
                CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        let receiver_map = self.load_map(TNode::from_t_node_js_any_not_smi(receiver));
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(receiver_map),
                TNode::from_t_node_object(cache_type),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1700_VALUE.p() }),
            )),
            if_fast_enum_cache,
            if_not_fast_enum_cache,
            BranchHint::None,
        );
        self.bind(if_fast_enum_cache);
        self.set_accumulator(self.load_fixed_array_element_t_node::<Smi>(
            cast!(self, cache_array, Object, FixedArray),
            index,
            0,
            CheckBounds::Always,
        ));
        self.dispatch();
        self.bind(if_not_fast_enum_cache);
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            var_key = TypedCodeAssemblerVariable::<JSAny>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 }>(
                self.p().cast()
            )
        );
        rt::object!(if_holder = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            if_fixed_array = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(if_slow = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        let instance_type = self.load_instance_type(cast!(self, cache_array, Object, HeapObject));
        self.branch_integral_t(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(instance_type),
                instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32,
            )),
            if_holder,
            if_fixed_array,
            BranchHint::None,
        );
        self.bind(if_holder);
        {
            let holder = cast!(self, cache_array, Object, ForInEnumeratorHolder);
            let elements_length = self.load_object_field_as::<Smi, MachineTypeOfSmi>(
                TNode::from_t_node_for_in_enumerator_holder(holder),
                ObjectTraitsForInEnumeratorHolder::ELEMENTS_LENGTH_OFFSET,
            );
            rt::object!(
                if_elements = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(if_named = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
            rt::object!(
                check_validity = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.smi_less_than(index, elements_length)),
                if_elements,
                if_named,
                BranchHint::None,
            );
            self.bind(if_elements);
            var_key.assign(TNode::<JSAny>::from_t_node_string(self.number_to_string(TNode::from_t_node_smi(index))));
            self.goto(check_validity);
            self.bind(if_named);
            let named_keys = self.load_object_field_as::<FixedArray, MachineTypeOf_2<FixedArray>>(
                TNode::from_t_node_for_in_enumerator_holder(holder),
                ObjectTraitsForInEnumeratorHolder::NAMED_KEYS_OFFSET,
            );
            let named_index = self.smi_sub(index, elements_length);
            var_key.assign(cast!(
                self,
                self.load_fixed_array_element_t_node::<Smi>(named_keys, named_index, 0, CheckBounds::Always),
                Object,
                JSAny
            ));
            self.goto(check_validity);
            self.bind(check_validity);
            rt::object!(
                if_holder_valid = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.check_holder_validity(TNode::from_t_node_js_any_not_smi(receiver), holder)),
                if_holder_valid,
                if_slow,
                BranchHint::None,
            );
            self.bind(if_holder_valid);
            // Record feedback in case the FeedbackVector was lazily allocated
            // inside the loop (after ForInPrepare). This avoids a deopt on OSR
            // or subsequent optimization, because Maglev assumes
            // kEnumCacheKeys/kEnumCacheKeysAndIndices when feedback is missing
            // (kNone). UpdateFeedback only writes to the slot if the feedback
            // value actually changes.
            self.update_feedback_heap_object(
                self.smi_constant_for_in_feedback(ForInFeedback::EnumeratorHolder),
                TNode::from_t_node_feedback_vector_union(maybe_feedback_vector),
                vector_index,
                UpdateFeedbackMode::OptionalFeedback,
            );
            self.set_accumulator(TNode::from_t_node_js_any(var_key.value()));
            self.dispatch();
        }
        self.bind(if_fixed_array);
        var_key.assign(cast!(
            self,
            self.load_fixed_array_element_t_node::<Smi>(
                cast!(self, cache_array, Object, FixedArray),
                index,
                0,
                CheckBounds::Always
            ),
            Object,
            JSAny
        ));
        self.goto(if_slow);
        self.bind(if_slow);
        let result =
            TNode::<Object>::from_t_node_js_any(self.base_torque_generated_exported_macros_assembler.ForInNextSlow(
                self.get_context(),
                vector_index,
                TNode::from_t_node_js_any_not_smi(receiver),
                var_key.value(),
                cache_type,
                maybe_feedback_vector,
                UpdateFeedbackMode::OptionalFeedback,
            ));
        self.set_accumulator(result);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ForInNext <receiver> <index> <cache_info_pair>
        //
        // Returns the next enumerable property in the accumulator.
    }
}

impl rt::Destroy for ForInNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInNextAssembler) { ForInNextAssembler::destroy(&*this) }
}

/// for_in_step <index>
///
/// Increments the loop counter in register |index| and stores the result
/// back into the same register.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInStepAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ForInStepAssembler, base: InterpreterAssembler);

impl ForInStepAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // for_in_step <index>
        //
        // Increments the loop counter in register |index| and stores the result
        // back into the same register.
        rt::object!(assembler = Self::construct(state, Bytecode::ForInStep, scale));
        state.set_initial_debug_information(
            c"ForInStep".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3454,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let index = cast!(self, self.load_register_at_operand_index(0), Object, Smi);
        let one = self.smi_constant_i32(1);
        let result = self.smi_add(index, one);
        self.store_register_at_operand_index(TNode::from_t_node_smi(result), 0);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // for_in_step <index>
        //
        // Increments the loop counter in register |index| and stores the result
        // back into the same register.
    }
}

impl rt::Destroy for ForInStepAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInStepAssembler) { ForInStepAssembler::destroy(&*this) }
}

/// for_of_next <object> <next> <value_done> <call_slot>
///
/// Get the next value of the iterable, or TheHole if done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ForOfNextAssembler, base: InterpreterAssembler);

impl ForOfNextAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // for_of_next <object> <next> <value_done> <call_slot>
        //
        // Get the next value of the iterable, or TheHole if done.
        rt::object!(assembler = Self::construct(state, Bytecode::ForOfNext, scale));
        state.set_initial_debug_information(
            c"ForOfNext".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3465,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let object = self.load_register_at_operand_index(0);
        let next = self.load_register_at_operand_index(1);
        let context = self.get_context();
        let feedback_vector = self.load_feedback_vector();
        let call_slot = self.bytecode_operand_feedback_slot(2);
        self.set_accumulator(TNode::from_t_node_smi_union_smi_t_node(self.for_of_next_helper(
            context,
            object,
            next,
            feedback_vector,
            call_slot,
        )));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // for_of_next <object> <next> <value_done> <call_slot>
        //
        // Get the next value of the iterable, or TheHole if done.
    }
}

impl rt::Destroy for ForOfNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextAssembler) { ForOfNextAssembler::destroy(&*this) }
}

/// GetIterator <object>
///
/// Retrieves the object[Symbol.iterator] method, calls it and stores
/// the result in the accumulator. If the result is not JSReceiver,
/// throw SymbolIteratorInvalid runtime exception.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetIteratorAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(GetIteratorAssembler, base: InterpreterAssembler);

impl GetIteratorAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // GetIterator <object>
        //
        // Retrieves the object[Symbol.iterator] method, calls it and stores
        // the result in the accumulator. If the result is not JSReceiver,
        // throw SymbolIteratorInvalid runtime exception.
        rt::object!(assembler = Self::construct(state, Bytecode::GetIterator, scale));
        state.set_initial_debug_information(
            c"GetIterator".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3483,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let receiver = self.load_register_at_operand_index(0);
        let context = self.get_context();
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        let load_slot = self.bytecode_operand_feedback_slot_tagged_index(1);
        let call_slot = self.bytecode_operand_feedback_slot_tagged_index(2);
        let iterator = self.call_builtin_with_4_args::<Object, Object, TaggedIndex, TaggedIndex, HeapObject>(
            builtin::GetIteratorWithFeedback,
            TNode::from_t_node_context(context),
            receiver,
            load_slot,
            call_slot,
            feedback_vector,
        );
        self.set_accumulator(iterator);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // GetIterator <object>
        //
        // Retrieves the object[Symbol.iterator] method, calls it and stores
        // the result in the accumulator. If the result is not JSReceiver,
        // throw SymbolIteratorInvalid runtime exception.
    }
}

impl rt::Destroy for GetIteratorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetIteratorAssembler) { GetIteratorAssembler::destroy(&*this) }
}

/// array_destructure <reglist> <regcount>
///
/// Destructures the object in the accumulator into registers starting at
/// <reglist>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayDestructureAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ArrayDestructureAssembler, base: InterpreterAssembler);

impl ArrayDestructureAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // array_destructure <reglist> <regcount>
        //
        // Destructures the object in the accumulator into registers starting at
        // <reglist>.
        rt::object!(assembler = Self::construct(state, Bytecode::ArrayDestructure, scale));
        state.set_initial_debug_information(
            c"ArrayDestructure".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3501,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let receiver = self.get_accumulator();
        let context = self.get_context();
        let outputs = self.get_register_list_at_operand_index(0);
        self.call_builtin_with_3_args::<Object, Object, Word32T, IntPtrT>(
            builtin::ArrayDestructure,
            TNode::from_t_node_context(context),
            receiver,
            outputs.reg_count(),
            outputs.base_reg_location(),
        );
        self.clobber_accumulator(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // array_destructure <reglist> <regcount>
        //
        // Destructures the object in the accumulator into registers starting at
        // <reglist>.
    }
}

impl rt::Destroy for ArrayDestructureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayDestructureAssembler) { ArrayDestructureAssembler::destroy(&*this) }
}

/// Wide
///
/// Prefix bytecode indicating next bytecode has wide (16-bit) operands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WideAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(WideAssembler, base: InterpreterAssembler);

impl WideAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Wide
        //
        // Prefix bytecode indicating next bytecode has wide (16-bit) operands.
        rt::object!(assembler = Self::construct(state, Bytecode::Wide, scale));
        state.set_initial_debug_information(c"Wide".p(), c"../../src/interpreter/interpreter-generator.cc".p(), 3515);
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.dispatch_wide(operand_scale::DOUBLE); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Wide
        //
        // Prefix bytecode indicating next bytecode has wide (16-bit) operands.
    }
}

impl rt::Destroy for WideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WideAssembler) { WideAssembler::destroy(&*this) }
}

/// ExtraWide
///
/// Prefix bytecode indicating next bytecode has extra-wide (32-bit) operands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtraWideAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ExtraWideAssembler, base: InterpreterAssembler);

impl ExtraWideAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // ExtraWide
        //
        // Prefix bytecode indicating next bytecode has extra-wide (32-bit) operands.
        rt::object!(assembler = Self::construct(state, Bytecode::ExtraWide, scale));
        state.set_initial_debug_information(
            c"ExtraWide".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3522,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.dispatch_wide(operand_scale::QUADRUPLE); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // ExtraWide
        //
        // Prefix bytecode indicating next bytecode has extra-wide (32-bit) operands.
    }
}

impl rt::Destroy for ExtraWideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExtraWideAssembler) { ExtraWideAssembler::destroy(&*this) }
}

/// Illegal
///
/// An invalid bytecode aborting execution if dispatched.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IllegalAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(IllegalAssembler, base: InterpreterAssembler);

impl IllegalAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // Illegal
        //
        // An invalid bytecode aborting execution if dispatched.
        rt::object!(assembler = Self::construct(state, Bytecode::Illegal, scale));
        state.set_initial_debug_information(
            c"Illegal".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3529,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) { self.abort_with_sandbox_violation(); }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // Illegal
        //
        // An invalid bytecode aborting execution if dispatched.
    }
}

impl rt::Destroy for IllegalAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IllegalAssembler) { IllegalAssembler::destroy(&*this) }
}

/// suspend_generator <generator> <first input register> <register count>
/// <suspend_id>
///
/// Stores the parameters and the register file in the generator. Also stores
/// the current context, |suspend_id|, and the current bytecode offset
/// (for debugging purposes) into the generator. Then, returns the value
/// in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendGeneratorAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(SuspendGeneratorAssembler, base: InterpreterAssembler);

impl SuspendGeneratorAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // suspend_generator <generator> <first input register> <register count>
        // <suspend_id>
        //
        // Stores the parameters and the register file in the generator. Also stores
        // the current context, |suspend_id|, and the current bytecode offset
        // (for debugging purposes) into the generator. Then, returns the value
        // in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::SuspendGenerator, scale));
        state.set_initial_debug_information(
            c"SuspendGenerator".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3538,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let generator = cast!(self, self.load_register_at_operand_index(0), Object, JSGeneratorObject);
        let array = cast!(
            self,
            self.load_object_field(
                TNode::from_t_node_js_generator_object(generator),
                offset_of!(JSGeneratorObject, parameters_and_registers) as i32
            ),
            Object,
            FixedArray
        );
        let context = self.get_context();
        let registers = self.get_register_list_at_operand_index(1);
        let suspend_id = self.bytecode_operand_u_imm_smi(3);
        self.export_parameters_and_register_file(array, registers.p());
        self.store_object_field_object(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, context) as i32,
            TNode::from_t_node_context(context),
        );
        self.store_object_field(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, continuation) as i32,
            suspend_id,
        );
        // Store the bytecode offset in the [input_or_debug_pos] field, to be used by
        // the inspector.
        let offset = self.smi_tag(self.bytecode_offset());
        self.store_object_field(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, input_or_debug_pos) as i32,
            offset,
        );
        self.return_(self.get_accumulator());
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // suspend_generator <generator> <first input register> <register count>
        // <suspend_id>
        //
        // Stores the parameters and the register file in the generator. Also stores
        // the current context, |suspend_id|, and the current bytecode offset
        // (for debugging purposes) into the generator. Then, returns the value
        // in the accumulator.
    }
}

impl rt::Destroy for SuspendGeneratorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SuspendGeneratorAssembler) { SuspendGeneratorAssembler::destroy(&*this) }
}

/// switch_on_generator_state <generator> <table_start> <table_length>
///
/// If |generator| is undefined, falls through. Otherwise, loads the
/// generator's state (overwriting it with GENERATOR_EXECUTING), sets the context
/// to the generator's resume context, and performs state dispatch on the
/// generator's state by looking up the generator state in a jump table in the
/// constant pool, starting at |table_start|, and of length |table_length|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchOnGeneratorStateAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(SwitchOnGeneratorStateAssembler, base: InterpreterAssembler);

impl SwitchOnGeneratorStateAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // switch_on_generator_state <generator> <table_start> <table_length>
        //
        // If |generator| is undefined, falls through. Otherwise, loads the
        // generator's state (overwriting it with GENERATOR_EXECUTING), sets the context
        // to the generator's resume context, and performs state dispatch on the
        // generator's state by looking up the generator state in a jump table in the
        // constant pool, starting at |table_start|, and of length |table_length|.
        rt::object!(assembler = Self::construct(state, Bytecode::SwitchOnGeneratorState, scale));
        state.set_initial_debug_information(
            c"SwitchOnGeneratorState".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3567,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let maybe_generator = self.load_register_at_operand_index(0);
        rt::object!(fallthrough = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(maybe_generator),
                TNode::from_t_node_undefined_read_only(self.undefined_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_878_VALUE.p() }),
            )),
            fallthrough,
            GotoHint::None,
        );
        let generator = cast!(self, maybe_generator, Object, JSGeneratorObject);
        let state = cast!(
            self,
            self.load_object_field(
                TNode::from_t_node_js_generator_object(generator),
                offset_of!(JSGeneratorObject, continuation) as i32
            ),
            Object,
            Smi
        );
        let new_state = self.smi_constant_i32(JSGeneratorObject::GENERATOR_EXECUTING);
        self.store_object_field(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, continuation) as i32,
            new_state,
        );
        let context = cast!(
            self,
            self.load_object_field(
                TNode::from_t_node_js_generator_object(generator),
                offset_of!(JSGeneratorObject, context) as i32
            ),
            Object,
            Context
        );
        self.set_context(context);
        let table_start = self.bytecode_operand_constant_pool_index(1);
        let table_length = self.bytecode_operand_u_imm_word(2);
        // The state must be a Smi.
        let case_value = self.smi_untag(state);
        // When the sandbox is enabled, the generator state must be assumed to be
        // untrusted as it is located inside the sandbox, so validate it here.
        self.fast_check(
            self.uint_ptr_less_than(
                TNode::from_t_node_int_ptr_t(case_value),
                TNode::from_t_node_uint_ptr_t(table_length),
            ),
        );
        let entry = self
            .int_ptr_add_word_t(TNode::from_t_node_uint_ptr_t(table_start), TNode::from_t_node_int_ptr_t(case_value));
        let constant_entry = self.load_constant_pool_entry(entry);
        self.fast_check(self.tagged_is_smi(TNode::from_t_node_object(constant_entry)));
        let relative_jump = self.smi_untag(cast!(self, constant_entry, Object, Smi));
        self.jump(relative_jump);
        self.bind(fallthrough);
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // switch_on_generator_state <generator> <table_start> <table_length>
        //
        // If |generator| is undefined, falls through. Otherwise, loads the
        // generator's state (overwriting it with GENERATOR_EXECUTING), sets the context
        // to the generator's resume context, and performs state dispatch on the
        // generator's state by looking up the generator state in a jump table in the
        // constant pool, starting at |table_start|, and of length |table_length|.
    }
}

impl rt::Destroy for SwitchOnGeneratorStateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SwitchOnGeneratorStateAssembler) { SwitchOnGeneratorStateAssembler::destroy(&*this) }
}

/// resume_generator <generator> <first output register> <register count>
///
/// Imports the register file stored in the generator and marks the generator
/// state as executing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeGeneratorAssembler {
    pub base: InterpreterAssembler,
}

rt::derives!(ResumeGeneratorAssembler, base: InterpreterAssembler);

impl ResumeGeneratorAssembler {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>, scale: OperandScale) {
        // resume_generator <generator> <first output register> <register count>
        //
        // Imports the register file stored in the generator and marks the generator
        // state as executing.
        rt::object!(assembler = Self::construct(state, Bytecode::ResumeGenerator, scale));
        state.set_initial_debug_information(
            c"ResumeGenerator".p(),
            c"../../src/interpreter/interpreter-generator.cc".p(),
            3611,
        );
        assembler.generate_impl();
    }

    pub unsafe fn generate_impl(&self) {
        let generator = cast!(self, self.load_register_at_operand_index(0), Object, JSGeneratorObject);
        let registers = self.get_register_list_at_operand_index(1);
        self.import_register_file(
            cast!(
                self,
                self.load_object_field(
                    TNode::from_t_node_js_generator_object(generator),
                    offset_of!(JSGeneratorObject, parameters_and_registers) as i32
                ),
                Object,
                FixedArray
            ),
            registers.p(),
        );
        // Return the generator's input_or_debug_pos in the accumulator.
        self.set_accumulator(self.load_object_field(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, input_or_debug_pos) as i32,
        ));
        self.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(self, state, bytecode, scale);
        // resume_generator <generator> <first output register> <register count>
        //
        // Imports the register file stored in the generator and marks the generator
        // state as executing.
    }
}

impl rt::Destroy for ResumeGeneratorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResumeGeneratorAssembler) { ResumeGeneratorAssembler::destroy(&*this) }
}

pub unsafe fn generate_bytecode_handler_tsa(
    data: Ptr<PipelineData>,
    isolate: Ptr<Isolate>,
    graph: Ptr<Graph>,
    zone: Ptr<Zone>,
    bytecode: Bytecode,
    operand_scale: OperandScale,
) {
    match bytecode {
        Bytecode::Wide => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ExtraWide => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DebugBreakWide => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DebugBreakExtraWide => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DebugBreak0 => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DebugBreak1 => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DebugBreak2 => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DebugBreak3 => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DebugBreak4 => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DebugBreak5 => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DebugBreak6 => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Ldar => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaZero => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaSmi => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaUndefined => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaNull => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaTheHole => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaTdzHole => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaTrue => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaFalse => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaConstant => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaContextSlotNoCell => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaContextSlot => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaImmutableContextSlot => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaCurrentContextSlotNoCell => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaCurrentContextSlot => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaImmutableCurrentContextSlot => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Star => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Mov => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::PushContext => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::PopContext => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TestReferenceEqual => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TestUndetectable => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TestNull => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TestUndefined => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TestTypeOf => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaGlobal => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaGlobalInsideTypeof => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::StaGlobal => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::StaContextSlotNoCell => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::StaCurrentContextSlotNoCell => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::StaContextSlot => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::StaCurrentContextSlot => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaLookupSlot => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaLookupContextSlotNoCell => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaLookupContextSlot => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaLookupGlobalSlot => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaLookupSlotInsideTypeof => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaLookupContextSlotNoCellInsideTypeof => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaLookupContextSlotInsideTypeof => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaLookupGlobalSlotInsideTypeof => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::StaLookupSlot => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::GetNamedProperty => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::GetNamedPropertyFromSuper => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::GetKeyedProperty => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::GetEnumeratedKeyedProperty => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::GetPrivateField => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LdaModuleVariable => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::StaModuleVariable => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::SetNamedProperty => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DefineNamedOwnProperty => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DefineNamedOwnPropertyInLiteral => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::SetKeyedProperty => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DefineKeyedOwnProperty => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::StaInArrayLiteral => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DefineKeyedOwnPropertyInLiteral => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::SetPrototypeProperties => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::SetPrivateField => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Add => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Sub => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Mul => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Div => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Mod => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Exp => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::BitwiseOr => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::BitwiseXor => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::BitwiseAnd => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ShiftLeft => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ShiftRight => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ShiftRightLogical => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Add_StringConstant_Internalize => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::AddSmi => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::SubSmi => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::MulSmi => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DivSmi => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ModSmi => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ExpSmi => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::BitwiseOrSmi => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::BitwiseXorSmi => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::BitwiseAndSmi => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ShiftLeftSmi => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ShiftRightSmi => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ShiftRightLogicalSmi => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Inc => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Dec => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Negate => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::BitwiseNot => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ToBooleanLogicalNot => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::LogicalNot => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TypeOf => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DeletePropertyStrict => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::DeletePropertySloppy => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::GetSuperConstructor => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::FindNonDefaultConstructorOrConstruct => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CallAnyReceiver => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CallProperty => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CallProperty0 => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CallProperty1 => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CallProperty2 => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CallUndefinedReceiver => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CallUndefinedReceiver0 => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CallUndefinedReceiver1 => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CallUndefinedReceiver2 => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CallWithSpread => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CallRuntime => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CallRuntimeForPair => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CallJSRuntime => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::InvokeIntrinsic => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Construct => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ConstructWithSpread => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ConstructForwardAllArgs => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TestEqual => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TestEqualStrict => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TestLessThan => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TestGreaterThan => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TestLessThanOrEqual => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TestGreaterThanOrEqual => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TestInstanceOf => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::TestIn => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ToName => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ToNumber => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ToNumeric => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ToObject => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ToString => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ToBoolean => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateRegExpLiteral => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateArrayLiteral => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateArrayFromIterable => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateEmptyArrayLiteral => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateObjectLiteral => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateEmptyObjectLiteral => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CloneObject => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::GetTemplateObject => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateClosure => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateBlockContext => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateCatchContext => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateFunctionContext => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateFunctionContextWithCells => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateEvalContext => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateWithContext => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateMappedArguments => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateUnmappedArguments => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::CreateRestParameter => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpLoop => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Jump => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpConstant => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfNullConstant => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfNotNullConstant => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfUndefinedConstant => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfNotUndefinedConstant => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfUndefinedOrNullConstant => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfTrueConstant => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfFalseConstant => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfJSReceiverConstant => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfForInDoneConstant => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfToBooleanTrueConstant => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfToBooleanFalseConstant => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfToBooleanTrue => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfToBooleanFalse => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfTrue => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfFalse => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfNull => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfNotNull => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfUndefined => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfNotUndefined => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfUndefinedOrNull => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfJSReceiver => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::JumpIfForInDone => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::SwitchOnSmiNoFeedback => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ForInEnumerate => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ForInPrepare => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ForInNext => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ForInStep => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ForOfNext => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::SetPendingMessage => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Throw => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ReThrow => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Return => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ThrowReferenceErrorIfTdzHole => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ThrowSuperNotCalledIfTdzHole => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ThrowIfNotSuperConstructor => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::SwitchOnGeneratorState => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::SuspendGenerator => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ResumeGenerator => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::GetIterator => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::ArrayDestructure => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Debugger => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::IncBlockCounter => rt::fatal!(v8_fatal, c"unreachable code"),
        Bytecode::Abort => rt::fatal!(v8_fatal, c"unreachable code"),
        _ => {
            // Others (the rest of the short stars, and the rest of the illegal range)
            // must not get their own handler generated. Rather, multiple entries in
            // the jump table point to those handlers.
            unreachable!()
        }
    }
}

pub unsafe fn generate_bytecode_handler(
    state: Ptr<CodeAssemblerState>,
    bytecode: Bytecode,
    operand_scale: OperandScale,
) {
    match bytecode {
        Bytecode::Wide => {
            WideAssembler::generate(state, operand_scale);
        }
        Bytecode::ExtraWide => {
            ExtraWideAssembler::generate(state, operand_scale);
        }
        Bytecode::DebugBreakWide => {
            DebugBreakWideAssembler::generate(state, operand_scale);
        }
        Bytecode::DebugBreakExtraWide => {
            DebugBreakExtraWideAssembler::generate(state, operand_scale);
        }
        Bytecode::DebugBreak0 => {
            DebugBreak0Assembler::generate(state, operand_scale);
        }
        Bytecode::DebugBreak1 => {
            DebugBreak1Assembler::generate(state, operand_scale);
        }
        Bytecode::DebugBreak2 => {
            DebugBreak2Assembler::generate(state, operand_scale);
        }
        Bytecode::DebugBreak3 => {
            DebugBreak3Assembler::generate(state, operand_scale);
        }
        Bytecode::DebugBreak4 => {
            DebugBreak4Assembler::generate(state, operand_scale);
        }
        Bytecode::DebugBreak5 => {
            DebugBreak5Assembler::generate(state, operand_scale);
        }
        Bytecode::DebugBreak6 => {
            DebugBreak6Assembler::generate(state, operand_scale);
        }
        Bytecode::Ldar => {
            LdarAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaZero => {
            LdaZeroAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaSmi => {
            LdaSmiAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaUndefined => {
            LdaUndefinedAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaNull => {
            LdaNullAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaTheHole => {
            LdaTheHoleAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaTdzHole => {
            LdaTdzHoleAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaTrue => {
            LdaTrueAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaFalse => {
            LdaFalseAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaConstant => {
            LdaConstantAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaContextSlotNoCell => {
            LdaContextSlotNoCellAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaContextSlot => {
            LdaContextSlotAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaImmutableContextSlot => {
            LdaImmutableContextSlotAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaCurrentContextSlotNoCell => {
            LdaCurrentContextSlotNoCellAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaCurrentContextSlot => {
            LdaCurrentContextSlotAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaImmutableCurrentContextSlot => {
            LdaImmutableCurrentContextSlotAssembler::generate(state, operand_scale);
        }
        Bytecode::Star => {
            StarAssembler::generate(state, operand_scale);
        }
        Bytecode::Mov => {
            MovAssembler::generate(state, operand_scale);
        }
        Bytecode::PushContext => {
            PushContextAssembler::generate(state, operand_scale);
        }
        Bytecode::PopContext => {
            PopContextAssembler::generate(state, operand_scale);
        }
        Bytecode::TestReferenceEqual => {
            TestReferenceEqualAssembler::generate(state, operand_scale);
        }
        Bytecode::TestUndetectable => {
            TestUndetectableAssembler::generate(state, operand_scale);
        }
        Bytecode::TestNull => {
            TestNullAssembler::generate(state, operand_scale);
        }
        Bytecode::TestUndefined => {
            TestUndefinedAssembler::generate(state, operand_scale);
        }
        Bytecode::TestTypeOf => {
            TestTypeOfAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaGlobal => {
            LdaGlobalAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaGlobalInsideTypeof => {
            LdaGlobalInsideTypeofAssembler::generate(state, operand_scale);
        }
        Bytecode::StaGlobal => {
            StaGlobalAssembler::generate(state, operand_scale);
        }
        Bytecode::StaContextSlotNoCell => {
            StaContextSlotNoCellAssembler::generate(state, operand_scale);
        }
        Bytecode::StaCurrentContextSlotNoCell => {
            StaCurrentContextSlotNoCellAssembler::generate(state, operand_scale);
        }
        Bytecode::StaContextSlot => {
            StaContextSlotAssembler::generate(state, operand_scale);
        }
        Bytecode::StaCurrentContextSlot => {
            StaCurrentContextSlotAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaLookupSlot => {
            LdaLookupSlotAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaLookupContextSlotNoCell => {
            LdaLookupContextSlotNoCellAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaLookupContextSlot => {
            LdaLookupContextSlotAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaLookupGlobalSlot => {
            LdaLookupGlobalSlotAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaLookupSlotInsideTypeof => {
            LdaLookupSlotInsideTypeofAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaLookupContextSlotNoCellInsideTypeof => {
            LdaLookupContextSlotNoCellInsideTypeofAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaLookupContextSlotInsideTypeof => {
            LdaLookupContextSlotInsideTypeofAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaLookupGlobalSlotInsideTypeof => {
            LdaLookupGlobalSlotInsideTypeofAssembler::generate(state, operand_scale);
        }
        Bytecode::StaLookupSlot => {
            StaLookupSlotAssembler::generate(state, operand_scale);
        }
        Bytecode::GetNamedProperty => {
            GetNamedPropertyAssembler::generate(state, operand_scale);
        }
        Bytecode::GetNamedPropertyFromSuper => {
            GetNamedPropertyFromSuperAssembler::generate(state, operand_scale);
        }
        Bytecode::GetKeyedProperty => {
            GetKeyedPropertyAssembler::generate(state, operand_scale);
        }
        Bytecode::GetEnumeratedKeyedProperty => {
            GetEnumeratedKeyedPropertyAssembler::generate(state, operand_scale);
        }
        Bytecode::GetPrivateField => {
            GetPrivateFieldAssembler::generate(state, operand_scale);
        }
        Bytecode::LdaModuleVariable => {
            LdaModuleVariableAssembler::generate(state, operand_scale);
        }
        Bytecode::StaModuleVariable => {
            StaModuleVariableAssembler::generate(state, operand_scale);
        }
        Bytecode::SetNamedProperty => {
            SetNamedPropertyAssembler::generate(state, operand_scale);
        }
        Bytecode::DefineNamedOwnProperty => {
            DefineNamedOwnPropertyAssembler::generate(state, operand_scale);
        }
        Bytecode::DefineNamedOwnPropertyInLiteral => {
            DefineNamedOwnPropertyInLiteralAssembler::generate(state, operand_scale);
        }
        Bytecode::SetKeyedProperty => {
            SetKeyedPropertyAssembler::generate(state, operand_scale);
        }
        Bytecode::DefineKeyedOwnProperty => {
            DefineKeyedOwnPropertyAssembler::generate(state, operand_scale);
        }
        Bytecode::StaInArrayLiteral => {
            StaInArrayLiteralAssembler::generate(state, operand_scale);
        }
        Bytecode::DefineKeyedOwnPropertyInLiteral => {
            DefineKeyedOwnPropertyInLiteralAssembler::generate(state, operand_scale);
        }
        Bytecode::SetPrototypeProperties => {
            SetPrototypePropertiesAssembler::generate(state, operand_scale);
        }
        Bytecode::SetPrivateField => {
            SetPrivateFieldAssembler::generate(state, operand_scale);
        }
        Bytecode::Add => {
            AddAssembler::generate(state, operand_scale);
        }
        Bytecode::Sub => {
            SubAssembler::generate(state, operand_scale);
        }
        Bytecode::Mul => {
            MulAssembler::generate(state, operand_scale);
        }
        Bytecode::Div => {
            DivAssembler::generate(state, operand_scale);
        }
        Bytecode::Mod => {
            ModAssembler::generate(state, operand_scale);
        }
        Bytecode::Exp => {
            ExpAssembler::generate(state, operand_scale);
        }
        Bytecode::BitwiseOr => {
            BitwiseOrAssembler::generate(state, operand_scale);
        }
        Bytecode::BitwiseXor => {
            BitwiseXorAssembler::generate(state, operand_scale);
        }
        Bytecode::BitwiseAnd => {
            BitwiseAndAssembler::generate(state, operand_scale);
        }
        Bytecode::ShiftLeft => {
            ShiftLeftAssembler::generate(state, operand_scale);
        }
        Bytecode::ShiftRight => {
            ShiftRightAssembler::generate(state, operand_scale);
        }
        Bytecode::ShiftRightLogical => {
            ShiftRightLogicalAssembler::generate(state, operand_scale);
        }
        Bytecode::Add_StringConstant_Internalize => {
            AddStringConstantInternalizeAssembler::generate(state, operand_scale);
        }
        Bytecode::AddSmi => {
            AddSmiAssembler::generate(state, operand_scale);
        }
        Bytecode::SubSmi => {
            SubSmiAssembler::generate(state, operand_scale);
        }
        Bytecode::MulSmi => {
            MulSmiAssembler::generate(state, operand_scale);
        }
        Bytecode::DivSmi => {
            DivSmiAssembler::generate(state, operand_scale);
        }
        Bytecode::ModSmi => {
            ModSmiAssembler::generate(state, operand_scale);
        }
        Bytecode::ExpSmi => {
            ExpSmiAssembler::generate(state, operand_scale);
        }
        Bytecode::BitwiseOrSmi => {
            BitwiseOrSmiAssembler::generate(state, operand_scale);
        }
        Bytecode::BitwiseXorSmi => {
            BitwiseXorSmiAssembler::generate(state, operand_scale);
        }
        Bytecode::BitwiseAndSmi => {
            BitwiseAndSmiAssembler::generate(state, operand_scale);
        }
        Bytecode::ShiftLeftSmi => {
            ShiftLeftSmiAssembler::generate(state, operand_scale);
        }
        Bytecode::ShiftRightSmi => {
            ShiftRightSmiAssembler::generate(state, operand_scale);
        }
        Bytecode::ShiftRightLogicalSmi => {
            ShiftRightLogicalSmiAssembler::generate(state, operand_scale);
        }
        Bytecode::Inc => {
            IncAssembler::generate(state, operand_scale);
        }
        Bytecode::Dec => {
            DecAssembler::generate(state, operand_scale);
        }
        Bytecode::Negate => {
            NegateAssembler::generate(state, operand_scale);
        }
        Bytecode::BitwiseNot => {
            BitwiseNotAssembler::generate(state, operand_scale);
        }
        Bytecode::ToBooleanLogicalNot => {
            ToBooleanLogicalNotAssembler::generate(state, operand_scale);
        }
        Bytecode::LogicalNot => {
            LogicalNotAssembler::generate(state, operand_scale);
        }
        Bytecode::TypeOf => {
            TypeOfAssembler::generate(state, operand_scale);
        }
        Bytecode::DeletePropertyStrict => {
            DeletePropertyStrictAssembler::generate(state, operand_scale);
        }
        Bytecode::DeletePropertySloppy => {
            DeletePropertySloppyAssembler::generate(state, operand_scale);
        }
        Bytecode::GetSuperConstructor => {
            GetSuperConstructorAssembler::generate(state, operand_scale);
        }
        Bytecode::FindNonDefaultConstructorOrConstruct => {
            FindNonDefaultConstructorOrConstructAssembler::generate(state, operand_scale);
        }
        Bytecode::CallAnyReceiver => {
            CallAnyReceiverAssembler::generate(state, operand_scale);
        }
        Bytecode::CallProperty => {
            CallPropertyAssembler::generate(state, operand_scale);
        }
        Bytecode::CallProperty0 => {
            CallProperty0Assembler::generate(state, operand_scale);
        }
        Bytecode::CallProperty1 => {
            CallProperty1Assembler::generate(state, operand_scale);
        }
        Bytecode::CallProperty2 => {
            CallProperty2Assembler::generate(state, operand_scale);
        }
        Bytecode::CallUndefinedReceiver => {
            CallUndefinedReceiverAssembler::generate(state, operand_scale);
        }
        Bytecode::CallUndefinedReceiver0 => {
            CallUndefinedReceiver0Assembler::generate(state, operand_scale);
        }
        Bytecode::CallUndefinedReceiver1 => {
            CallUndefinedReceiver1Assembler::generate(state, operand_scale);
        }
        Bytecode::CallUndefinedReceiver2 => {
            CallUndefinedReceiver2Assembler::generate(state, operand_scale);
        }
        Bytecode::CallWithSpread => {
            CallWithSpreadAssembler::generate(state, operand_scale);
        }
        Bytecode::CallRuntime => {
            CallRuntimeAssembler::generate(state, operand_scale);
        }
        Bytecode::CallRuntimeForPair => {
            CallRuntimeForPairAssembler::generate(state, operand_scale);
        }
        Bytecode::CallJSRuntime => {
            CallJSRuntimeAssembler::generate(state, operand_scale);
        }
        Bytecode::InvokeIntrinsic => {
            InvokeIntrinsicAssembler::generate(state, operand_scale);
        }
        Bytecode::Construct => {
            ConstructAssembler::generate(state, operand_scale);
        }
        Bytecode::ConstructWithSpread => {
            ConstructWithSpreadAssembler::generate(state, operand_scale);
        }
        Bytecode::ConstructForwardAllArgs => {
            ConstructForwardAllArgsAssembler::generate(state, operand_scale);
        }
        Bytecode::TestEqual => {
            TestEqualAssembler::generate(state, operand_scale);
        }
        Bytecode::TestEqualStrict => {
            TestEqualStrictAssembler::generate(state, operand_scale);
        }
        Bytecode::TestLessThan => {
            TestLessThanAssembler::generate(state, operand_scale);
        }
        Bytecode::TestGreaterThan => {
            TestGreaterThanAssembler::generate(state, operand_scale);
        }
        Bytecode::TestLessThanOrEqual => {
            TestLessThanOrEqualAssembler::generate(state, operand_scale);
        }
        Bytecode::TestGreaterThanOrEqual => {
            TestGreaterThanOrEqualAssembler::generate(state, operand_scale);
        }
        Bytecode::TestInstanceOf => {
            TestInstanceOfAssembler::generate(state, operand_scale);
        }
        Bytecode::TestIn => {
            TestInAssembler::generate(state, operand_scale);
        }
        Bytecode::ToName => {
            ToNameAssembler::generate(state, operand_scale);
        }
        Bytecode::ToNumber => {
            ToNumberAssembler::generate(state, operand_scale);
        }
        Bytecode::ToNumeric => {
            ToNumericAssembler::generate(state, operand_scale);
        }
        Bytecode::ToObject => {
            ToObjectAssembler::generate(state, operand_scale);
        }
        Bytecode::ToString => {
            ToStringAssembler::generate(state, operand_scale);
        }
        Bytecode::ToBoolean => {
            ToBooleanAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateRegExpLiteral => {
            CreateRegExpLiteralAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateArrayLiteral => {
            CreateArrayLiteralAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateArrayFromIterable => {
            CreateArrayFromIterableAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateEmptyArrayLiteral => {
            CreateEmptyArrayLiteralAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateObjectLiteral => {
            CreateObjectLiteralAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateEmptyObjectLiteral => {
            CreateEmptyObjectLiteralAssembler::generate(state, operand_scale);
        }
        Bytecode::CloneObject => {
            CloneObjectAssembler::generate(state, operand_scale);
        }
        Bytecode::GetTemplateObject => {
            GetTemplateObjectAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateClosure => {
            CreateClosureAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateBlockContext => {
            CreateBlockContextAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateCatchContext => {
            CreateCatchContextAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateFunctionContext => {
            CreateFunctionContextAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateFunctionContextWithCells => {
            CreateFunctionContextWithCellsAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateEvalContext => {
            CreateEvalContextAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateWithContext => {
            CreateWithContextAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateMappedArguments => {
            CreateMappedArgumentsAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateUnmappedArguments => {
            CreateUnmappedArgumentsAssembler::generate(state, operand_scale);
        }
        Bytecode::CreateRestParameter => {
            CreateRestParameterAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpLoop => {
            JumpLoopAssembler::generate(state, operand_scale);
        }
        Bytecode::Jump => {
            JumpAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpConstant => {
            JumpConstantAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfNullConstant => {
            JumpIfNullConstantAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfNotNullConstant => {
            JumpIfNotNullConstantAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfUndefinedConstant => {
            JumpIfUndefinedConstantAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfNotUndefinedConstant => {
            JumpIfNotUndefinedConstantAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfUndefinedOrNullConstant => {
            JumpIfUndefinedOrNullConstantAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfTrueConstant => {
            JumpIfTrueConstantAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfFalseConstant => {
            JumpIfFalseConstantAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfJSReceiverConstant => {
            JumpIfJSReceiverConstantAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfForInDoneConstant => {
            JumpIfForInDoneConstantAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfToBooleanTrueConstant => {
            JumpIfToBooleanTrueConstantAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfToBooleanFalseConstant => {
            JumpIfToBooleanFalseConstantAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfToBooleanTrue => {
            JumpIfToBooleanTrueAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfToBooleanFalse => {
            JumpIfToBooleanFalseAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfTrue => {
            JumpIfTrueAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfFalse => {
            JumpIfFalseAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfNull => {
            JumpIfNullAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfNotNull => {
            JumpIfNotNullAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfUndefined => {
            JumpIfUndefinedAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfNotUndefined => {
            JumpIfNotUndefinedAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfUndefinedOrNull => {
            JumpIfUndefinedOrNullAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfJSReceiver => {
            JumpIfJSReceiverAssembler::generate(state, operand_scale);
        }
        Bytecode::JumpIfForInDone => {
            JumpIfForInDoneAssembler::generate(state, operand_scale);
        }
        Bytecode::SwitchOnSmiNoFeedback => {
            SwitchOnSmiNoFeedbackAssembler::generate(state, operand_scale);
        }
        Bytecode::ForInEnumerate => {
            ForInEnumerateAssembler::generate(state, operand_scale);
        }
        Bytecode::ForInPrepare => {
            ForInPrepareAssembler::generate(state, operand_scale);
        }
        Bytecode::ForInNext => {
            ForInNextAssembler::generate(state, operand_scale);
        }
        Bytecode::ForInStep => {
            ForInStepAssembler::generate(state, operand_scale);
        }
        Bytecode::ForOfNext => {
            ForOfNextAssembler::generate(state, operand_scale);
        }
        Bytecode::SetPendingMessage => {
            SetPendingMessageAssembler::generate(state, operand_scale);
        }
        Bytecode::Throw => {
            ThrowAssembler::generate(state, operand_scale);
        }
        Bytecode::ReThrow => {
            ReThrowAssembler::generate(state, operand_scale);
        }
        Bytecode::Return => {
            ReturnAssembler::generate(state, operand_scale);
        }
        Bytecode::ThrowReferenceErrorIfTdzHole => {
            ThrowReferenceErrorIfTdzHoleAssembler::generate(state, operand_scale);
        }
        Bytecode::ThrowSuperNotCalledIfTdzHole => {
            ThrowSuperNotCalledIfTdzHoleAssembler::generate(state, operand_scale);
        }
        Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole => {
            ThrowSuperAlreadyCalledIfNotTdzHoleAssembler::generate(state, operand_scale);
        }
        Bytecode::ThrowIfNotSuperConstructor => {
            ThrowIfNotSuperConstructorAssembler::generate(state, operand_scale);
        }
        Bytecode::SwitchOnGeneratorState => {
            SwitchOnGeneratorStateAssembler::generate(state, operand_scale);
        }
        Bytecode::SuspendGenerator => {
            SuspendGeneratorAssembler::generate(state, operand_scale);
        }
        Bytecode::ResumeGenerator => {
            ResumeGeneratorAssembler::generate(state, operand_scale);
        }
        Bytecode::GetIterator => {
            GetIteratorAssembler::generate(state, operand_scale);
        }
        Bytecode::ArrayDestructure => {
            ArrayDestructureAssembler::generate(state, operand_scale);
        }
        Bytecode::Debugger => {
            DebuggerAssembler::generate(state, operand_scale);
        }
        Bytecode::IncBlockCounter => {
            IncBlockCounterAssembler::generate(state, operand_scale);
        }
        Bytecode::Abort => {
            AbortAssembler::generate(state, operand_scale);
        }
        Bytecode::Illegal => {
            IllegalAssembler::generate(state, operand_scale);
        }
        Bytecode::Star0 => {
            Star0Assembler::generate(state, operand_scale);
        }
        _ => {
            // Others (the rest of the short stars, and the rest of the illegal range)
            // must not get their own handler generated. Rather, multiple entries in
            // the jump table point to those handlers.
            unreachable!();
        }
    }
}
