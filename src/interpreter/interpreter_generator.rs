// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-generator.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_102, function_2, function_95};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::tuple::{TupleObjectTNodeRefObject, tie};
use crate::src::base::bit_field::{
    BitFieldBool0U8, BitFieldBool11U32, BitFieldBool1U8, BitFieldBool5U8, BitFieldLanguageMode0U8,
};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1033_VALUE, SOURCE_LOCATION_IMPL_1089_VALUE, SOURCE_LOCATION_IMPL_1129_VALUE,
    SOURCE_LOCATION_IMPL_1153_VALUE, SOURCE_LOCATION_IMPL_1192_VALUE, SOURCE_LOCATION_IMPL_120_VALUE,
    SOURCE_LOCATION_IMPL_125_VALUE, SOURCE_LOCATION_IMPL_1376_VALUE, SOURCE_LOCATION_IMPL_1379_VALUE,
    SOURCE_LOCATION_IMPL_1420_VALUE, SOURCE_LOCATION_IMPL_1503_VALUE, SOURCE_LOCATION_IMPL_1509_VALUE,
    SOURCE_LOCATION_IMPL_1738_VALUE, SOURCE_LOCATION_IMPL_1803_VALUE, SOURCE_LOCATION_IMPL_1835_VALUE,
    SOURCE_LOCATION_IMPL_1906_VALUE, SOURCE_LOCATION_IMPL_1915_VALUE, SOURCE_LOCATION_IMPL_341_VALUE,
    SOURCE_LOCATION_IMPL_428_VALUE, SOURCE_LOCATION_IMPL_530_VALUE, SOURCE_LOCATION_IMPL_541_VALUE,
    SOURCE_LOCATION_IMPL_630_VALUE, SOURCE_LOCATION_IMPL_673_VALUE, SOURCE_LOCATION_IMPL_699_VALUE,
    SOURCE_LOCATION_IMPL_716_VALUE, SOURCE_LOCATION_IMPL_789_VALUE, SOURCE_LOCATION_IMPL_802_VALUE,
    SOURCE_LOCATION_IMPL_898_VALUE, SOURCE_LOCATION_IMPL_911_VALUE, SOURCE_LOCATION_IMPL_940_VALUE,
    SOURCE_LOCATION_IMPL_961_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT, PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY,
    PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP, PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubAssembler, EmbeddedFeedbackTraitsCompareOperationFeedback,
};
use crate::src::codegen::define_code_stub_assembler_macros::bind;
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, IntegralT, PHI_MACHINE_REPRESENTATION_OF_BOOLEAN, PHI_MACHINE_REPRESENTATION_OF_JS_ANY,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, PairT, TNode, TNodeFeedbackVector, TNodeFixedArrayForInEnumeratorHolder,
    TNodeNumber, Uint32T, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, AllocationSiteMode, BranchHint, ContextMode, ConvertReceiverMode,
    EMBEDDED_FEEDBACK_OPERAND_INDEX, ForInFeedback, GotoHint, LanguageMode, ScopeType, TypeofMode,
    UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerCheckedNodeFeedbackVector, CodeAssemblerLabel,
    CodeAssemblerLabelType, CodeAssemblerState, CodeAssemblerVariable, MessageWithSourceLocation,
    ScopedExceptionHandler, TypedCodeAssemblerVariable, cast, cast_3,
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
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::objects::oddball::{Boolean, False, True, Undefined};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::struct_::ObjectTraitsForInEnumeratorHolder;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::{Union, UnionBooleanString, UnionHeapNumberBigInt, UnionHeapObject, UnionObject};
use crate::src::runtime::runtime::FunctionId;
use crate::src::zone::zone::Zone;
use rt::offset_of;

/// LdaZero
///
/// Load literal '0' into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaZeroAssembler {
    pub base: InterpreterAssembler,
}

impl LdaZeroAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaZero
        //
        // Load literal '0' into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaZero, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaZero".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            71,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let zero_value = CodeAssembler::number_constant(this as *mut CodeAssembler, 0.0);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_number(zero_value),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaZero
        //
        // Load literal '0' into the accumulator.
    }
}

impl rt::Destroy for LdaZeroAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaZeroAssembler) { LdaZeroAssembler::destroy(this) }
}

/// LdaSmi <imm>
///
/// Load an integer literal into the accumulator as a Smi.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaSmiAssembler {
    pub base: InterpreterAssembler,
}

impl LdaSmiAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaSmi <imm>
        //
        // Load an integer literal into the accumulator as a Smi.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaSmi, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            80,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let smi_int = InterpreterAssembler::bytecode_operand_imm_smi(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_smi(smi_int),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaSmi <imm>
        //
        // Load an integer literal into the accumulator as a Smi.
    }
}

impl rt::Destroy for LdaSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaSmiAssembler) { LdaSmiAssembler::destroy(this) }
}

/// LdaConstant <idx>
///
/// Load constant literal at |idx| in the constant pool into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaConstantAssembler {
    pub base: InterpreterAssembler,
}

impl LdaConstantAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaConstant <idx>
        //
        // Load constant literal at |idx| in the constant pool into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaConstant, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            89,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let constant =
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, constant);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaConstant <idx>
        //
        // Load constant literal at |idx| in the constant pool into the accumulator.
    }
}

impl rt::Destroy for LdaConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaConstantAssembler) { LdaConstantAssembler::destroy(this) }
}

/// LdaUndefined
///
/// Load Undefined into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaUndefinedAssembler {
    pub base: InterpreterAssembler,
}

impl LdaUndefinedAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaUndefined
        //
        // Load Undefined into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaUndefined, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaUndefined".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            98,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaUndefined
        //
        // Load Undefined into the accumulator.
    }
}

impl rt::Destroy for LdaUndefinedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaUndefinedAssembler) { LdaUndefinedAssembler::destroy(this) }
}

/// LdaNull
///
/// Load Null into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaNullAssembler {
    pub base: InterpreterAssembler,
}

impl LdaNullAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaNull
        //
        // Load Null into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaNull, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            106,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaNull
        //
        // Load Null into the accumulator.
    }
}

impl rt::Destroy for LdaNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaNullAssembler) { LdaNullAssembler::destroy(this) }
}

/// LdaTheHole
///
/// Load TheHole into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaTheHoleAssembler {
    pub base: InterpreterAssembler,
}

impl LdaTheHoleAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaTheHole
        //
        // Load TheHole into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaTheHole, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaTheHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            114,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaTheHole
        //
        // Load TheHole into the accumulator.
    }
}

impl rt::Destroy for LdaTheHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaTheHoleAssembler) { LdaTheHoleAssembler::destroy(this) }
}

/// LdaTdzHole
///
/// Load TdzHole into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaTdzHoleAssembler {
    pub base: InterpreterAssembler,
}

impl LdaTdzHoleAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaTdzHole
        //
        // Load TdzHole into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaTdzHole, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaTdzHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            122,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_tdz_hole(CodeStubAssembler::tdz_hole_constant(this as *mut CodeStubAssembler)),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaTdzHole
        //
        // Load TdzHole into the accumulator.
    }
}

impl rt::Destroy for LdaTdzHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaTdzHoleAssembler) { LdaTdzHoleAssembler::destroy(this) }
}

/// LdaTrue
///
/// Load True into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaTrueAssembler {
    pub base: InterpreterAssembler,
}

impl LdaTrueAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaTrue
        //
        // Load True into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaTrue, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaTrue".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            130,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaTrue
        //
        // Load True into the accumulator.
    }
}

impl rt::Destroy for LdaTrueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaTrueAssembler) { LdaTrueAssembler::destroy(this) }
}

/// LdaFalse
///
/// Load False into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaFalseAssembler {
    pub base: InterpreterAssembler,
}

impl LdaFalseAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaFalse
        //
        // Load False into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaFalse, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaFalse".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            138,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaFalse
        //
        // Load False into the accumulator.
    }
}

impl rt::Destroy for LdaFalseAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaFalseAssembler) { LdaFalseAssembler::destroy(this) }
}

/// Ldar <src>
///
/// Load accumulator with value from register <src>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdarAssembler {
    pub base: InterpreterAssembler,
}

impl LdarAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Ldar <src>
        //
        // Load accumulator with value from register <src>.
        rt::object!(assembler = Self::construct(state, Bytecode::Ldar, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Ldar".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            146,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, value);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Ldar <src>
        //
        // Load accumulator with value from register <src>.
    }
}

impl rt::Destroy for LdarAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdarAssembler) { LdarAssembler::destroy(this) }
}

/// Star <dst>
///
/// Store accumulator to register <dst>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StarAssembler {
    pub base: InterpreterAssembler,
}

impl StarAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Star <dst>
        //
        // Store accumulator to register <dst>.
        rt::object!(assembler = Self::construct(state, Bytecode::Star, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Star".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            155,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::store_register_at_operand_index(this as *mut InterpreterAssembler, accumulator, 0);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Star <dst>
        //
        // Store accumulator to register <dst>.
    }
}

impl rt::Destroy for StarAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StarAssembler) { StarAssembler::destroy(this) }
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

impl Star0Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Star0 - StarN
        //
        // Store accumulator to one of a special batch of registers, without using a
        // second byte to specify the destination.
        //
        // Even though this handler is declared as Star0, multiple entries in
        // the jump table point to this handler.
        rt::object!(assembler = Self::construct(state, Bytecode::Star0, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Star0".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            168,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let opcode = InterpreterAssembler::load_bytecode(
            this as *mut InterpreterAssembler,
            InterpreterAssembler::bytecode_offset(this as *mut InterpreterAssembler),
        );
        InterpreterAssembler::store_register_for_short_star(this as *mut InterpreterAssembler, accumulator, opcode);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
    unsafe fn destroy(this: *mut Star0Assembler) { Star0Assembler::destroy(this) }
}

/// Mov <src> <dst>
///
/// Stores the value of register <src> to register <dst>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MovAssembler {
    pub base: InterpreterAssembler,
}

impl MovAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Mov <src> <dst>
        //
        // Stores the value of register <src> to register <dst>.
        rt::object!(assembler = Self::construct(state, Bytecode::Mov, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Mov".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            178,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let src_value = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::store_register_at_operand_index(this as *mut InterpreterAssembler, src_value, 1);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Mov <src> <dst>
        //
        // Stores the value of register <src> to register <dst>.
    }
}

impl rt::Destroy for MovAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MovAssembler) { MovAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLoadGlobalAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterLoadGlobalAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn lda_global(
        this: *mut Self,
        slot_operand_index: i32,
        name_operand_index: i32,
        typeof_mode: TypeofMode,
    ) {
        let maybe_feedback_vector = InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler);
        rt::object!(accessor_asm = AccessorAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler)));
        rt::scoped!(
            ExitPoint,
            exit_point = {
                rt::temp!(t, function_95);
                function_95::construct::<InterpreterLoadGlobalAssemblerLdaGlobalClosure_4>(
                    t.p(),
                    InterpreterLoadGlobalAssemblerLdaGlobalClosure_4 { this_: this },
                );
                ExitPoint::with_indirect_return_handler(this as *mut CodeStubAssembler, t.live())
            }
        );
        rt::object!(
            function_2<TNode<TaggedIndex>>,
            lazy_slot = function_2::<TNode<TaggedIndex>>::construct::<InterpreterLoadGlobalAssemblerLdaGlobalClosure>(
                InterpreterLoadGlobalAssemblerLdaGlobalClosure { this_: this, slot_operand_index }
            )
        );
        rt::object!(
            function_2<TNode<Context>>,
            lazy_context = function_2::<TNode<Context>>::construct::<InterpreterLoadGlobalAssemblerLdaGlobalClosure_2>(
                InterpreterLoadGlobalAssemblerLdaGlobalClosure_2 { this_: this }
            )
        );
        rt::object!(
            function_2<TNode<Name>>,
            lazy_name = function_2::<TNode<Name>>::construct::<InterpreterLoadGlobalAssemblerLdaGlobalClosure_3>(
                InterpreterLoadGlobalAssemblerLdaGlobalClosure_3 { this_: this, name_operand_index }
            )
        );
        AccessorAssembler::load_global_ic(
            accessor_asm,
            TNode::<HeapObject>::from_t_node_feedback_vector_union(maybe_feedback_vector),
            lazy_slot,
            lazy_context,
            lazy_name,
            typeof_mode,
            &raw mut exit_point,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLoadGlobalAssemblerLdaGlobalClosure_4 {
    pub this_: *mut InterpreterLoadGlobalAssembler,
}

impl InterpreterLoadGlobalAssemblerLdaGlobalClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, result: TNode<Object>) {
        InterpreterAssembler::set_accumulator((*this).this_ as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch((*this).this_ as *mut InterpreterAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLoadGlobalAssemblerLdaGlobalClosure {
    pub this_: *mut InterpreterLoadGlobalAssembler,
    pub slot_operand_index: i32,
}

impl InterpreterLoadGlobalAssemblerLdaGlobalClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(
            (*this).this_ as *mut InterpreterAssembler,
            (*this).slot_operand_index,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLoadGlobalAssemblerLdaGlobalClosure_2 {
    pub this_: *mut InterpreterLoadGlobalAssembler,
}

impl InterpreterLoadGlobalAssemblerLdaGlobalClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        InterpreterAssembler::get_context((*this).this_ as *mut InterpreterAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLoadGlobalAssemblerLdaGlobalClosure_3 {
    pub this_: *mut InterpreterLoadGlobalAssembler,
    pub name_operand_index: i32,
}

impl InterpreterLoadGlobalAssemblerLdaGlobalClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Name> {
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            (*this).this_ as *mut CodeAssembler,
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(
                (*this).this_ as *mut InterpreterAssembler,
                (*this).name_operand_index,
            ),
            rt::EMPTY.as_ptr(),
        ));
        name
    }
}

impl Call<TNode<Object>, ()> for InterpreterLoadGlobalAssemblerLdaGlobalClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, result: TNode<Object>) {
        InterpreterLoadGlobalAssemblerLdaGlobalClosure_4::call(this, result)
    }
}

impl selftest_selection::Call<TNode<TaggedIndex>, 0> for InterpreterLoadGlobalAssemblerLdaGlobalClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        InterpreterLoadGlobalAssemblerLdaGlobalClosure::call(this)
    }
}

impl selftest_selection::Call<TNode<Context>, 0> for InterpreterLoadGlobalAssemblerLdaGlobalClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { InterpreterLoadGlobalAssemblerLdaGlobalClosure_2::call(this) }
}

impl selftest_selection::Call<TNode<Name>, 0> for InterpreterLoadGlobalAssemblerLdaGlobalClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Name> { InterpreterLoadGlobalAssemblerLdaGlobalClosure_3::call(this) }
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

impl LdaGlobalAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // lda_global <name_index> <slot>
        //
        // Load the global with name in constant pool entry <name_index> into the
        // accumulator using FeedBackVector slot <slot> outside of a typeof.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaGlobal, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaGlobal".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            222,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterLoadGlobalAssembler::lda_global(
            this as *mut InterpreterLoadGlobalAssembler,
            SLOT_OPERAND_INDEX,
            NAME_OPERAND_INDEX,
            TypeofMode::NotInside,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterLoadGlobalAssembler::destroy(this as *mut InterpreterLoadGlobalAssembler);
    }
}

pub const NAME_OPERAND_INDEX: i32 = 0;

pub const SLOT_OPERAND_INDEX: i32 = 1;

impl LdaGlobalAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLoadGlobalAssembler::construct(this as *mut InterpreterLoadGlobalAssembler, state, bytecode, scale);
        // lda_global <name_index> <slot>
        //
        // Load the global with name in constant pool entry <name_index> into the
        // accumulator using FeedBackVector slot <slot> outside of a typeof.
    }
}

impl rt::Destroy for LdaGlobalAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaGlobalAssembler) { LdaGlobalAssembler::destroy(this) }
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

impl LdaGlobalInsideTypeofAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaGlobalInsideTypeof <name_index> <slot>
        //
        // Load the global with name in constant pool entry <name_index> into the
        // accumulator using FeedBackVector slot <slot> inside of a typeof.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaGlobalInsideTypeof, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaGlobalInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            233,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterLoadGlobalAssembler::lda_global(
            this as *mut InterpreterLoadGlobalAssembler,
            GENERATE_IMPL_SLOT_OPERAND_INDEX,
            GENERATE_IMPL_NAME_OPERAND_INDEX,
            TypeofMode::Inside,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterLoadGlobalAssembler::destroy(this as *mut InterpreterLoadGlobalAssembler);
    }
}

pub const GENERATE_IMPL_NAME_OPERAND_INDEX: i32 = 0;

pub const GENERATE_IMPL_SLOT_OPERAND_INDEX: i32 = 1;

impl LdaGlobalInsideTypeofAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLoadGlobalAssembler::construct(this as *mut InterpreterLoadGlobalAssembler, state, bytecode, scale);
        // LdaGlobalInsideTypeof <name_index> <slot>
        //
        // Load the global with name in constant pool entry <name_index> into the
        // accumulator using FeedBackVector slot <slot> inside of a typeof.
    }
}

impl rt::Destroy for LdaGlobalInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaGlobalInsideTypeofAssembler) { LdaGlobalInsideTypeofAssembler::destroy(this) }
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

impl StaGlobalAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaGlobal <name_index> <slot>
        //
        // Store the value in the accumulator into the global with name in constant pool
        // entry <name_index> using FeedBackVector slot <slot>.
        rt::object!(assembler = Self::construct(state, Bytecode::StaGlobal, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StaGlobal".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            244,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        // Store the global via the StoreGlobalIC.
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 1);
        let maybe_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let result = CodeAssembler::call_builtin_t_node_builtin::<Name, Object, TaggedIndex, HeapObject, Object>(
            this as *mut CodeAssembler,
            builtin::StoreGlobalIC,
            TNode::<Object>::from_t_node_context(context),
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
        InterpreterAssembler::clobber_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaGlobal <name_index> <slot>
        //
        // Store the value in the accumulator into the global with name in constant pool
        // entry <name_index> using FeedBackVector slot <slot>.
    }
}

impl rt::Destroy for StaGlobalAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaGlobalAssembler) { StaGlobalAssembler::destroy(this) }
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

impl LdaContextSlotNoCellAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // lda_context_slot_no_cell <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaContextSlotNoCell, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            269,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context =
            <CodeAssemblerCheckedNode<Object, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_context_slot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 2);
        let slot_context =
            InterpreterAssembler::get_context_at_depth(this as *mut InterpreterAssembler, context, depth);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            slot_context,
            slot_index,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // lda_context_slot_no_cell <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
    }
}

impl rt::Destroy for LdaContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaContextSlotNoCellAssembler) { LdaContextSlotNoCellAssembler::destroy(this) }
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

impl LdaContextSlotAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaContextSlot <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaContextSlot, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            283,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context =
            <CodeAssemblerCheckedNode<Object, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_context_slot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 2);
        let slot_context =
            InterpreterAssembler::get_context_at_depth(this as *mut InterpreterAssembler, context, depth);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElement(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            slot_context,
            slot_index,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaContextSlot <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
    }
}

impl rt::Destroy for LdaContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaContextSlotAssembler) { LdaContextSlotAssembler::destroy(this) }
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

impl LdaImmutableContextSlotAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaImmutableContextSlot <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaImmutableContextSlot, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaImmutableContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            297,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context =
            <CodeAssemblerCheckedNode<Object, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_context_slot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 2);
        let slot_context =
            InterpreterAssembler::get_context_at_depth(this as *mut InterpreterAssembler, context, depth);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            slot_context,
            slot_index,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaImmutableContextSlot <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
    }
}

impl rt::Destroy for LdaImmutableContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaImmutableContextSlotAssembler) { LdaImmutableContextSlotAssembler::destroy(this) }
}

/// LdaCurrentContextSlotNoCell <slot_index>
///
/// Load the object in |slot_index| of the current context into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaCurrentContextSlotNoCellAssembler {
    pub base: InterpreterAssembler,
}

impl LdaCurrentContextSlotNoCellAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaCurrentContextSlotNoCell <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaCurrentContextSlotNoCell, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaCurrentContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            310,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_context_slot(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        let slot_context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            slot_context,
            slot_index,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaCurrentContextSlotNoCell <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
    }
}

impl rt::Destroy for LdaCurrentContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaCurrentContextSlotNoCellAssembler) {
        LdaCurrentContextSlotNoCellAssembler::destroy(this)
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

impl LdaCurrentContextSlotAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaCurrentContextSlot <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaCurrentContextSlot, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaCurrentContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            321,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_context_slot(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        let slot_context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElement(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            slot_context,
            slot_index,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaCurrentContextSlot <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
    }
}

impl rt::Destroy for LdaCurrentContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaCurrentContextSlotAssembler) { LdaCurrentContextSlotAssembler::destroy(this) }
}

/// LdaImmutableCurrentContextSlot <slot_index>
///
/// Load the object in |slot_index| of the current context into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaImmutableCurrentContextSlotAssembler {
    pub base: InterpreterAssembler,
}

impl LdaImmutableCurrentContextSlotAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaImmutableCurrentContextSlot <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaImmutableCurrentContextSlot, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaImmutableCurrentContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            332,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_context_slot(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        let slot_context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            slot_context,
            slot_index,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaImmutableCurrentContextSlot <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
    }
}

impl rt::Destroy for LdaImmutableCurrentContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaImmutableCurrentContextSlotAssembler) {
        LdaImmutableCurrentContextSlotAssembler::destroy(this)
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

impl StaContextSlotNoCellAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // sta_context_slot_no_cell <context> <slot_index> <depth>
        //
        // Stores the object in the accumulator into |slot_index| of the context at
        // |depth| in the context chain starting at |context|.
        rt::object!(assembler = Self::construct(state, Bytecode::StaContextSlotNoCell, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StaContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            344,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context =
            <CodeAssemblerCheckedNode<Object, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_context_slot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 2);
        let slot_context =
            InterpreterAssembler::get_context_at_depth(this as *mut InterpreterAssembler, context, depth);
        TorqueGeneratedExportedMacrosAssembler::StoreContextElementNoCell(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            slot_context,
            slot_index,
            value,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // sta_context_slot_no_cell <context> <slot_index> <depth>
        //
        // Stores the object in the accumulator into |slot_index| of the context at
        // |depth| in the context chain starting at |context|.
    }
}

impl rt::Destroy for StaContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaContextSlotNoCellAssembler) { StaContextSlotNoCellAssembler::destroy(this) }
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

impl StaCurrentContextSlotNoCellAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaCurrentContextSlotNoCell <slot_index>
        //
        // Stores the object in the accumulator into |slot_index| of the current
        // context.
        rt::object!(assembler = Self::construct(state, Bytecode::StaCurrentContextSlotNoCell, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StaCurrentContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            358,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_context_slot(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        let slot_context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        TorqueGeneratedExportedMacrosAssembler::StoreContextElementNoCell(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            slot_context,
            slot_index,
            value,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaCurrentContextSlotNoCell <slot_index>
        //
        // Stores the object in the accumulator into |slot_index| of the current
        // context.
    }
}

impl rt::Destroy for StaCurrentContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaCurrentContextSlotNoCellAssembler) {
        StaCurrentContextSlotNoCellAssembler::destroy(this)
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

impl StaContextSlotAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaContextSlot <context> <slot_index> <depth>
        //
        // Stores the object in the accumulator into |slot_index| of the script context
        // at |depth| in the context chain starting at |context|.
        rt::object!(assembler = Self::construct(state, Bytecode::StaContextSlot, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StaContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            370,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context =
            <CodeAssemblerCheckedNode<Object, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_context_slot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 2);
        let slot_context =
            InterpreterAssembler::get_context_at_depth(this as *mut InterpreterAssembler, context, depth);
        TorqueGeneratedExportedMacrosAssembler::StoreContextElement(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            slot_context,
            slot_index,
            value,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaContextSlot <context> <slot_index> <depth>
        //
        // Stores the object in the accumulator into |slot_index| of the script context
        // at |depth| in the context chain starting at |context|.
    }
}

impl rt::Destroy for StaContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaContextSlotAssembler) { StaContextSlotAssembler::destroy(this) }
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

impl StaCurrentContextSlotAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaCurrentContextSlot <slot_index>
        //
        // Stores the object in the accumulator into |slot_index| of the current
        // context (which has to be a script context).
        rt::object!(assembler = Self::construct(state, Bytecode::StaCurrentContextSlot, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StaCurrentContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            384,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_context_slot(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        let slot_context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        TorqueGeneratedExportedMacrosAssembler::StoreContextElement(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            slot_context,
            slot_index,
            value,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaCurrentContextSlot <slot_index>
        //
        // Stores the object in the accumulator into |slot_index| of the current
        // context (which has to be a script context).
    }
}

impl rt::Destroy for StaCurrentContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaCurrentContextSlotAssembler) { StaCurrentContextSlotAssembler::destroy(this) }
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

impl LdaLookupSlotAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupSlot, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaLookupSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            396,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_runtime_object_function_id::<Name, Object>(
            this as *mut CodeAssembler,
            FunctionId::LoadLookupSlot,
            TNode::<Object>::from_t_node_context(context),
            name,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaLookupSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
    }
}

impl rt::Destroy for LdaLookupSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupSlotAssembler) { LdaLookupSlotAssembler::destroy(this) }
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

impl LdaLookupSlotInsideTypeofAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupSlotInsideTypeof, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaLookupSlotInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            408,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_runtime_object_function_id::<Name, Object>(
            this as *mut CodeAssembler,
            FunctionId::LoadLookupSlotInsideTypeof,
            TNode::<Object>::from_t_node_context(context),
            name,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaLookupSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
    }
}

impl rt::Destroy for LdaLookupSlotInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupSlotInsideTypeofAssembler) {
        LdaLookupSlotInsideTypeofAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLookupContextSlotAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterLookupContextSlotAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn lookup_context_slot(this: *mut Self, function_id: FunctionId, kind: ContextMode) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_context_slot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 2);
        rt::object!(
            slowpath = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        // Check for context extensions to allow the fast path.
        let slot_context = CodeStubAssembler::goto_if_has_context_extension_up_to_depth(
            this as *mut CodeStubAssembler,
            context,
            depth,
            slowpath,
        );
        // Fast path does a normal load context.
        let result: TNode<Object> = if matches!(kind, ContextMode::HasContextCells) {
            TorqueGeneratedExportedMacrosAssembler::LoadContextElement(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                slot_context,
                slot_index,
            )
        } else {
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                slot_context,
                slot_index,
            )
        };
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        // Slow path when we have to call out to the runtime.
        bind!(this, slowpath);
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let result = CodeAssembler::call_runtime_object_function_id::<Name, Object>(
            this as *mut CodeAssembler,
            function_id,
            TNode::<Object>::from_t_node_context(context),
            name,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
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

impl LdaLookupContextSlotNoCellAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupContextSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupContextSlotNoCell, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaLookupContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            461,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::lookup_context_slot(
            this as *mut InterpreterLookupContextSlotAssembler,
            FunctionId::LoadLookupSlot,
            ContextMode::NoContextCells,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::destroy(this as *mut InterpreterLookupContextSlotAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupContextSlotAssembler::construct(
            this as *mut InterpreterLookupContextSlotAssembler,
            state,
            bytecode,
            scale,
        );
        // LdaLookupContextSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
    }
}

impl rt::Destroy for LdaLookupContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupContextSlotNoCellAssembler) {
        LdaLookupContextSlotNoCellAssembler::destroy(this)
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

impl LdaLookupContextSlotAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupContextSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupContextSlot, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaLookupContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            469,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::lookup_context_slot(
            this as *mut InterpreterLookupContextSlotAssembler,
            FunctionId::LoadLookupSlot,
            ContextMode::HasContextCells,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::destroy(this as *mut InterpreterLookupContextSlotAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupContextSlotAssembler::construct(
            this as *mut InterpreterLookupContextSlotAssembler,
            state,
            bytecode,
            scale,
        );
        // LdaLookupContextSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
    }
}

impl rt::Destroy for LdaLookupContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupContextSlotAssembler) { LdaLookupContextSlotAssembler::destroy(this) }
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

impl LdaLookupContextSlotNoCellInsideTypeofAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupContextSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupContextSlotNoCellInsideTypeof, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaLookupContextSlotNoCellInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            478,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::lookup_context_slot(
            this as *mut InterpreterLookupContextSlotAssembler,
            FunctionId::LoadLookupSlotInsideTypeof,
            ContextMode::NoContextCells,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::destroy(this as *mut InterpreterLookupContextSlotAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupContextSlotAssembler::construct(
            this as *mut InterpreterLookupContextSlotAssembler,
            state,
            bytecode,
            scale,
        );
        // LdaLookupContextSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
    }
}

impl rt::Destroy for LdaLookupContextSlotNoCellInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupContextSlotNoCellInsideTypeofAssembler) {
        LdaLookupContextSlotNoCellInsideTypeofAssembler::destroy(this)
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

impl LdaLookupContextSlotInsideTypeofAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupContextSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupContextSlotInsideTypeof, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaLookupContextSlotInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            488,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::lookup_context_slot(
            this as *mut InterpreterLookupContextSlotAssembler,
            FunctionId::LoadLookupSlotInsideTypeof,
            ContextMode::HasContextCells,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::destroy(this as *mut InterpreterLookupContextSlotAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupContextSlotAssembler::construct(
            this as *mut InterpreterLookupContextSlotAssembler,
            state,
            bytecode,
            scale,
        );
        // LdaLookupContextSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
    }
}

impl rt::Destroy for LdaLookupContextSlotInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupContextSlotInsideTypeofAssembler) {
        LdaLookupContextSlotInsideTypeofAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLookupGlobalAssembler {
    pub base: InterpreterLoadGlobalAssembler,
}

impl InterpreterLookupGlobalAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterLoadGlobalAssembler::destroy(this as *mut InterpreterLoadGlobalAssembler);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterLoadGlobalAssembler::construct(
            this as *mut InterpreterLoadGlobalAssembler,
            state,
            bytecode,
            operand_scale,
        );
    }

    #[inline]
    pub unsafe fn lookup_global_slot(this: *mut Self, function_id: FunctionId) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let depth = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 2);
        rt::object!(
            slowpath = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        // Check for context extensions to allow the fast path
        CodeStubAssembler::goto_if_has_context_extension_up_to_depth(
            this as *mut CodeStubAssembler,
            context,
            depth,
            slowpath,
        );
        // Fast path does a normal load global
        let typeof_mode: TypeofMode = if matches!(function_id, FunctionId::LoadLookupSlotInsideTypeof) {
            TypeofMode::Inside
        } else {
            TypeofMode::NotInside
        };
        InterpreterLoadGlobalAssembler::lda_global(
            this as *mut InterpreterLoadGlobalAssembler,
            LOOKUP_GLOBAL_SLOT_SLOT_OPERAND_INDEX,
            LOOKUP_GLOBAL_SLOT_NAME_OPERAND_INDEX,
            typeof_mode,
        );
        // Slow path when we have to call out to the runtime
        bind!(this, slowpath);
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let result = CodeAssembler::call_runtime_object_function_id::<Name, Object>(
            this as *mut CodeAssembler,
            function_id,
            TNode::<Object>::from_t_node_context(context),
            name,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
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

impl LdaLookupGlobalSlotAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupGlobalSlot <name_index> <feedback_slot> <depth>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupGlobalSlot, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaLookupGlobalSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            536,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterLookupGlobalAssembler::lookup_global_slot(
            this as *mut InterpreterLookupGlobalAssembler,
            FunctionId::LoadLookupSlot,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterLookupGlobalAssembler::destroy(this as *mut InterpreterLookupGlobalAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupGlobalAssembler::construct(
            this as *mut InterpreterLookupGlobalAssembler,
            state,
            bytecode,
            scale,
        );
        // LdaLookupGlobalSlot <name_index> <feedback_slot> <depth>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
    }
}

impl rt::Destroy for LdaLookupGlobalSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupGlobalSlotAssembler) { LdaLookupGlobalSlotAssembler::destroy(this) }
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

impl LdaLookupGlobalSlotInsideTypeofAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupGlobalSlotInsideTypeof <name_index> <feedback_slot> <depth>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaLookupGlobalSlotInsideTypeof, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaLookupGlobalSlotInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            545,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterLookupGlobalAssembler::lookup_global_slot(
            this as *mut InterpreterLookupGlobalAssembler,
            FunctionId::LoadLookupSlotInsideTypeof,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterLookupGlobalAssembler::destroy(this as *mut InterpreterLookupGlobalAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupGlobalAssembler::construct(
            this as *mut InterpreterLookupGlobalAssembler,
            state,
            bytecode,
            scale,
        );
        // LdaLookupGlobalSlotInsideTypeof <name_index> <feedback_slot> <depth>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
    }
}

impl rt::Destroy for LdaLookupGlobalSlotInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupGlobalSlotInsideTypeofAssembler) {
        LdaLookupGlobalSlotInsideTypeofAssembler::destroy(this)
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

impl StaLookupSlotAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaLookupSlot <name_index> <flags>
        //
        // Store the object in accumulator to the object with the name in constant
        // pool entry |name_index|.
        rt::object!(assembler = Self::construct(state, Bytecode::StaLookupSlot, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StaLookupSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            553,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let bytecode_flags = InterpreterAssembler::bytecode_operand_flag8(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        rt::object!(
            sloppy = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            strict = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_2::<
                { BitFieldLanguageMode0U8::MASK_LANGUAGE_MODE },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(bytecode_flags),
            )),
            strict,
            sloppy,
            BranchHint::None,
        );
        bind!(this, strict);
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            CodeAssembler::call_runtime_function_id_2::<Name, Object>(
                this as *mut CodeAssembler,
                FunctionId::StoreLookupSlot_Strict,
                TNode::<Object>::from_t_node_context(context),
                name,
                value,
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, sloppy);
        {
            rt::object!(
                hoisting =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                ordinary =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            CodeAssembler::branch_integral_t(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_2::<{ BitFieldBool1U8::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_uint32_t(bytecode_flags),
                )),
                hoisting,
                ordinary,
                BranchHint::None,
            );
            bind!(this, hoisting);
            TypedCodeAssemblerVariable::<Object>::assign(
                var_result,
                CodeAssembler::call_runtime_function_id_2::<Name, Object>(
                    this as *mut CodeAssembler,
                    FunctionId::StoreLookupSlot_SloppyHoisting,
                    TNode::<Object>::from_t_node_context(context),
                    name,
                    value,
                ),
            );
            CodeAssembler::goto(this as *mut CodeAssembler, end);
            bind!(this, ordinary);
            TypedCodeAssemblerVariable::<Object>::assign(
                var_result,
                CodeAssembler::call_runtime_function_id_2::<Name, Object>(
                    this as *mut CodeAssembler,
                    FunctionId::StoreLookupSlot_Sloppy,
                    TNode::<Object>::from_t_node_context(context),
                    name,
                    value,
                ),
            );
            CodeAssembler::goto(this as *mut CodeAssembler, end);
        }
        bind!(this, end);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Object>::value(var_result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaLookupSlot <name_index> <flags>
        //
        // Store the object in accumulator to the object with the name in constant
        // pool entry |name_index|.
    }
}

impl rt::Destroy for StaLookupSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaLookupSlotAssembler) { StaLookupSlotAssembler::destroy(this) }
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

impl GetNamedPropertyAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // get_named_property <object> <name_index> <slot>
        //
        // Calls the LoadIC at FeedBackVector slot <slot> for <object> and the name at
        // constant pool entry <name_index>.
        rt::object!(assembler = Self::construct(state, Bytecode::GetNamedProperty, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GetNamedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            610,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        // Load receiver.
        let recv =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        // Load the name and context lazily.
        rt::object!(
            function_2<TNode<TaggedIndex>>,
            lazy_slot = function_2::<TNode<TaggedIndex>>::construct::<GetNamedPropertyAssemblerGenerateImplClosure_2>(
                GetNamedPropertyAssemblerGenerateImplClosure_2 { this_: this }
            )
        );
        rt::object!(
            function_2<TNode<Name>>,
            lazy_name = function_2::<TNode<Name>>::construct::<GetNamedPropertyAssemblerGenerateImplClosure>(
                GetNamedPropertyAssemblerGenerateImplClosure { this_: this }
            )
        );
        rt::object!(
            function_2<TNode<Context>>,
            lazy_context = function_2::<TNode<Context>>::construct::<GetNamedPropertyAssemblerGenerateImplClosure_3>(
                GetNamedPropertyAssemblerGenerateImplClosure_3 { this_: this }
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        rt::scoped!(ExitPoint, exit_point = ExitPoint::with_out(this as *mut CodeStubAssembler, done, var_result));
        rt::object!(accessor_asm = AccessorAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler)));
        rt::local!(lazy_p, LazyLoadICParameters);
        {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNode<Name>>);
            rt::temp!(t_3, function_2<TNode<Object>>);
            rt::temp!(t_4, function_2<TNode<TaggedIndex>>);
            *t.p() = function_2::<TNode<Context>>::new_copy(lazy_context);
            AccessorAssembler::make_lazy_load_ic_parameters(
                lazy_p,
                accessor_asm,
                t.live(),
                recv,
                {
                    function_2::<TNode<Object>>::construct_3::<*mut function_2<TNode<Name>>, function_2<TNode<Name>>>(
                        t_3.p(),
                        {
                            *t_2.p() = function_2::<TNode<Name>>::new_copy(lazy_name);
                            t_2.live()
                        },
                    );
                    t_3.live()
                },
                {
                    *t_4.p() = function_2::<TNode<TaggedIndex>>::new_copy(lazy_slot);
                    t_4.live()
                },
                feedback_vector,
                optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
            );
        }
        let _lazy_p = rt::guard(lazy_p);
        AccessorAssembler::load_ic_bytecode_handler(accessor_asm, lazy_p, &raw mut exit_point);
        bind!(this, done);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Object>::value(var_result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNamedPropertyAssemblerGenerateImplClosure_2 {
    pub this_: *mut GetNamedPropertyAssembler,
}

impl GetNamedPropertyAssemblerGenerateImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index((*this).this_ as *mut InterpreterAssembler, 2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNamedPropertyAssemblerGenerateImplClosure {
    pub this_: *mut GetNamedPropertyAssembler,
}

impl GetNamedPropertyAssemblerGenerateImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CodeAssemblerCheckedNode<Object, true> {
        CodeAssembler::cast_t_node::<Object>(
            (*this).this_ as *mut CodeAssembler,
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(
                (*this).this_ as *mut InterpreterAssembler,
                1,
            ),
            rt::EMPTY.as_ptr(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNamedPropertyAssemblerGenerateImplClosure_3 {
    pub this_: *mut GetNamedPropertyAssembler,
}

impl GetNamedPropertyAssemblerGenerateImplClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        InterpreterAssembler::get_context((*this).this_ as *mut InterpreterAssembler)
    }
}

impl GetNamedPropertyAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // get_named_property <object> <name_index> <slot>
        //
        // Calls the LoadIC at FeedBackVector slot <slot> for <object> and the name at
        // constant pool entry <name_index>.
    }
}

impl rt::Destroy for GetNamedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetNamedPropertyAssembler) { GetNamedPropertyAssembler::destroy(this) }
}

impl selftest_selection::Call<TNode<TaggedIndex>, 0> for GetNamedPropertyAssemblerGenerateImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        GetNamedPropertyAssemblerGenerateImplClosure_2::call(this)
    }
}

impl selftest_selection::Call<CodeAssemblerCheckedNode<Object, true>, 0>
    for GetNamedPropertyAssemblerGenerateImplClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> CodeAssemblerCheckedNode<Object, true> {
        GetNamedPropertyAssemblerGenerateImplClosure::call(this)
    }
}

impl selftest_selection::Call<TNode<Context>, 0> for GetNamedPropertyAssemblerGenerateImplClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GetNamedPropertyAssemblerGenerateImplClosure_3::call(this) }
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

impl GetNamedPropertyFromSuperAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // GetNamedPropertyFromSuper <receiver> <name_index> <slot>
        //
        // Calls the LoadSuperIC at FeedBackVector slot <slot> for <receiver>, home
        // object's prototype (home object in the accumulator) and the name at constant
        // pool entry <name_index>.
        rt::object!(assembler = Self::construct(state, Bytecode::GetNamedPropertyFromSuper, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GetNamedPropertyFromSuper".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            646,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let receiver = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let home_object = cast!(this, InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler));
        let home_object_prototype = TNode::<Object>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::load_map(this as *mut CodeStubAssembler, home_object),
        ));
        let name =
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 1);
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 2);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_builtin_t_node_t_node::<Object, Object, Object, TaggedIndex, HeapObject, Object>(
            this as *mut CodeAssembler,
            builtin::LoadSuperIC,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            home_object_prototype,
            name,
            slot,
            feedback_vector,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
        GetNamedPropertyFromSuperAssembler::destroy(this)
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

impl GetKeyedPropertyAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // GetKeyedProperty <object> <slot>
        //
        // Calls the KeyedLoadIC at FeedBackVector slot <slot> for <object> and the key
        // in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::GetKeyedProperty, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GetKeyedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            666,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 1);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            CodeAssembler::call_builtin_t_node_builtin::<Object, Object, TaggedIndex, HeapObject, Object>(
                this as *mut CodeAssembler,
                builtin::KeyedLoadIC,
                TNode::<Object>::from_t_node_context(context),
                object,
                name,
                slot,
                feedback_vector,
            ),
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Object>::value(var_result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // GetKeyedProperty <object> <slot>
        //
        // Calls the KeyedLoadIC at FeedBackVector slot <slot> for <object> and the key
        // in the accumulator.
    }
}

impl rt::Destroy for GetKeyedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetKeyedPropertyAssembler) { GetKeyedPropertyAssembler::destroy(this) }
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

impl GetEnumeratedKeyedPropertyAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // GetEnumeratedKeyedProperty <object> <enum_index> <cache_type> <slot>
        //
        // Calls the EnumeratedKeyedLoadIC at FeedBackVector slot <slot> for <object>
        // and the key in the accumulator. The key is coming from the each target of a
        // for-in loop.
        rt::object!(assembler = Self::construct(state, Bytecode::GetEnumeratedKeyedProperty, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GetEnumeratedKeyedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            685,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let enum_index =
            cast_3!(this, InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 1));
        let cache_type = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 2);
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 3);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            CodeAssembler::call_builtin_t_node_t_node_object::<Smi, Object, TaggedIndex, HeapObject>(
                this as *mut CodeAssembler,
                builtin::EnumeratedKeyedLoadIC,
                TNode::<Object>::from_t_node_context(context),
                object,
                name,
                enum_index,
                cache_type,
                slot,
                feedback_vector,
            ),
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Object>::value(var_result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
        GetEnumeratedKeyedPropertyAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterSetNamedPropertyAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterSetNamedPropertyAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn set_named_property(this: *mut Self, ic_builtin: Builtin, property_type: NamedPropertyType) {
        let object = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 1),
            rt::EMPTY.as_ptr(),
        ));
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 2);
        let maybe_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_builtin_t_node_t_node::<Object, Name, Object, TaggedIndex, HeapObject, Object>(
            this as *mut CodeAssembler,
            ic_builtin,
            TNode::<Object>::from_t_node_context(context),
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
        InterpreterAssembler::clobber_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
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

impl SetNamedPropertyAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // set_named_property <object> <name_index> <slot>
        //
        // Calls the StoreIC at FeedBackVector slot <slot> for <object> and
        // the name in constant pool entry <name_index> with the value in the
        // accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::SetNamedProperty, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetNamedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            733,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        // StoreIC is currently a base class for multiple property store operations
        // and contains mixed logic for named and keyed, set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetNamedIC as a subclass of StoreIC, which can be
        // called here.
        InterpreterSetNamedPropertyAssembler::set_named_property(
            this as *mut InterpreterSetNamedPropertyAssembler,
            builtin::StoreIC,
            NamedPropertyType::NotOwn,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterSetNamedPropertyAssembler::destroy(this as *mut InterpreterSetNamedPropertyAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterSetNamedPropertyAssembler::construct(
            this as *mut InterpreterSetNamedPropertyAssembler,
            state,
            bytecode,
            scale,
        );
        // set_named_property <object> <name_index> <slot>
        //
        // Calls the StoreIC at FeedBackVector slot <slot> for <object> and
        // the name in constant pool entry <name_index> with the value in the
        // accumulator.
    }
}

impl rt::Destroy for SetNamedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetNamedPropertyAssembler) { SetNamedPropertyAssembler::destroy(this) }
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

impl DefineNamedOwnPropertyAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // define_named_own_property <object> <name_index> <slot>
        //
        // Calls the define_named_own_ic at FeedBackVector slot <slot> for <object> and
        // the name in constant pool entry <name_index> with the value in the
        // accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::DefineNamedOwnProperty, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DefineNamedOwnProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            747,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterSetNamedPropertyAssembler::set_named_property(
            this as *mut InterpreterSetNamedPropertyAssembler,
            builtin::DefineNamedOwnIC,
            NamedPropertyType::Own,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterSetNamedPropertyAssembler::destroy(this as *mut InterpreterSetNamedPropertyAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterSetNamedPropertyAssembler::construct(
            this as *mut InterpreterSetNamedPropertyAssembler,
            state,
            bytecode,
            scale,
        );
        // define_named_own_property <object> <name_index> <slot>
        //
        // Calls the define_named_own_ic at FeedBackVector slot <slot> for <object> and
        // the name in constant pool entry <name_index> with the value in the
        // accumulator.
    }
}

impl rt::Destroy for DefineNamedOwnPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefineNamedOwnPropertyAssembler) { DefineNamedOwnPropertyAssembler::destroy(this) }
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

impl DefineNamedOwnPropertyInLiteralAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // define_named_own_property_in_literal <object> <name_index> <slot>
        //
        // Same as define_named_own_property, but only used for the initializing store of
        // a property of an object literal created from a boilerplate, where the
        // property still holds the uninitialized value. Optimizing compilers rely on
        // this.
        rt::object!(assembler = Self::construct(state, Bytecode::DefineNamedOwnPropertyInLiteral, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DefineNamedOwnPropertyInLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            758,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterSetNamedPropertyAssembler::set_named_property(
            this as *mut InterpreterSetNamedPropertyAssembler,
            builtin::DefineNamedOwnInLiteralIC,
            NamedPropertyType::Own,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterSetNamedPropertyAssembler::destroy(this as *mut InterpreterSetNamedPropertyAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterSetNamedPropertyAssembler::construct(
            this as *mut InterpreterSetNamedPropertyAssembler,
            state,
            bytecode,
            scale,
        );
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
        DefineNamedOwnPropertyInLiteralAssembler::destroy(this)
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

impl SetKeyedPropertyAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // set_keyed_property <object> <key> <slot>
        //
        // Calls the KeyedStoreIC at FeedbackVector slot <slot> for <object> and
        // the key <key> with the value in the accumulator. This could trigger
        // the setter and the set traps if necessary.
        rt::object!(assembler = Self::construct(state, Bytecode::SetKeyedProperty, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetKeyedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            768,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 1);
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 2);
        let maybe_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        // KeyedStoreIC is currently a base class for multiple keyed property store
        // operations and contains mixed logic for set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetKeyedIC as a subclass of KeyedStoreIC, which
        // can be called here.
        let result = CodeAssembler::call_builtin_t_node_t_node::<Object, Object, Object, TaggedIndex, HeapObject, Object>(
            this as *mut CodeAssembler,
            builtin::KeyedStoreIC,
            TNode::<Object>::from_t_node_context(context),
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
        InterpreterAssembler::clobber_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // set_keyed_property <object> <key> <slot>
        //
        // Calls the KeyedStoreIC at FeedbackVector slot <slot> for <object> and
        // the key <key> with the value in the accumulator. This could trigger
        // the setter and the set traps if necessary.
    }
}

impl rt::Destroy for SetKeyedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetKeyedPropertyAssembler) { SetKeyedPropertyAssembler::destroy(this) }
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

impl DefineKeyedOwnPropertyAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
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
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DefineKeyedOwnProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            801,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 1);
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let flags = CodeStubAssembler::smi_from_int32(
            this as *mut CodeStubAssembler,
            CodeAssembler::unchecked_cast_t_node::<Uint32T, Int32T>(
                this as *mut CodeAssembler,
                InterpreterAssembler::bytecode_operand_flag8(this as *mut InterpreterAssembler, 2),
            ),
        );
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 3);
        let maybe_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_builtin_t_node_t_node_object::<Object, Smi, TaggedIndex, HeapObject>(
            this as *mut CodeAssembler,
            builtin::DefineKeyedOwnIC,
            TNode::<Object>::from_t_node_context(context),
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
        InterpreterAssembler::clobber_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
    unsafe fn destroy(this: *mut DefineKeyedOwnPropertyAssembler) { DefineKeyedOwnPropertyAssembler::destroy(this) }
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

impl StaInArrayLiteralAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaInArrayLiteral <array> <index> <slot>
        //
        // Calls the StoreInArrayLiteralIC at FeedbackVector slot <slot> for <array> and
        // the key <index> with the value in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::StaInArrayLiteral, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StaInArrayLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            827,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let array = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let index = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 1);
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 2);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_builtin_t_node_t_node::<Object, Object, Object, TaggedIndex, HeapObject, Object>(
            this as *mut CodeAssembler,
            builtin::StoreInArrayLiteralIC,
            TNode::<Object>::from_t_node_context(context),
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
        InterpreterAssembler::clobber_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaInArrayLiteral <array> <index> <slot>
        //
        // Calls the StoreInArrayLiteralIC at FeedbackVector slot <slot> for <array> and
        // the key <index> with the value in the accumulator.
    }
}

impl rt::Destroy for StaInArrayLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaInArrayLiteralAssembler) { StaInArrayLiteralAssembler::destroy(this) }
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

impl DefineKeyedOwnPropertyInLiteralAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // define_keyed_own_property_in_literal <object> <name> <flags> <slot>
        //
        // Define a property <name> with value from the accumulator in <object>.
        // Property attributes and whether set_function_name are stored in
        // DefineKeyedOwnPropertyInLiteralFlags <flags>.
        //
        // This definition is not observable and is used only for definitions
        // in object or class literals.
        rt::object!(assembler = Self::construct(state, Bytecode::DefineKeyedOwnPropertyInLiteral, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DefineKeyedOwnPropertyInLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            855,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 1);
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let flags = CodeStubAssembler::smi_from_int32(
            this as *mut CodeStubAssembler,
            CodeAssembler::unchecked_cast_t_node::<Uint32T, Int32T>(
                this as *mut CodeAssembler,
                InterpreterAssembler::bytecode_operand_flag8(this as *mut InterpreterAssembler, 2),
            ),
        );
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 3);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        CodeAssembler::call_runtime_object_heap_object(
            this as *mut CodeAssembler,
            FunctionId::DefineKeyedOwnPropertyInLiteral,
            TNode::<Object>::from_t_node_context(context),
            object,
            name,
            value,
            flags,
            feedback_vector,
            slot,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
        DefineKeyedOwnPropertyInLiteralAssembler::destroy(this)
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

impl LdaModuleVariableAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // lda_module_variable <cell_index> <depth>
        //
        // Load the contents of a module variable into the accumulator.  The variable is
        // identified by <cell_index>.  <depth> is the depth of the current context
        // relative to the module context.
        rt::object!(assembler = Self::construct(state, Bytecode::LdaModuleVariable, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LdaModuleVariable".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            876,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let cell_index = InterpreterAssembler::bytecode_operand_imm_int_ptr(this as *mut InterpreterAssembler, 0);
        let depth = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 1);
        let module_context = InterpreterAssembler::get_context_at_depth(
            this as *mut InterpreterAssembler,
            InterpreterAssembler::get_context(this as *mut InterpreterAssembler),
            depth,
        );
        let module =
            <CodeAssemblerCheckedNode<Object, true>>::to_source_text_module_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                this as *mut CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    module_context,
                    ContextField::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        rt::object!(
            if_export = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_import = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(cell_index),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0)),
            )),
            if_export,
            if_import,
            BranchHint::None,
        );
        bind!(this, if_export);
        let regular_exports = CodeStubAssembler::load_object_field_fixed_array(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_source_text_module(module),
            offset_of!(SourceTextModule, regular_exports) as i32,
        );
        // The actual array index is (cell_index - 1).
        let export_index = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            cell_index,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 1),
        );
        let cell = <CodeAssemblerCheckedNode<Object, true>>::to_cell_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            this as *mut CodeAssembler,
            CodeStubAssembler::load_fixed_array_element_t_node::<IntPtrT>(
                this as *mut CodeStubAssembler,
                regular_exports,
                export_index,
                0,
                CheckBounds::Always,
            ),
            rt::EMPTY.as_ptr(),
        ));
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_cell(cell),
                offset_of!(Cell, maybe_value) as i32,
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, if_import);
        let regular_imports = CodeStubAssembler::load_object_field_fixed_array(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_source_text_module(module),
            offset_of!(SourceTextModule, regular_imports) as i32,
        );
        // The actual array index is (-cell_index - 1).
        let import_index = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, -1),
            cell_index,
        );
        let cell = <CodeAssemblerCheckedNode<Object, true>>::to_cell_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            this as *mut CodeAssembler,
            CodeStubAssembler::load_fixed_array_element_t_node::<IntPtrT>(
                this as *mut CodeStubAssembler,
                regular_imports,
                import_index,
                0,
                CheckBounds::Always,
            ),
            rt::EMPTY.as_ptr(),
        ));
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_cell(cell),
                offset_of!(Cell, maybe_value) as i32,
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, end);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // lda_module_variable <cell_index> <depth>
        //
        // Load the contents of a module variable into the accumulator.  The variable is
        // identified by <cell_index>.  <depth> is the depth of the current context
        // relative to the module context.
    }
}

impl rt::Destroy for LdaModuleVariableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaModuleVariableAssembler) { LdaModuleVariableAssembler::destroy(this) }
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

impl StaModuleVariableAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // sta_module_variable <cell_index> <depth>
        //
        // Store accumulator to the module variable identified by <cell_index>.
        // <depth> is the depth of the current context relative to the module context.
        rt::object!(assembler = Self::construct(state, Bytecode::StaModuleVariable, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StaModuleVariable".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            920,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let cell_index = InterpreterAssembler::bytecode_operand_imm_int_ptr(this as *mut InterpreterAssembler, 0);
        let depth = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 1);
        let module_context = InterpreterAssembler::get_context_at_depth(
            this as *mut InterpreterAssembler,
            InterpreterAssembler::get_context(this as *mut InterpreterAssembler),
            depth,
        );
        let module =
            <CodeAssemblerCheckedNode<Object, true>>::to_source_text_module_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                this as *mut CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    module_context,
                    ContextField::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        rt::object!(
            if_export = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_import = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(cell_index),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0)),
            )),
            if_export,
            if_import,
            BranchHint::None,
        );
        bind!(this, if_export);
        let regular_exports = CodeStubAssembler::load_object_field_fixed_array(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_source_text_module(module),
            offset_of!(SourceTextModule, regular_exports) as i32,
        );
        // The actual array index is (cell_index - 1).
        let export_index = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            cell_index,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 1),
        );
        let cell = cast!(
            this,
            CodeStubAssembler::load_fixed_array_element_t_node::<IntPtrT>(
                this as *mut CodeStubAssembler,
                regular_exports,
                export_index,
                0,
                CheckBounds::Always
            )
        );
        CodeStubAssembler::store_object_field_object(
            this as *mut CodeStubAssembler,
            cell,
            offset_of!(Cell, maybe_value) as i32,
            value,
        );
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, if_import);
        // Not supported (probably never).
        InterpreterAssembler::abort(this as *mut InterpreterAssembler, AbortReason::UnsupportedModuleOperation);
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, end);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // sta_module_variable <cell_index> <depth>
        //
        // Store accumulator to the module variable identified by <cell_index>.
        // <depth> is the depth of the current context relative to the module context.
    }
}

impl rt::Destroy for StaModuleVariableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaModuleVariableAssembler) { StaModuleVariableAssembler::destroy(this) }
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

impl PushContextAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // push_context <context>
        //
        // Saves the current context in <context>, and pushes the accumulator as the
        // new current context.
        rt::object!(assembler = Self::construct(state, Bytecode::PushContext, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"PushContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            960,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let new_context =
            <CodeAssemblerCheckedNode<Object, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let old_context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        InterpreterAssembler::store_register_at_operand_index(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_context(old_context),
            0,
        );
        InterpreterAssembler::set_context(this as *mut InterpreterAssembler, new_context);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // push_context <context>
        //
        // Saves the current context in <context>, and pushes the accumulator as the
        // new current context.
    }
}

impl rt::Destroy for PushContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PushContextAssembler) { PushContextAssembler::destroy(this) }
}

/// pop_context <context>
///
/// Pops the current context and sets <context> as the new context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PopContextAssembler {
    pub base: InterpreterAssembler,
}

impl PopContextAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // pop_context <context>
        //
        // Pops the current context and sets <context> as the new context.
        rt::object!(assembler = Self::construct(state, Bytecode::PopContext, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"PopContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            971,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context =
            <CodeAssemblerCheckedNode<Object, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        InterpreterAssembler::set_context(this as *mut InterpreterAssembler, context);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // pop_context <context>
        //
        // Pops the current context and sets <context> as the new context.
    }
}

impl rt::Destroy for PopContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PopContextAssembler) { PopContextAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBinaryOpAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterBinaryOpAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn binary_op_with_embedded_feedback_without_dispatch(this: *mut Self, generator: rt::MemberFn) {
        let lhs = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let rhs = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::bytecode_array_tagged_pointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::bytecode_operand_offset(
            this as *mut InterpreterAssembler,
            EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        rt::object!(binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            generator.get::<unsafe fn(
                *mut BinaryOpAssembler,
                *const function_2<TNode<Context>>,
                usize,
                usize,
                *const function_102,
                bool,
            ) -> TNode<Object>, _>(binop_asm)(
                generator.adjust(binop_asm),
                {
                    function_2::<TNode<Context>>::construct::<BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure>(
                        t.p(),
                        BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure { context },
                    );
                    t.live()
                },
                rt::same_bytes(lhs),
                rt::same_bytes(rhs),
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                /* rhs_known_smi= */ false,
            )
        };
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure {
    pub context: TNode<Context>,
}

impl BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

impl InterpreterBinaryOpAssembler {
    #[inline]
    pub unsafe fn binary_op_with_embedded_feedback(this: *mut Self, generator: rt::MemberFn) {
        Self::binary_op_with_embedded_feedback_without_dispatch(this, generator);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn binary_op_with_feedback_without_dispatch(this: *mut Self, generator: rt::MemberFn) {
        let lhs = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let rhs = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let slot_index = InterpreterAssembler::bytecode_operand_feedback_slot(this as *mut InterpreterAssembler, 1);
        let maybe_feedback_vector =
            InterpreterAssembler::load_feedback_vector_or_undefined_if_jitless(this as *mut InterpreterAssembler);
        rt::object!(binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNode<HeapObject>>);
            generator.get::<unsafe fn(
                *mut BinaryOpAssembler,
                *const function_2<TNode<Context>>,
                usize,
                usize,
                usize,
                *const function_2<TNode<HeapObject>>,
                i32,
                bool,
            ) -> TNode<Object>, _>(binop_asm)(
                generator.adjust(binop_asm),
                {
                    function_2::<TNode<Context>>::construct::<
                        InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure,
                    >(
                        t.p(), InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure { context }
                    );
                    t.live()
                },
                rt::same_bytes(lhs),
                rt::same_bytes(rhs),
                rt::same_bytes(slot_index),
                {
                    function_2::<TNode<HeapObject>>::construct::<
                        InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2,
                    >(
                        t_2.p(),
                        InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2 {
                            maybe_feedback_vector,
                        },
                    );
                    t_2.live()
                },
                BINARY_OP_WITH_FEEDBACK_WITHOUT_DISPATCH_MODE as i32,
                false,
            )
        };
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
    }
}

pub const BINARY_OP_WITH_FEEDBACK_WITHOUT_DISPATCH_MODE: UpdateFeedbackMode = UpdateFeedbackMode::OptionalFeedback;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure {
    pub context: TNode<Context>,
}

impl InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2 {
    pub maybe_feedback_vector: TNodeFeedbackVector,
}

impl InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeFeedbackVector { (*this).maybe_feedback_vector }
}

impl InterpreterBinaryOpAssembler {
    #[inline]
    pub unsafe fn binary_op_smi_with_embedded_feedback(this: *mut Self, generator: rt::MemberFn) {
        let lhs = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let rhs = InterpreterAssembler::bytecode_operand_imm_smi(this as *mut InterpreterAssembler, 0);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::bytecode_array_tagged_pointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::bytecode_operand_offset(
            this as *mut InterpreterAssembler,
            EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        rt::object!(binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            generator.get::<unsafe fn(
                *mut BinaryOpAssembler,
                *const function_2<TNode<Context>>,
                usize,
                usize,
                *const function_102,
                bool,
            ) -> TNode<Object>, _>(binop_asm)(
                generator.adjust(binop_asm),
                {
                    function_2::<TNode<Context>>::construct::<BinaryOpSmiWithEmbeddedFeedbackClosure>(
                        t.p(),
                        BinaryOpSmiWithEmbeddedFeedbackClosure { context },
                    );
                    t.live()
                },
                rt::same_bytes(lhs),
                rt::same_bytes(TNode::<Object>::from_t_node_smi(rhs)),
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                /* rhs_known_smi= */ true,
            )
        };
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpSmiWithEmbeddedFeedbackClosure {
    pub context: TNode<Context>,
}

impl BinaryOpSmiWithEmbeddedFeedbackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

impl selftest_selection::Call<TNode<Context>, 0> for BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        BinaryOpWithEmbeddedFeedbackWithoutDispatchClosure::call(this)
    }
}

impl selftest_selection::Call<TNode<Context>, 0>
    for InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure::call(this)
    }
}

impl selftest_selection::Call<TNodeFeedbackVector, 0>
    for InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeFeedbackVector {
        InterpreterBinaryOpAssemblerBinaryOpWithFeedbackWithoutDispatchClosure_2::call(this)
    }
}

impl selftest_selection::Call<TNode<Context>, 0> for BinaryOpSmiWithEmbeddedFeedbackClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { BinaryOpSmiWithEmbeddedFeedbackClosure::call(this) }
}

/// Add <src>
///
/// Add register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl AddAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Add <src>
        //
        // Add register <src> to accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Add, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Add".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1053,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBinaryOpAssembler::binary_op_with_embedded_feedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_add_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        *const function_102,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBinaryOpAssembler::destroy(this as *mut InterpreterBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // Add <src>
        //
        // Add register <src> to accumulator.
    }
}

impl rt::Destroy for AddAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddAssembler) { AddAssembler::destroy(this) }
}

/// add_string_constant_internalize <src>
///
/// Add register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddStringConstantInternalizeAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl AddStringConstantInternalizeAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // add_string_constant_internalize <src>
        //
        // Add register <src> to accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Add_StringConstant_Internalize, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Add_StringConstant_Internalize".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1060,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let as_variant = CodeAssembler::unchecked_cast_t_node::<Uint32T, Int32T>(
            this as *mut CodeAssembler,
            InterpreterAssembler::bytecode_operand_flag8(this as *mut InterpreterAssembler, 2),
        );
        let lhs_is_sc = CodeAssembler::int32_constant(
            this as *mut CodeAssembler,
            AddStringConstantAndInternalizeVariant::LhsIsStringConstant as i32,
        );
        rt::object!(
            if_lhs_is_string_constant =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rhs_is_string_constant =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                this as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_int32_t(as_variant),
                TNode::<Word32T>::from_t_node_int32_t(lhs_is_sc),
            )),
            if_lhs_is_string_constant,
            if_rhs_is_string_constant,
            BranchHint::None,
        );
        bind!(this, if_lhs_is_string_constant);
        InterpreterBinaryOpAssembler::binary_op_with_feedback_without_dispatch(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_add_lhs_is_string_constant_internalize_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        usize,
                        *const function_2<TNode<HeapObject>>,
                        i32,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, done);
        bind!(this, if_rhs_is_string_constant);
        InterpreterBinaryOpAssembler::binary_op_with_feedback_without_dispatch(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_add_rhs_is_string_constant_internalize_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        usize,
                        *const function_2<TNode<HeapObject>>,
                        i32,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, done);
        bind!(this, done);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBinaryOpAssembler::destroy(this as *mut InterpreterBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // add_string_constant_internalize <src>
        //
        // Add register <src> to accumulator.
    }
}

impl rt::Destroy for AddStringConstantInternalizeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddStringConstantInternalizeAssembler) {
        AddStringConstantInternalizeAssembler::destroy(this)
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

impl SubAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Sub <src>
        //
        // Subtract register <src> from accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Sub, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Sub".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1096,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBinaryOpAssembler::binary_op_with_embedded_feedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_subtract_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        *const function_102,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBinaryOpAssembler::destroy(this as *mut InterpreterBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // Sub <src>
        //
        // Subtract register <src> from accumulator.
    }
}

impl rt::Destroy for SubAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubAssembler) { SubAssembler::destroy(this) }
}

/// Mul <src>
///
/// Multiply accumulator by register <src>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MulAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl MulAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Mul <src>
        //
        // Multiply accumulator by register <src>.
        rt::object!(assembler = Self::construct(state, Bytecode::Mul, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Mul".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1104,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBinaryOpAssembler::binary_op_with_embedded_feedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_multiply_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        *const function_102,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBinaryOpAssembler::destroy(this as *mut InterpreterBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // Mul <src>
        //
        // Multiply accumulator by register <src>.
    }
}

impl rt::Destroy for MulAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MulAssembler) { MulAssembler::destroy(this) }
}

/// Div <src>
///
/// Divide register <src> by accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl DivAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Div <src>
        //
        // Divide register <src> by accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Div, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Div".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1112,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBinaryOpAssembler::binary_op_with_embedded_feedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_divide_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        *const function_102,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBinaryOpAssembler::destroy(this as *mut InterpreterBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // Div <src>
        //
        // Divide register <src> by accumulator.
    }
}

impl rt::Destroy for DivAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivAssembler) { DivAssembler::destroy(this) }
}

/// Mod <src>
///
/// Modulo register <src> by accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl ModAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Mod <src>
        //
        // Modulo register <src> by accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Mod, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Mod".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1119,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBinaryOpAssembler::binary_op_with_embedded_feedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_modulus_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        *const function_102,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBinaryOpAssembler::destroy(this as *mut InterpreterBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // Mod <src>
        //
        // Modulo register <src> by accumulator.
    }
}

impl rt::Destroy for ModAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModAssembler) { ModAssembler::destroy(this) }
}

/// Exp <src>
///
/// Exponentiate register <src> (base) with accumulator (exponent).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl ExpAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Exp <src>
        //
        // Exponentiate register <src> (base) with accumulator (exponent).
        rt::object!(assembler = Self::construct(state, Bytecode::Exp, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Exp".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1127,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBinaryOpAssembler::binary_op_with_embedded_feedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_exponentiate_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        *const function_102,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBinaryOpAssembler::destroy(this as *mut InterpreterBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // Exp <src>
        //
        // Exponentiate register <src> (base) with accumulator (exponent).
    }
}

impl rt::Destroy for ExpAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpAssembler) { ExpAssembler::destroy(this) }
}

/// AddSmi <imm>
///
/// Adds an immediate value <imm> to the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl AddSmiAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // AddSmi <imm>
        //
        // Adds an immediate value <imm> to the value in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::AddSmi, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AddSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1135,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBinaryOpAssembler::binary_op_smi_with_embedded_feedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_add_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        *const function_102,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBinaryOpAssembler::destroy(this as *mut InterpreterBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // AddSmi <imm>
        //
        // Adds an immediate value <imm> to the value in the accumulator.
    }
}

impl rt::Destroy for AddSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddSmiAssembler) { AddSmiAssembler::destroy(this) }
}

/// SubSmi <imm>
///
/// Subtracts an immediate value <imm> from the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl SubSmiAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // SubSmi <imm>
        //
        // Subtracts an immediate value <imm> from the value in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::SubSmi, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SubSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1142,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBinaryOpAssembler::binary_op_smi_with_embedded_feedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_subtract_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        *const function_102,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBinaryOpAssembler::destroy(this as *mut InterpreterBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // SubSmi <imm>
        //
        // Subtracts an immediate value <imm> from the value in the accumulator.
    }
}

impl rt::Destroy for SubSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubSmiAssembler) { SubSmiAssembler::destroy(this) }
}

/// MulSmi <imm>
///
/// Multiplies an immediate value <imm> to the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MulSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl MulSmiAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // MulSmi <imm>
        //
        // Multiplies an immediate value <imm> to the value in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::MulSmi, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MulSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1150,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBinaryOpAssembler::binary_op_smi_with_embedded_feedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_multiply_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        *const function_102,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBinaryOpAssembler::destroy(this as *mut InterpreterBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // MulSmi <imm>
        //
        // Multiplies an immediate value <imm> to the value in the accumulator.
    }
}

impl rt::Destroy for MulSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MulSmiAssembler) { MulSmiAssembler::destroy(this) }
}

/// DivSmi <imm>
///
/// Divides the value in the accumulator by immediate value <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl DivSmiAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // DivSmi <imm>
        //
        // Divides the value in the accumulator by immediate value <imm>.
        rt::object!(assembler = Self::construct(state, Bytecode::DivSmi, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DivSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1158,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBinaryOpAssembler::binary_op_smi_with_embedded_feedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_divide_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        *const function_102,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBinaryOpAssembler::destroy(this as *mut InterpreterBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // DivSmi <imm>
        //
        // Divides the value in the accumulator by immediate value <imm>.
    }
}

impl rt::Destroy for DivSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivSmiAssembler) { DivSmiAssembler::destroy(this) }
}

/// ModSmi <imm>
///
/// Modulo accumulator by immediate value <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl ModSmiAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ModSmi <imm>
        //
        // Modulo accumulator by immediate value <imm>.
        rt::object!(assembler = Self::construct(state, Bytecode::ModSmi, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ModSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1166,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBinaryOpAssembler::binary_op_smi_with_embedded_feedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_modulus_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        *const function_102,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBinaryOpAssembler::destroy(this as *mut InterpreterBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // ModSmi <imm>
        //
        // Modulo accumulator by immediate value <imm>.
    }
}

impl rt::Destroy for ModSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModSmiAssembler) { ModSmiAssembler::destroy(this) }
}

/// ExpSmi <imm>
///
/// Exponentiate accumulator (base) with immediate value <imm> (exponent).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl ExpSmiAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ExpSmi <imm>
        //
        // Exponentiate accumulator (base) with immediate value <imm> (exponent).
        rt::object!(assembler = Self::construct(state, Bytecode::ExpSmi, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ExpSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1174,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBinaryOpAssembler::binary_op_smi_with_embedded_feedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::generate_exponentiate_with_feedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const function_2<TNode<Context>>,
                        usize,
                        usize,
                        *const function_102,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBinaryOpAssembler::destroy(this as *mut InterpreterBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::construct(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // ExpSmi <imm>
        //
        // Exponentiate accumulator (base) with immediate value <imm> (exponent).
    }
}

impl rt::Destroy for ExpSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpSmiAssembler) { ExpSmiAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBitwiseBinaryOpAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterBitwiseBinaryOpAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn bitwise_binary_op_with_embedded_feedback(this: *mut Self, bitwise_op: Operation) {
        let left = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let right = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::bytecode_array_tagged_pointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::bytecode_operand_offset(
            this as *mut InterpreterAssembler,
            EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        rt::object!(binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<BitwiseBinaryOpWithEmbeddedFeedbackClosure>(
                t.p(),
                BitwiseBinaryOpWithEmbeddedFeedbackClosure { context },
            );
            BinaryOpAssembler::generate_bitwise_binary_op_with_feedback(
                binop_asm,
                bitwise_op,
                left,
                right,
                t.live(),
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                /* rhs_known_smi= */ false,
            )
        };
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseBinaryOpWithEmbeddedFeedbackClosure {
    pub context: TNode<Context>,
}

impl BitwiseBinaryOpWithEmbeddedFeedbackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

impl InterpreterBitwiseBinaryOpAssembler {
    #[inline]
    pub unsafe fn bitwise_binary_smi_op_with_embedded_feedback(this: *mut Self, bitwise_op: Operation) {
        let left = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let right = InterpreterAssembler::bytecode_operand_imm_smi(this as *mut InterpreterAssembler, 0);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::bytecode_array_tagged_pointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::bytecode_operand_offset(
            this as *mut InterpreterAssembler,
            EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        rt::object!(binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            BinaryOpAssembler::generate_bitwise_binary_op_with_feedback(
                binop_asm,
                bitwise_op,
                left,
                TNode::<Object>::from_t_node_smi(right),
                {
                    function_2::<TNode<Context>>::construct::<BitwiseBinarySmiOpWithEmbeddedFeedbackClosure>(
                        t.p(),
                        BitwiseBinarySmiOpWithEmbeddedFeedbackClosure { context },
                    );
                    t.live()
                },
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                /* rhs_known_smi= */ true,
            )
        };
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseBinarySmiOpWithEmbeddedFeedbackClosure {
    pub context: TNode<Context>,
}

impl BitwiseBinarySmiOpWithEmbeddedFeedbackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

impl selftest_selection::Call<TNode<Context>, 0> for BitwiseBinaryOpWithEmbeddedFeedbackClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { BitwiseBinaryOpWithEmbeddedFeedbackClosure::call(this) }
}

impl selftest_selection::Call<TNode<Context>, 0> for BitwiseBinarySmiOpWithEmbeddedFeedbackClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { BitwiseBinarySmiOpWithEmbeddedFeedbackClosure::call(this) }
}

/// BitwiseOr <src>
///
/// BitwiseOr register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl BitwiseOrAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseOr <src>
        //
        // BitwiseOr register <src> to accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseOr, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseOr".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1228,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::bitwise_binary_op_with_embedded_feedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            Operation::BitwiseOr,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::destroy(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // BitwiseOr <src>
        //
        // BitwiseOr register <src> to accumulator.
    }
}

impl rt::Destroy for BitwiseOrAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrAssembler) { BitwiseOrAssembler::destroy(this) }
}

/// BitwiseXor <src>
///
/// BitwiseXor register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl BitwiseXorAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseXor <src>
        //
        // BitwiseXor register <src> to accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseXor, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseXor".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1235,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::bitwise_binary_op_with_embedded_feedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            Operation::BitwiseXor,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::destroy(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // BitwiseXor <src>
        //
        // BitwiseXor register <src> to accumulator.
    }
}

impl rt::Destroy for BitwiseXorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorAssembler) { BitwiseXorAssembler::destroy(this) }
}

/// BitwiseAnd <src>
///
/// BitwiseAnd register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl BitwiseAndAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseAnd <src>
        //
        // BitwiseAnd register <src> to accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseAnd, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseAnd".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1242,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::bitwise_binary_op_with_embedded_feedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            Operation::BitwiseAnd,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::destroy(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // BitwiseAnd <src>
        //
        // BitwiseAnd register <src> to accumulator.
    }
}

impl rt::Destroy for BitwiseAndAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndAssembler) { BitwiseAndAssembler::destroy(this) }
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

impl ShiftLeftAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ShiftLeft <src>
        //
        // Left shifts register <src> by the count specified in the accumulator.
        // Register <src> is converted to an int32 and the accumulator to uint32
        // before the operation. 5 lsb bits from the accumulator are used as count
        // i.e. <src> << (accumulator & 0x1F).
        rt::object!(assembler = Self::construct(state, Bytecode::ShiftLeft, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftLeft".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1252,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::bitwise_binary_op_with_embedded_feedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            Operation::ShiftLeft,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::destroy(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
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
    unsafe fn destroy(this: *mut ShiftLeftAssembler) { ShiftLeftAssembler::destroy(this) }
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

impl ShiftRightAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ShiftRight <src>
        //
        // Right shifts register <src> by the count specified in the accumulator.
        // Result is sign extended. Register <src> is converted to an int32 and the
        // accumulator to uint32 before the operation. 5 lsb bits from the accumulator
        // are used as count i.e. <src> >> (accumulator & 0x1F).
        rt::object!(assembler = Self::construct(state, Bytecode::ShiftRight, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRight".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1262,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::bitwise_binary_op_with_embedded_feedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            Operation::ShiftRight,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::destroy(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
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
    unsafe fn destroy(this: *mut ShiftRightAssembler) { ShiftRightAssembler::destroy(this) }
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

impl ShiftRightLogicalAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ShiftRightLogical <src>
        //
        // Right Shifts register <src> by the count specified in the accumulator.
        // Result is zero-filled. The accumulator and register <src> are converted to
        // uint32 before the operation 5 lsb bits from the accumulator are used as
        // count i.e. <src> << (accumulator & 0x1F).
        rt::object!(assembler = Self::construct(state, Bytecode::ShiftRightLogical, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRightLogical".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1272,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::bitwise_binary_op_with_embedded_feedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            Operation::ShiftRightLogical,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::destroy(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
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
    unsafe fn destroy(this: *mut ShiftRightLogicalAssembler) { ShiftRightLogicalAssembler::destroy(this) }
}

/// BitwiseOrSmi <imm>
///
/// BitwiseOrSmi accumulator with <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl BitwiseOrSmiAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseOrSmi <imm>
        //
        // BitwiseOrSmi accumulator with <imm>.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseOrSmi, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseOrSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1279,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::bitwise_binary_smi_op_with_embedded_feedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            Operation::BitwiseOr,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::destroy(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // BitwiseOrSmi <imm>
        //
        // BitwiseOrSmi accumulator with <imm>.
    }
}

impl rt::Destroy for BitwiseOrSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrSmiAssembler) { BitwiseOrSmiAssembler::destroy(this) }
}

/// BitwiseXorSmi <imm>
///
/// BitwiseXorSmi accumulator with <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl BitwiseXorSmiAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseXorSmi <imm>
        //
        // BitwiseXorSmi accumulator with <imm>.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseXorSmi, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseXorSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1286,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::bitwise_binary_smi_op_with_embedded_feedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            Operation::BitwiseXor,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::destroy(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // BitwiseXorSmi <imm>
        //
        // BitwiseXorSmi accumulator with <imm>.
    }
}

impl rt::Destroy for BitwiseXorSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorSmiAssembler) { BitwiseXorSmiAssembler::destroy(this) }
}

/// BitwiseAndSmi <imm>
///
/// BitwiseAndSmi accumulator with <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl BitwiseAndSmiAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseAndSmi <imm>
        //
        // BitwiseAndSmi accumulator with <imm>.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseAndSmi, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseAndSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1293,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::bitwise_binary_smi_op_with_embedded_feedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            Operation::BitwiseAnd,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::destroy(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // BitwiseAndSmi <imm>
        //
        // BitwiseAndSmi accumulator with <imm>.
    }
}

impl rt::Destroy for BitwiseAndSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndSmiAssembler) { BitwiseAndSmiAssembler::destroy(this) }
}

/// BitwiseNot <feedback_index>
///
/// Perform bitwise-not on the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotAssembler {
    pub base: InterpreterAssembler,
}

impl BitwiseNotAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseNot <feedback_index>
        //
        // Perform bitwise-not on the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::BitwiseNot, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseNot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1302,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::bytecode_array_tagged_pointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::bytecode_operand_offset(
            this as *mut InterpreterAssembler,
            UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        rt::object!(unary_op_asm = UnaryOpAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_102);
            UnaryOpAssembler::make_embedded_feedback_updater(t.p(), unary_op_asm, bytecode_array, feedback_offset);
            UnaryOpAssembler::generate_bitwise_not_with_feedback(unary_op_asm, context, value, t.live())
        };
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // BitwiseNot <feedback_index>
        //
        // Perform bitwise-not on the accumulator.
    }
}

impl rt::Destroy for BitwiseNotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotAssembler) { BitwiseNotAssembler::destroy(this) }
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

impl ShiftLeftSmiAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ShiftLeftSmi <imm>
        //
        // Left shifts accumulator by the count specified in <imm>.
        // The accumulator is converted to an int32 before the operation. The 5
        // lsb bits from <imm> are used as count i.e. <src> << (<imm> & 0x1F).
        rt::object!(assembler = Self::construct(state, Bytecode::ShiftLeftSmi, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftLeftSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1326,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::bitwise_binary_smi_op_with_embedded_feedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            Operation::ShiftLeft,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::destroy(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // ShiftLeftSmi <imm>
        //
        // Left shifts accumulator by the count specified in <imm>.
        // The accumulator is converted to an int32 before the operation. The 5
        // lsb bits from <imm> are used as count i.e. <src> << (<imm> & 0x1F).
    }
}

impl rt::Destroy for ShiftLeftSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftSmiAssembler) { ShiftLeftSmiAssembler::destroy(this) }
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

impl ShiftRightSmiAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ShiftRightSmi <imm>
        //
        // Right shifts accumulator by the count specified in <imm>. Result is sign
        // extended. The accumulator is converted to an int32 before the operation. The
        // 5 lsb bits from <imm> are used as count i.e. <src> >> (<imm> & 0x1F).
        rt::object!(assembler = Self::construct(state, Bytecode::ShiftRightSmi, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRightSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1335,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::bitwise_binary_smi_op_with_embedded_feedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            Operation::ShiftRight,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::destroy(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // ShiftRightSmi <imm>
        //
        // Right shifts accumulator by the count specified in <imm>. Result is sign
        // extended. The accumulator is converted to an int32 before the operation. The
        // 5 lsb bits from <imm> are used as count i.e. <src> >> (<imm> & 0x1F).
    }
}

impl rt::Destroy for ShiftRightSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightSmiAssembler) { ShiftRightSmiAssembler::destroy(this) }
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

impl ShiftRightLogicalSmiAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ShiftRightLogicalSmi <imm>
        //
        // Right shifts accumulator by the count specified in <imm>. Result is zero
        // extended. The accumulator is converted to an int32 before the operation. The
        // 5 lsb bits from <imm> are used as count i.e. <src> >>> (<imm> & 0x1F).
        rt::object!(assembler = Self::construct(state, Bytecode::ShiftRightLogicalSmi, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRightLogicalSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1344,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::bitwise_binary_smi_op_with_embedded_feedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            Operation::ShiftRightLogical,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::destroy(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::construct(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // ShiftRightLogicalSmi <imm>
        //
        // Right shifts accumulator by the count specified in <imm>. Result is zero
        // extended. The accumulator is converted to an int32 before the operation. The
        // 5 lsb bits from <imm> are used as count i.e. <src> >>> (<imm> & 0x1F).
    }
}

impl rt::Destroy for ShiftRightLogicalSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalSmiAssembler) { ShiftRightLogicalSmiAssembler::destroy(this) }
}

/// Negate <feedback_index>
///
/// Perform arithmetic negation on the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateAssembler {
    pub base: InterpreterAssembler,
}

impl NegateAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Negate <feedback_index>
        //
        // Perform arithmetic negation on the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Negate, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Negate".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1351,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::bytecode_array_tagged_pointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::bytecode_operand_offset(
            this as *mut InterpreterAssembler,
            UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        rt::object!(unary_op_asm = UnaryOpAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_102);
            UnaryOpAssembler::make_embedded_feedback_updater(t.p(), unary_op_asm, bytecode_array, feedback_offset);
            UnaryOpAssembler::generate_negate_with_feedback(unary_op_asm, context, value, t.live())
        };
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Negate <feedback_index>
        //
        // Perform arithmetic negation on the accumulator.
    }
}

impl rt::Destroy for NegateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateAssembler) { NegateAssembler::destroy(this) }
}

/// ToName <dst>
///
/// Convert the object referenced by the accumulator to a name.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNameAssembler {
    pub base: InterpreterAssembler,
}

impl ToNameAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToName <dst>
        //
        // Convert the object referenced by the accumulator to a name.
        rt::object!(assembler = Self::construct(state, Bytecode::ToName, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToName".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1371,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_builtin_object::<Object>(
            this as *mut CodeAssembler,
            builtin::ToName,
            TNode::<Object>::from_t_node_context(context),
            object,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToName <dst>
        //
        // Convert the object referenced by the accumulator to a name.
    }
}

impl rt::Destroy for ToNameAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNameAssembler) { ToNameAssembler::destroy(this) }
}

/// ToNumber <slot>
///
/// Convert the object referenced by the accumulator to a number.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberAssembler {
    pub base: InterpreterAssembler,
}

impl ToNumberAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToNumber <slot>
        //
        // Convert the object referenced by the accumulator to a number.
        rt::object!(assembler = Self::construct(state, Bytecode::ToNumber, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToNumber".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1382,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterAssembler::to_number_or_numeric(this as *mut InterpreterAssembler, ObjectConversion::ToNumber);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToNumber <slot>
        //
        // Convert the object referenced by the accumulator to a number.
    }
}

impl rt::Destroy for ToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumberAssembler) { ToNumberAssembler::destroy(this) }
}

/// ToNumeric <slot>
///
/// Convert the object referenced by the accumulator to a numeric.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumericAssembler {
    pub base: InterpreterAssembler,
}

impl ToNumericAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToNumeric <slot>
        //
        // Convert the object referenced by the accumulator to a numeric.
        rt::object!(assembler = Self::construct(state, Bytecode::ToNumeric, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToNumeric".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1389,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterAssembler::to_number_or_numeric(this as *mut InterpreterAssembler, ObjectConversion::ToNumeric);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToNumeric <slot>
        //
        // Convert the object referenced by the accumulator to a numeric.
    }
}

impl rt::Destroy for ToNumericAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumericAssembler) { ToNumericAssembler::destroy(this) }
}

/// ToObject <dst>
///
/// Convert the object referenced by the accumulator to a JSReceiver.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToObjectAssembler {
    pub base: InterpreterAssembler,
}

impl ToObjectAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToObject <dst>
        //
        // Convert the object referenced by the accumulator to a JSReceiver.
        rt::object!(assembler = Self::construct(state, Bytecode::ToObject, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToObject".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1396,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_builtin_object::<Object>(
            this as *mut CodeAssembler,
            builtin::ToObject,
            TNode::<Object>::from_t_node_context(context),
            accumulator,
        );
        InterpreterAssembler::store_register_at_operand_index(this as *mut InterpreterAssembler, result, 0);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToObject <dst>
        //
        // Convert the object referenced by the accumulator to a JSReceiver.
    }
}

impl rt::Destroy for ToObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToObjectAssembler) { ToObjectAssembler::destroy(this) }
}

/// ToString
///
/// Convert the accumulator to a String.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringAssembler {
    pub base: InterpreterAssembler,
}

impl ToStringAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToString
        //
        // Convert the accumulator to a String.
        rt::object!(assembler = Self::construct(state, Bytecode::ToString, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToString".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1407,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_string(CodeStubAssembler::to_string_inline(
                this as *mut CodeStubAssembler,
                InterpreterAssembler::get_context(this as *mut InterpreterAssembler),
                InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler),
            )),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToString
        //
        // Convert the accumulator to a String.
    }
}

impl rt::Destroy for ToStringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToStringAssembler) { ToStringAssembler::destroy(this) }
}

/// ToString
///
/// Convert the accumulator to a String.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanAssembler {
    pub base: InterpreterAssembler,
}

impl ToBooleanAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToString
        //
        // Convert the accumulator to a String.
        rt::object!(assembler = Self::construct(state, Bytecode::ToBoolean, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToBoolean".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1415,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            TypedCodeAssemblerVariable<Boolean>,
            result = TypedCodeAssemblerVariable::<Boolean>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 }>(
                this as *mut CodeAssembler
            )
        );
        rt::object!(
            if_true = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeStubAssembler::branch_if_to_boolean_is_true(this as *mut CodeStubAssembler, value, if_true, if_false);
        bind!(this, if_true);
        TypedCodeAssemblerVariable::<Boolean>::assign(
            result,
            TNode::<Boolean>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, if_false);
        TypedCodeAssemblerVariable::<Boolean>::assign(
            result,
            TNode::<Boolean>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, end);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_boolean(TypedCodeAssemblerVariable::<Boolean>::value(result)),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToString
        //
        // Convert the accumulator to a String.
    }
}

impl rt::Destroy for ToBooleanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBooleanAssembler) { ToBooleanAssembler::destroy(this) }
}

/// Inc <feedback_index>
///
/// Increments value in the accumulator by one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncAssembler {
    pub base: InterpreterAssembler,
}

impl IncAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Inc <feedback_index>
        //
        // Increments value in the accumulator by one.
        rt::object!(assembler = Self::construct(state, Bytecode::Inc, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Inc".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1438,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::bytecode_array_tagged_pointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::bytecode_operand_offset(
            this as *mut InterpreterAssembler,
            UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        rt::object!(unary_op_asm = UnaryOpAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_102);
            UnaryOpAssembler::make_embedded_feedback_updater(t.p(), unary_op_asm, bytecode_array, feedback_offset);
            UnaryOpAssembler::generate_increment_with_feedback(unary_op_asm, context, value, t.live())
        };
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Inc <feedback_index>
        //
        // Increments value in the accumulator by one.
    }
}

impl rt::Destroy for IncAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncAssembler) { IncAssembler::destroy(this) }
}

/// Dec <feedback_index>
///
/// Decrements value in the accumulator by one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecAssembler {
    pub base: InterpreterAssembler,
}

impl DecAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Dec <feedback_index>
        //
        // Decrements value in the accumulator by one.
        rt::object!(assembler = Self::construct(state, Bytecode::Dec, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Dec".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1458,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::bytecode_array_tagged_pointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::bytecode_operand_offset(
            this as *mut InterpreterAssembler,
            UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        rt::object!(unary_op_asm = UnaryOpAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_102);
            UnaryOpAssembler::make_embedded_feedback_updater(t.p(), unary_op_asm, bytecode_array, feedback_offset);
            UnaryOpAssembler::generate_decrement_with_feedback(unary_op_asm, context, value, t.live())
        };
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Dec <feedback_index>
        //
        // Decrements value in the accumulator by one.
    }
}

impl rt::Destroy for DecAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecAssembler) { DecAssembler::destroy(this) }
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

impl ToBooleanLogicalNotAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToBooleanLogicalNot
        //
        // Perform logical-not on the accumulator, first casting the
        // accumulator to a boolean value if required.
        rt::object!(assembler = Self::construct(state, Bytecode::ToBooleanLogicalNot, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToBooleanLogicalNot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1479,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            TypedCodeAssemblerVariable<Boolean>,
            result = TypedCodeAssemblerVariable::<Boolean>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 }>(
                this as *mut CodeAssembler
            )
        );
        rt::object!(
            if_true = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeStubAssembler::branch_if_to_boolean_is_true(this as *mut CodeStubAssembler, value, if_true, if_false);
        bind!(this, if_true);
        TypedCodeAssemblerVariable::<Boolean>::assign(
            result,
            TNode::<Boolean>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, if_false);
        TypedCodeAssemblerVariable::<Boolean>::assign(
            result,
            TNode::<Boolean>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, end);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_boolean(TypedCodeAssemblerVariable::<Boolean>::value(result)),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToBooleanLogicalNot
        //
        // Perform logical-not on the accumulator, first casting the
        // accumulator to a boolean value if required.
    }
}

impl rt::Destroy for ToBooleanLogicalNotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBooleanLogicalNotAssembler) { ToBooleanLogicalNotAssembler::destroy(this) }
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

impl LogicalNotAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LogicalNot
        //
        // Perform logical-not on the accumulator, which must already be a boolean
        // value.
        rt::object!(assembler = Self::construct(state, Bytecode::LogicalNot, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LogicalNot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1503,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            TypedCodeAssemblerVariable<Boolean>,
            result = TypedCodeAssemblerVariable::<Boolean>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 }>(
                this as *mut CodeAssembler
            )
        );
        rt::object!(
            if_true = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let true_value =
            TNode::<True>::from_t_node_read_only(CodeStubAssembler::true_constant(this as *mut CodeStubAssembler));
        let false_value =
            TNode::<False>::from_t_node_read_only(CodeStubAssembler::false_constant(this as *mut CodeStubAssembler));
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(value),
                TNode::<UnionObject>::from_t_node_true(true_value),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1906_VALUE.p() }),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        bind!(this, if_true);
        TypedCodeAssemblerVariable::<Boolean>::assign(result, TNode::<Boolean>::from_t_node_false(false_value));
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, if_false);
        TypedCodeAssemblerVariable::<Boolean>::assign(result, TNode::<Boolean>::from_t_node_true(true_value));
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, end);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_boolean(TypedCodeAssemblerVariable::<Boolean>::value(result)),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LogicalNot
        //
        // Perform logical-not on the accumulator, which must already be a boolean
        // value.
    }
}

impl rt::Destroy for LogicalNotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogicalNotAssembler) { LogicalNotAssembler::destroy(this) }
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

impl TypeOfAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // type_of
        //
        // Load the accumulator with the string representating type of the
        // object in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TypeOf, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TypeOf".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1530,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let slot_id = InterpreterAssembler::bytecode_operand_feedback_slot(this as *mut InterpreterAssembler, 0);
        let maybe_feedback_vector = InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler);
        let result = CodeStubAssembler::typeof_(
            this as *mut CodeStubAssembler,
            value,
            optional::<TNode<UintPtrT>>::from_v_ref(slot_id),
            optional::<TNode<HeapObject>>::from_v_6::<TNodeFeedbackVector, Union<FeedbackVector, Undefined>>(
                maybe_feedback_vector,
            ),
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_string(result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // type_of
        //
        // Load the accumulator with the string representating type of the
        // object in the accumulator.
    }
}

impl rt::Destroy for TypeOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeOfAssembler) { TypeOfAssembler::destroy(this) }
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

impl DeletePropertyStrictAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // DeletePropertyStrict
        //
        // Delete the property specified in the accumulator from the object
        // referenced by the register operand following strict mode semantics.
        rt::object!(assembler = Self::construct(state, Bytecode::DeletePropertyStrict, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DeletePropertyStrict".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1544,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let key = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_builtin_t_node_object::<Object, Object, Smi, Object>(
            this as *mut CodeAssembler,
            builtin::DeleteProperty,
            TNode::<Object>::from_t_node_context(context),
            object,
            key,
            CodeAssembler::smi_constant_smi(
                this as *mut CodeAssembler,
                Smi::from_enum_language_mode(LanguageMode::Strict),
            ),
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // DeletePropertyStrict
        //
        // Delete the property specified in the accumulator from the object
        // referenced by the register operand following strict mode semantics.
    }
}

impl rt::Destroy for DeletePropertyStrictAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeletePropertyStrictAssembler) { DeletePropertyStrictAssembler::destroy(this) }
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

impl DeletePropertySloppyAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // DeletePropertySloppy
        //
        // Delete the property specified in the accumulator from the object
        // referenced by the register operand following sloppy mode semantics.
        rt::object!(assembler = Self::construct(state, Bytecode::DeletePropertySloppy, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DeletePropertySloppy".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1559,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let key = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_builtin_t_node_object::<Object, Object, Smi, Object>(
            this as *mut CodeAssembler,
            builtin::DeleteProperty,
            TNode::<Object>::from_t_node_context(context),
            object,
            key,
            CodeAssembler::smi_constant_smi(
                this as *mut CodeAssembler,
                Smi::from_enum_language_mode(LanguageMode::Sloppy),
            ),
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // DeletePropertySloppy
        //
        // Delete the property specified in the accumulator from the object
        // referenced by the register operand following sloppy mode semantics.
    }
}

impl rt::Destroy for DeletePropertySloppyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeletePropertySloppyAssembler) { DeletePropertySloppyAssembler::destroy(this) }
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

impl GetSuperConstructorAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // get_super_constructor
        //
        // Get the super constructor from the object referenced by the accumulator.
        // The result is stored in register |reg|.
        rt::object!(assembler = Self::construct(state, Bytecode::GetSuperConstructor, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GetSuperConstructor".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1574,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let active_function =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let result = TNode::<Object>::from_t_node_heap_object(CodeStubAssembler::get_super_constructor(
            this as *mut CodeStubAssembler,
            active_function,
        ));
        InterpreterAssembler::store_register_at_operand_index(this as *mut InterpreterAssembler, result, 0);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // get_super_constructor
        //
        // Get the super constructor from the object referenced by the accumulator.
        // The result is stored in register |reg|.
    }
}

impl rt::Destroy for GetSuperConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetSuperConstructorAssembler) { GetSuperConstructorAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterJSCallAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterJSCallAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    /// Generates code to perform a JS call that collects type feedback.
    #[inline]
    pub unsafe fn js_call(this: *mut Self, receiver_mode: ConvertReceiverMode) {
        let function =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let args = InterpreterAssembler::get_register_list_at_operand_index(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        // Collect the {function} feedback.
        rt::object!(
            function_2<TNode<UnionHeapNumberBigInt>>,
            receiver = function_2::<TNode<UnionHeapNumberBigInt>>::construct::<JSCallClosure>(JSCallClosure {
                this_: this,
                receiver_mode
            })
        );
        let slot_id = InterpreterAssembler::bytecode_operand_feedback_slot(this as *mut InterpreterAssembler, 3);
        let maybe_feedback_vector = InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler);
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            function,
            &mut rt::scoped(function_2::<TNode<UnionHeapNumberBigInt>>::new_copy(receiver)).0,
            context,
            maybe_feedback_vector,
            slot_id,
        );
        // Call the function and dispatch to the next handler.
        InterpreterAssembler::call_js_and_dispatch(
            this as *mut InterpreterAssembler,
            function,
            context,
            &raw const args,
            receiver_mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallClosure {
    pub this_: *mut InterpreterJSCallAssembler,
    pub receiver_mode: ConvertReceiverMode,
}

impl JSCallClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> {
        if matches!((*this).receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            TNode::<UnionHeapNumberBigInt>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                (*this).this_ as *mut CodeStubAssembler,
            ))
        } else {
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                (*this).this_ as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index((*this).this_ as *mut InterpreterAssembler, 1),
                rt::EMPTY.as_ptr(),
            ))
        }
    }
}

impl InterpreterJSCallAssembler {
    /// Generates code to perform a JS call with a known number of arguments that
    /// collects type feedback.
    #[inline]
    pub unsafe fn js_call_n(this: *mut Self, arg_count: i32, receiver_mode: ConvertReceiverMode) {
        // Indices and counts of operands on the bytecode.
        let first_argument_operand_index: i32 = 1;
        let receiver_operand_count: i32 =
            if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) { 0 } else { 1 };
        let receiver_and_arg_operand_count = receiver_operand_count.wrapping_add(arg_count);
        let function =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        // Collect the {function} feedback.
        rt::object!(
            function_2<TNode<UnionHeapNumberBigInt>>,
            receiver = function_2::<TNode<UnionHeapNumberBigInt>>::construct::<JSCallNClosure>(JSCallNClosure {
                this_: this,
                receiver_mode
            })
        );
        let slot_operand_index = first_argument_operand_index.wrapping_add(receiver_and_arg_operand_count);
        let slot_id =
            InterpreterAssembler::bytecode_operand_feedback_slot(this as *mut InterpreterAssembler, slot_operand_index);
        let maybe_feedback_vector = InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler);
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            function,
            &mut rt::scoped(function_2::<TNode<UnionHeapNumberBigInt>>::new_copy(receiver)).0,
            context,
            maybe_feedback_vector,
            slot_id,
        );
        match receiver_and_arg_operand_count {
            0 => {
                InterpreterAssembler::call_js_and_dispatch_word32_t_word32_t(
                    this as *mut InterpreterAssembler,
                    function,
                    context,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        this as *mut CodeAssembler,
                        arg_count,
                    )),
                    receiver_mode,
                );
            }
            1 => {
                InterpreterAssembler::call_js_and_dispatch_word32_t_context(
                    this as *mut InterpreterAssembler,
                    function,
                    context,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        this as *mut CodeAssembler,
                        arg_count,
                    )),
                    receiver_mode,
                    InterpreterAssembler::load_register_at_operand_index(
                        this as *mut InterpreterAssembler,
                        first_argument_operand_index,
                    ),
                );
            }
            2 => {
                InterpreterAssembler::call_js_and_dispatch_word32_t_js_any(
                    this as *mut InterpreterAssembler,
                    function,
                    context,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        this as *mut CodeAssembler,
                        arg_count,
                    )),
                    receiver_mode,
                    InterpreterAssembler::load_register_at_operand_index(
                        this as *mut InterpreterAssembler,
                        first_argument_operand_index,
                    ),
                    InterpreterAssembler::load_register_at_operand_index(
                        this as *mut InterpreterAssembler,
                        first_argument_operand_index + 1,
                    ),
                );
            }
            3 => {
                InterpreterAssembler::call_js_and_dispatch_word32_t_object(
                    this as *mut InterpreterAssembler,
                    function,
                    context,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        this as *mut CodeAssembler,
                        arg_count,
                    )),
                    receiver_mode,
                    InterpreterAssembler::load_register_at_operand_index(
                        this as *mut InterpreterAssembler,
                        first_argument_operand_index,
                    ),
                    InterpreterAssembler::load_register_at_operand_index(
                        this as *mut InterpreterAssembler,
                        first_argument_operand_index + 1,
                    ),
                    InterpreterAssembler::load_register_at_operand_index(
                        this as *mut InterpreterAssembler,
                        first_argument_operand_index + 2,
                    ),
                );
            }
            _ => {
                unreachable!();
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallNClosure {
    pub this_: *mut InterpreterJSCallAssembler,
    pub receiver_mode: ConvertReceiverMode,
}

impl JSCallNClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> {
        if matches!((*this).receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            TNode::<UnionHeapNumberBigInt>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                (*this).this_ as *mut CodeStubAssembler,
            ))
        } else {
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                (*this).this_ as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index((*this).this_ as *mut InterpreterAssembler, 1),
                rt::EMPTY.as_ptr(),
            ))
        }
    }
}

impl selftest_selection::Call<TNode<UnionHeapNumberBigInt>, 0> for JSCallClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> { JSCallClosure::call(this) }
}

impl selftest_selection::Call<TNode<UnionHeapNumberBigInt>, 0> for JSCallNClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> { JSCallNClosure::call(this) }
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

impl CallAnyReceiverAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Call <callable> <receiver> <arg_count> <feedback_slot_id>
        //
        // Call a JSfunction or Callable in |callable| with the |receiver| and
        // |arg_count| arguments in subsequent registers. Collect type feedback
        // into |feedback_slot_id|
        rt::object!(assembler = Self::construct(state, Bytecode::CallAnyReceiver, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallAnyReceiver".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1673,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterJSCallAssembler::js_call(this as *mut InterpreterJSCallAssembler, ConvertReceiverMode::Any);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterJSCallAssembler::destroy(this as *mut InterpreterJSCallAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
        // Call <callable> <receiver> <arg_count> <feedback_slot_id>
        //
        // Call a JSfunction or Callable in |callable| with the |receiver| and
        // |arg_count| arguments in subsequent registers. Collect type feedback
        // into |feedback_slot_id|
    }
}

impl rt::Destroy for CallAnyReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallAnyReceiverAssembler) { CallAnyReceiverAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallPropertyAssembler {
    pub base: InterpreterJSCallAssembler,
}

impl CallPropertyAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallProperty, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1677,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterJSCallAssembler::js_call(
            this as *mut InterpreterJSCallAssembler,
            ConvertReceiverMode::NotNullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterJSCallAssembler::destroy(this as *mut InterpreterJSCallAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }
}

impl rt::Destroy for CallPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallPropertyAssembler) { CallPropertyAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProperty0Assembler {
    pub base: InterpreterJSCallAssembler,
}

impl CallProperty0Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallProperty0, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallProperty0".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1681,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterJSCallAssembler::js_call_n(
            this as *mut InterpreterJSCallAssembler,
            0,
            ConvertReceiverMode::NotNullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterJSCallAssembler::destroy(this as *mut InterpreterJSCallAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }
}

impl rt::Destroy for CallProperty0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProperty0Assembler) { CallProperty0Assembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProperty1Assembler {
    pub base: InterpreterJSCallAssembler,
}

impl CallProperty1Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallProperty1, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallProperty1".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1685,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterJSCallAssembler::js_call_n(
            this as *mut InterpreterJSCallAssembler,
            1,
            ConvertReceiverMode::NotNullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterJSCallAssembler::destroy(this as *mut InterpreterJSCallAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }
}

impl rt::Destroy for CallProperty1Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProperty1Assembler) { CallProperty1Assembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProperty2Assembler {
    pub base: InterpreterJSCallAssembler,
}

impl CallProperty2Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallProperty2, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallProperty2".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1689,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterJSCallAssembler::js_call_n(
            this as *mut InterpreterJSCallAssembler,
            2,
            ConvertReceiverMode::NotNullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterJSCallAssembler::destroy(this as *mut InterpreterJSCallAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }
}

impl rt::Destroy for CallProperty2Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProperty2Assembler) { CallProperty2Assembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallUndefinedReceiverAssembler {
    pub base: InterpreterJSCallAssembler,
}

impl CallUndefinedReceiverAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallUndefinedReceiver, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallUndefinedReceiver".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1693,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterJSCallAssembler::js_call(
            this as *mut InterpreterJSCallAssembler,
            ConvertReceiverMode::NullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterJSCallAssembler::destroy(this as *mut InterpreterJSCallAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }
}

impl rt::Destroy for CallUndefinedReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallUndefinedReceiverAssembler) { CallUndefinedReceiverAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallUndefinedReceiver0Assembler {
    pub base: InterpreterJSCallAssembler,
}

impl CallUndefinedReceiver0Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallUndefinedReceiver0, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallUndefinedReceiver0".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1697,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterJSCallAssembler::js_call_n(
            this as *mut InterpreterJSCallAssembler,
            0,
            ConvertReceiverMode::NullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterJSCallAssembler::destroy(this as *mut InterpreterJSCallAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }
}

impl rt::Destroy for CallUndefinedReceiver0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallUndefinedReceiver0Assembler) { CallUndefinedReceiver0Assembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallUndefinedReceiver1Assembler {
    pub base: InterpreterJSCallAssembler,
}

impl CallUndefinedReceiver1Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallUndefinedReceiver1, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallUndefinedReceiver1".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1701,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterJSCallAssembler::js_call_n(
            this as *mut InterpreterJSCallAssembler,
            1,
            ConvertReceiverMode::NullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterJSCallAssembler::destroy(this as *mut InterpreterJSCallAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }
}

impl rt::Destroy for CallUndefinedReceiver1Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallUndefinedReceiver1Assembler) { CallUndefinedReceiver1Assembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallUndefinedReceiver2Assembler {
    pub base: InterpreterJSCallAssembler,
}

impl CallUndefinedReceiver2Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::CallUndefinedReceiver2, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallUndefinedReceiver2".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1705,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterJSCallAssembler::js_call_n(
            this as *mut InterpreterJSCallAssembler,
            2,
            ConvertReceiverMode::NullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterJSCallAssembler::destroy(this as *mut InterpreterJSCallAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::construct(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }
}

impl rt::Destroy for CallUndefinedReceiver2Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallUndefinedReceiver2Assembler) { CallUndefinedReceiver2Assembler::destroy(this) }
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

impl CallRuntimeAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CallRuntime <function_id> <first_arg> <arg_count>
        //
        // Call the runtime function |function_id| with the first argument in
        // register |first_arg| and |arg_count| arguments in subsequent
        // registers.
        rt::object!(assembler = Self::construct(state, Bytecode::CallRuntime, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallRuntime".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1714,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let function_id = InterpreterAssembler::bytecode_operand_runtime_id(this as *mut InterpreterAssembler, 0);
        let args = InterpreterAssembler::get_register_list_at_operand_index(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = InterpreterAssembler::call_runtime_n::<Object>(
            this as *mut InterpreterAssembler,
            function_id,
            context,
            &raw const args,
            1,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CallRuntime <function_id> <first_arg> <arg_count>
        //
        // Call the runtime function |function_id| with the first argument in
        // register |first_arg| and |arg_count| arguments in subsequent
        // registers.
    }
}

impl rt::Destroy for CallRuntimeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallRuntimeAssembler) { CallRuntimeAssembler::destroy(this) }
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

impl InvokeIntrinsicAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // invoke_intrinsic <function_id> <first_arg> <arg_count>
        //
        // Implements the semantic equivalent of calling the runtime function
        // |function_id| with the first argument in |first_arg| and |arg_count|
        // arguments in subsequent registers.
        rt::object!(assembler = Self::construct(state, Bytecode::InvokeIntrinsic, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"InvokeIntrinsic".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1728,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let function_id = InterpreterAssembler::bytecode_operand_intrinsic_id(this as *mut InterpreterAssembler, 0);
        let args = InterpreterAssembler::get_register_list_at_operand_index(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result =
            generate_invoke_intrinsic(this as *mut InterpreterAssembler, function_id, context, &raw const args);
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // invoke_intrinsic <function_id> <first_arg> <arg_count>
        //
        // Implements the semantic equivalent of calling the runtime function
        // |function_id| with the first argument in |first_arg| and |arg_count|
        // arguments in subsequent registers.
    }
}

impl rt::Destroy for InvokeIntrinsicAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut InvokeIntrinsicAssembler) { InvokeIntrinsicAssembler::destroy(this) }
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

impl CallRuntimeForPairAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // call_runtime_for_pair <function_id> <first_arg> <arg_count> <first_return>
        //
        // Call the runtime function |function_id| which returns a pair, with the
        // first argument in register |first_arg| and |arg_count| arguments in
        // subsequent registers. Returns the result in <first_return> and
        // <first_return + 1>
        rt::object!(assembler = Self::construct(state, Bytecode::CallRuntimeForPair, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallRuntimeForPair".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1744,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        // Call the runtime function.
        let function_id = InterpreterAssembler::bytecode_operand_runtime_id(this as *mut InterpreterAssembler, 0);
        let args = InterpreterAssembler::get_register_list_at_operand_index(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result_pair = InterpreterAssembler::call_runtime_n::<PairT<Object, Object>>(
            this as *mut InterpreterAssembler,
            function_id,
            context,
            &raw const args,
            2,
        );
        // Store the results in <first_return> and <first_return + 1>
        let result0 = CodeAssembler::projection::<Object, Object, Object, 0>(this as *mut CodeAssembler, result_pair);
        let result1 = CodeAssembler::projection::<Object, Object, Object, 1>(this as *mut CodeAssembler, result_pair);
        InterpreterAssembler::store_register_pair_at_operand_index(
            this as *mut InterpreterAssembler,
            result0,
            result1,
            3,
        );
        InterpreterAssembler::clobber_accumulator(this as *mut InterpreterAssembler, result0);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
    unsafe fn destroy(this: *mut CallRuntimeForPairAssembler) { CallRuntimeForPairAssembler::destroy(this) }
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

impl CallJSRuntimeAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // call_js_runtime <context_index> <receiver> <arg_count>
        //
        // Call the JS runtime function that has the |context_index| with the receiver
        // in register |receiver| and |arg_count| arguments in subsequent registers.
        rt::object!(assembler = Self::construct(state, Bytecode::CallJSRuntime, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallJSRuntime".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1763,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_native_context_index(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        let args = InterpreterAssembler::get_register_list_at_operand_index(this as *mut InterpreterAssembler, 1);
        // Get the function to call from the native context.
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let function =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    context_index,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // Call the function.
        InterpreterAssembler::call_js_and_dispatch(
            this as *mut InterpreterAssembler,
            function,
            context,
            &raw const args,
            ConvertReceiverMode::NullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // call_js_runtime <context_index> <receiver> <arg_count>
        //
        // Call the JS runtime function that has the |context_index| with the receiver
        // in register |receiver| and |arg_count| arguments in subsequent registers.
    }
}

impl rt::Destroy for CallJSRuntimeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallJSRuntimeAssembler) { CallJSRuntimeAssembler::destroy(this) }
}

/// CallWithSpread <callable> <first_arg> <arg_count>
///
/// Call a JSfunction or Callable in |callable| with the receiver in
/// |first_arg| and |arg_count - 1| arguments in subsequent registers. The
/// final argument is always a spread.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpreadAssembler {
    pub base: InterpreterAssembler,
}

impl CallWithSpreadAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CallWithSpread <callable> <first_arg> <arg_count>
        //
        // Call a JSfunction or Callable in |callable| with the receiver in
        // |first_arg| and |arg_count - 1| arguments in subsequent registers. The
        // final argument is always a spread.
        //
        rt::object!(assembler = Self::construct(state, Bytecode::CallWithSpread, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallWithSpread".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1784,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let callable =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let args = InterpreterAssembler::get_register_list_at_operand_index(this as *mut InterpreterAssembler, 1);
        let slot_id = InterpreterAssembler::bytecode_operand_feedback_slot(this as *mut InterpreterAssembler, 3);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        // Call into Runtime function CallWithSpread which does everything.
        InterpreterAssembler::call_js_with_spread_and_dispatch(
            this as *mut InterpreterAssembler,
            callable,
            context,
            &raw const args,
            slot_id,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
    unsafe fn destroy(this: *mut CallWithSpreadAssembler) { CallWithSpreadAssembler::destroy(this) }
}

/// ConstructWithSpread <constructor> <first_arg> <arg_count>
///
/// Call the constructor in |constructor| with the first argument in register
/// |first_arg| and |arg_count| arguments in subsequent registers. The final
/// argument is always a spread. The new.target is in the accumulator.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadAssembler {
    pub base: InterpreterAssembler,
}

impl ConstructWithSpreadAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ConstructWithSpread <constructor> <first_arg> <arg_count>
        //
        // Call the constructor in |constructor| with the first argument in register
        // |first_arg| and |arg_count| arguments in subsequent registers. The final
        // argument is always a spread. The new.target is in the accumulator.
        //
        rt::object!(assembler = Self::construct(state, Bytecode::ConstructWithSpread, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ConstructWithSpread".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1800,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let new_target =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let constructor =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let args = InterpreterAssembler::get_register_list_at_operand_index(this as *mut InterpreterAssembler, 1);
        let slot_id = InterpreterAssembler::bytecode_operand_feedback_slot(this as *mut InterpreterAssembler, 3);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = InterpreterAssembler::construct_with_spread(
            this as *mut InterpreterAssembler,
            constructor,
            context,
            new_target,
            &raw const args,
            slot_id,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
    unsafe fn destroy(this: *mut ConstructWithSpreadAssembler) { ConstructWithSpreadAssembler::destroy(this) }
}

/// construct_forward_all_args <constructor>
///
/// Call the constructor in |constructor|, forwarding all arguments in the
/// current frame. The new.target is in the accumulator.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgsAssembler {
    pub base: InterpreterAssembler,
}

impl ConstructForwardAllArgsAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // construct_forward_all_args <constructor>
        //
        // Call the constructor in |constructor|, forwarding all arguments in the
        // current frame. The new.target is in the accumulator.
        //
        rt::object!(assembler = Self::construct(state, Bytecode::ConstructForwardAllArgs, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ConstructForwardAllArgs".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1817,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let new_target =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let constructor =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_id =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = InterpreterAssembler::construct_forward_all_args(
            this as *mut InterpreterAssembler,
            constructor,
            context,
            new_target,
            slot_id,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // construct_forward_all_args <constructor>
        //
        // Call the constructor in |constructor|, forwarding all arguments in the
        // current frame. The new.target is in the accumulator.
        //
    }
}

impl rt::Destroy for ConstructForwardAllArgsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructForwardAllArgsAssembler) { ConstructForwardAllArgsAssembler::destroy(this) }
}

/// Construct <constructor> <first_arg> <arg_count>
///
/// Call operator construct with |constructor| and the first argument in
/// register |first_arg| and |arg_count| arguments in subsequent
/// registers. The new.target is in the accumulator.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructAssembler {
    pub base: InterpreterAssembler,
}

impl ConstructAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Construct <constructor> <first_arg> <arg_count>
        //
        // Call operator construct with |constructor| and the first argument in
        // register |first_arg| and |arg_count| arguments in subsequent
        // registers. The new.target is in the accumulator.
        //
        rt::object!(assembler = Self::construct(state, Bytecode::Construct, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Construct".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1834,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let new_target =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let constructor =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let args = InterpreterAssembler::get_register_list_at_operand_index(this as *mut InterpreterAssembler, 1);
        let slot_id = InterpreterAssembler::bytecode_operand_feedback_slot(this as *mut InterpreterAssembler, 3);
        let maybe_feedback_vector = InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = InterpreterAssembler::construct_js_any(
            this as *mut InterpreterAssembler,
            constructor,
            context,
            new_target,
            &raw const args,
            slot_id,
            maybe_feedback_vector,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
    unsafe fn destroy(this: *mut ConstructAssembler) { ConstructAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCompareOpAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterCompareOpAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn compare_op_with_embedded_feedback(this: *mut Self, compare_op: Operation) {
        let lhs = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let rhs = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(this as *mut CodeAssembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    this as *mut CodeAssembler,
                    if_exception,
                    var_exception
                )
            );
            match compare_op {
                Operation::StrictEqual => {
                    CodeStubAssembler::strict_equal(this as *mut CodeStubAssembler, lhs, rhs, var_type_feedback)
                }
                Operation::Equal => {
                    CodeStubAssembler::equal(this as *mut CodeStubAssembler, lhs, rhs, context, var_type_feedback)
                }
                Operation::LessThan
                | Operation::GreaterThan
                | Operation::LessThanOrEqual
                | Operation::GreaterThanOrEqual => CodeStubAssembler::relational_comparison(
                    this as *mut CodeStubAssembler,
                    compare_op,
                    lhs,
                    rhs,
                    context,
                    var_type_feedback,
                ),
                _ => unreachable!(),
            }
        };
        InterpreterAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_boolean(result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, if_exception);
        InterpreterAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            EMBEDDED_FEEDBACK_OPERAND_INDEX,
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            this as *mut CodeAssembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(this as *mut CodeAssembler);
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

impl TestEqualAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register equals the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestEqual, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TestEqual".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1903,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterCompareOpAssembler::compare_op_with_embedded_feedback(
            this as *mut InterpreterCompareOpAssembler,
            Operation::Equal,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterCompareOpAssembler::destroy(this as *mut InterpreterCompareOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::construct(this as *mut InterpreterCompareOpAssembler, state, bytecode, scale);
        // TestEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register equals the accumulator.
    }
}

impl rt::Destroy for TestEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestEqualAssembler) { TestEqualAssembler::destroy(this) }
}

/// TestEqualStrict <src> <feedback_index>
///
/// Test if the value in the <src> register is strictly equal to the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEqualStrictAssembler {
    pub base: InterpreterCompareOpAssembler,
}

impl TestEqualStrictAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestEqualStrict <src> <feedback_index>
        //
        // Test if the value in the <src> register is strictly equal to the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestEqualStrict, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TestEqualStrict".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1910,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterCompareOpAssembler::compare_op_with_embedded_feedback(
            this as *mut InterpreterCompareOpAssembler,
            Operation::StrictEqual,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterCompareOpAssembler::destroy(this as *mut InterpreterCompareOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::construct(this as *mut InterpreterCompareOpAssembler, state, bytecode, scale);
        // TestEqualStrict <src> <feedback_index>
        //
        // Test if the value in the <src> register is strictly equal to the accumulator.
    }
}

impl rt::Destroy for TestEqualStrictAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestEqualStrictAssembler) { TestEqualStrictAssembler::destroy(this) }
}

/// TestLessThan <src> <feedback_index>
///
/// Test if the value in the <src> register is less than the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestLessThanAssembler {
    pub base: InterpreterCompareOpAssembler,
}

impl TestLessThanAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestLessThan <src> <feedback_index>
        //
        // Test if the value in the <src> register is less than the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestLessThan, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TestLessThan".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1917,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterCompareOpAssembler::compare_op_with_embedded_feedback(
            this as *mut InterpreterCompareOpAssembler,
            Operation::LessThan,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterCompareOpAssembler::destroy(this as *mut InterpreterCompareOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::construct(this as *mut InterpreterCompareOpAssembler, state, bytecode, scale);
        // TestLessThan <src> <feedback_index>
        //
        // Test if the value in the <src> register is less than the accumulator.
    }
}

impl rt::Destroy for TestLessThanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestLessThanAssembler) { TestLessThanAssembler::destroy(this) }
}

/// TestGreaterThan <src> <feedback_index>
///
/// Test if the value in the <src> register is greater than the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGreaterThanAssembler {
    pub base: InterpreterCompareOpAssembler,
}

impl TestGreaterThanAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestGreaterThan <src> <feedback_index>
        //
        // Test if the value in the <src> register is greater than the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestGreaterThan, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TestGreaterThan".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1924,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterCompareOpAssembler::compare_op_with_embedded_feedback(
            this as *mut InterpreterCompareOpAssembler,
            Operation::GreaterThan,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterCompareOpAssembler::destroy(this as *mut InterpreterCompareOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::construct(this as *mut InterpreterCompareOpAssembler, state, bytecode, scale);
        // TestGreaterThan <src> <feedback_index>
        //
        // Test if the value in the <src> register is greater than the accumulator.
    }
}

impl rt::Destroy for TestGreaterThanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestGreaterThanAssembler) { TestGreaterThanAssembler::destroy(this) }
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

impl TestLessThanOrEqualAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestLessThanOrEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register is less than or equal to the
        // accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestLessThanOrEqual, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TestLessThanOrEqual".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1932,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterCompareOpAssembler::compare_op_with_embedded_feedback(
            this as *mut InterpreterCompareOpAssembler,
            Operation::LessThanOrEqual,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterCompareOpAssembler::destroy(this as *mut InterpreterCompareOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::construct(this as *mut InterpreterCompareOpAssembler, state, bytecode, scale);
        // TestLessThanOrEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register is less than or equal to the
        // accumulator.
    }
}

impl rt::Destroy for TestLessThanOrEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestLessThanOrEqualAssembler) { TestLessThanOrEqualAssembler::destroy(this) }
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

impl TestGreaterThanOrEqualAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestGreaterThanOrEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register is greater than or equal to the
        // accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestGreaterThanOrEqual, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TestGreaterThanOrEqual".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1940,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterCompareOpAssembler::compare_op_with_embedded_feedback(
            this as *mut InterpreterCompareOpAssembler,
            Operation::GreaterThanOrEqual,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterCompareOpAssembler::destroy(this as *mut InterpreterCompareOpAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::construct(this as *mut InterpreterCompareOpAssembler, state, bytecode, scale);
        // TestGreaterThanOrEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register is greater than or equal to the
        // accumulator.
    }
}

impl rt::Destroy for TestGreaterThanOrEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestGreaterThanOrEqualAssembler) { TestGreaterThanOrEqualAssembler::destroy(this) }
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

impl TestReferenceEqualAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestReferenceEqual <src>
        //
        // Test if the value in the <src> register is equal to the accumulator
        // by means of simple comparison. For SMIs and simple reference comparisons.
        rt::object!(assembler = Self::construct(state, Bytecode::TestReferenceEqual, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TestReferenceEqual".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1948,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let lhs = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let rhs = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let result = CodeStubAssembler::select_boolean_constant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(lhs),
                TNode::<UnionObject>::from_t_node_object(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_673_VALUE.p() }),
            ),
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_boolean(result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestReferenceEqual <src>
        //
        // Test if the value in the <src> register is equal to the accumulator
        // by means of simple comparison. For SMIs and simple reference comparisons.
    }
}

impl rt::Destroy for TestReferenceEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestReferenceEqualAssembler) { TestReferenceEqualAssembler::destroy(this) }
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

impl TestInAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestIn <src> <feedback_slot>
        //
        // Test if the object referenced by the register operand is a property of the
        // object referenced by the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestIn, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TestIn".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1960,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let name = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let object = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 1);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            CodeAssembler::call_builtin_t_node_builtin::<Object, Object, TaggedIndex, HeapObject, Object>(
                this as *mut CodeAssembler,
                builtin::KeyedHasIC,
                TNode::<Object>::from_t_node_context(context),
                object,
                name,
                slot,
                feedback_vector,
            ),
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Object>::value(var_result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestIn <src> <feedback_slot>
        //
        // Test if the object referenced by the register operand is a property of the
        // object referenced by the accumulator.
    }
}

impl rt::Destroy for TestInAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestInAssembler) { TestInAssembler::destroy(this) }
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

impl TestInstanceOfAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestInstanceOf <src> <feedback_slot>
        //
        // Test if the object referenced by the <src> register is an an instance of type
        // referenced by the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::TestInstanceOf, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TestInstanceOf".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1978,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let callable =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let maybe_feedback_vector = InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler);
        let slot_id = InterpreterAssembler::bytecode_operand_feedback_slot(this as *mut InterpreterAssembler, 1);
        TorqueGeneratedExportedMacrosAssembler::CollectInstanceOfFeedback(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            callable,
            context,
            maybe_feedback_vector,
            slot_id,
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_boolean(CodeStubAssembler::instance_of(
                this as *mut CodeStubAssembler,
                object,
                callable,
                context,
            )),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestInstanceOf <src> <feedback_slot>
        //
        // Test if the object referenced by the <src> register is an an instance of type
        // referenced by the accumulator.
    }
}

impl rt::Destroy for TestInstanceOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestInstanceOfAssembler) { TestInstanceOfAssembler::destroy(this) }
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

impl TestUndetectableAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestUndetectable
        //
        // Test if the value in the accumulator is undetectable (null, undefined or
        // document.all).
        rt::object!(assembler = Self::construct(state, Bytecode::TestUndetectable, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TestUndetectable".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1998,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        rt::object!(
            return_false =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let object = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        // If the object is an Smi then return false.
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(object),
            )),
            end,
            GotoHint::None,
        );
        // If it is a HeapObject, load the map and check for undetectable bit.
        let result = CodeStubAssembler::select_boolean_constant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::is_undetectable_map(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast!(this, object)),
            ),
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_boolean(result),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, end);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestUndetectable
        //
        // Test if the value in the accumulator is undetectable (null, undefined or
        // document.all).
    }
}

impl rt::Destroy for TestUndetectableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestUndetectableAssembler) { TestUndetectableAssembler::destroy(this) }
}

/// TestNull
///
/// Test if the value in accumulator is strictly equal to null.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestNullAssembler {
    pub base: InterpreterAssembler,
}

impl TestNullAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestNull
        //
        // Test if the value in accumulator is strictly equal to null.
        rt::object!(assembler = Self::construct(state, Bytecode::TestNull, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TestNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2019,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let result = CodeStubAssembler::select_boolean_constant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(object),
                TNode::<UnionObject>::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1379_VALUE.p() }),
            ),
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_boolean(result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestNull
        //
        // Test if the value in accumulator is strictly equal to null.
    }
}

impl rt::Destroy for TestNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestNullAssembler) { TestNullAssembler::destroy(this) }
}

/// TestUndefined
///
/// Test if the value in the accumulator is strictly equal to undefined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestUndefinedAssembler {
    pub base: InterpreterAssembler,
}

impl TestUndefinedAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestUndefined
        //
        // Test if the value in the accumulator is strictly equal to undefined.
        rt::object!(assembler = Self::construct(state, Bytecode::TestUndefined, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TestUndefined".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2030,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let result = CodeStubAssembler::select_boolean_constant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(object),
                TNode::<UnionObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1376_VALUE.p() }),
            ),
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_boolean(result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestUndefined
        //
        // Test if the value in the accumulator is strictly equal to undefined.
    }
}

impl rt::Destroy for TestUndefinedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestUndefinedAssembler) { TestUndefinedAssembler::destroy(this) }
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

impl TestTypeOfAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestTypeOf <literal_flag>
        //
        // Tests if the object in the <accumulator> is typeof the literal represented
        // by |literal_flag|.
        rt::object!(assembler = Self::construct(state, Bytecode::TestTypeOf, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TestTypeOf".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2042,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let literal_flag = InterpreterAssembler::bytecode_operand_flag8(this as *mut InterpreterAssembler, 0);
        rt::object!(
            if_number = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_string = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_symbol = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_boolean = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_bigint = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_undefined =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_function =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_object = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_other = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let mut labels: [*mut CodeAssemblerLabel; 9] =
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
        rt::object!(
            if_true = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        // We just use the final label as the default and properly CSA_DCHECK
        // that the {literal_flag} is valid here; this significantly improves
        // the generated code (compared to having a default label that aborts).
        let num_cases = rt::len(&raw const cases) as u32;
        CodeAssembler::switch_i32(
            this as *mut CodeAssembler,
            literal_flag.to_node_ptr(),
            labels[8],
            &raw mut cases as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            (num_cases - 1) as usize,
        );
        bind!(this, if_number);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"IfNumber".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1803_VALUE.p() }),
            ),
        );
        CodeStubAssembler::goto_if_number(this as *mut CodeStubAssembler, object, if_true);
        CodeAssembler::goto(this as *mut CodeAssembler, if_false);
        bind!(this, if_string);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"IfString".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_802_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(object),
            )),
            if_false,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string(
                this as *mut CodeStubAssembler,
                cast!(this, object),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        bind!(this, if_symbol);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"IfSymbol".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_789_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(object),
            )),
            if_false,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsSymbol(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                cast!(this, object),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        bind!(this, if_boolean);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"IfBoolean".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1089_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(object),
                TNode::<UnionObject>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_699_VALUE.p() }),
            )),
            if_true,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(object),
                TNode::<UnionObject>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_341_VALUE.p() }),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        bind!(this, if_bigint);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"IfBigInt".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_940_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(object),
            )),
            if_false,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_bigint(
                this as *mut CodeStubAssembler,
                cast!(this, object),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        bind!(this, if_undefined);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"IfUndefined".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1509_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(object),
            )),
            if_false,
            GotoHint::None,
        );
        // Check it is not null and the map has the undetectable bit set.
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                this as *mut CodeStubAssembler,
                object,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1503_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undetectable_map(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast!(this, object)),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        bind!(this, if_function);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"IfFunction".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_120_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(object),
            )),
            if_false,
            GotoHint::None,
        );
        // Check if callable bit is set and not undetectable.
        let map_bitfield = CodeStubAssembler::load_map_bit_field(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast!(this, object)),
        );
        let callable_undetectable = CodeAssembler::word32_and(
            this as *mut CodeAssembler,
            map_bitfield,
            CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                BitFieldBool1U8::MASK_BOOL as i32 | BitFieldBool0U8::MASK_BOOL as i32,
            ),
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                this as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_int32_t(callable_undetectable),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    BitFieldBool0U8::MASK_BOOL as i32,
                )),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        bind!(this, if_object);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"IfObject".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_961_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(object),
            )),
            if_false,
            GotoHint::None,
        );
        // If the object is null then return true.
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                this as *mut CodeStubAssembler,
                object,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1153_VALUE.p() }),
            )),
            if_true,
            GotoHint::None,
        );
        // Check if the object is a receiver type and is not undefined or callable.
        let map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast!(this, object));
        CodeAssembler::goto_if_not(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver_map(this as *mut CodeStubAssembler, map)),
            if_false,
            GotoHint::None,
        );
        let map_bitfield = CodeStubAssembler::load_map_bit_field(this as *mut CodeStubAssembler, map);
        let callable_undetectable = CodeAssembler::word32_and(
            this as *mut CodeAssembler,
            map_bitfield,
            CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                BitFieldBool1U8::MASK_BOOL as i32 | BitFieldBool0U8::MASK_BOOL as i32,
            ),
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                this as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_int32_t(callable_undetectable),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(this as *mut CodeAssembler, 0)),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        bind!(this, if_other);
        // Typeof doesn't return any other string value.
        CodeAssembler::goto(this as *mut CodeAssembler, if_false);
        bind!(this, if_false);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, if_true);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, end);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestTypeOf <literal_flag>
        //
        // Tests if the object in the <accumulator> is typeof the literal represented
        // by |literal_flag|.
    }
}

impl rt::Destroy for TestTypeOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestTypeOfAssembler) { TestTypeOfAssembler::destroy(this) }
}

/// Jump <imm>
///
/// Jump by the number of bytes represented by the immediate operand |imm|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpAssembler {
    pub base: InterpreterAssembler,
}

impl JumpAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Jump <imm>
        //
        // Jump by the number of bytes represented by the immediate operand |imm|.
        rt::object!(assembler = Self::construct(state, Bytecode::Jump, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Jump".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2160,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let relative_jump = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_u_imm_word(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Jump <imm>
        //
        // Jump by the number of bytes represented by the immediate operand |imm|.
    }
}

impl rt::Destroy for JumpAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpAssembler) { JumpAssembler::destroy(this) }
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

impl JumpConstantAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpConstant, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2169,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let relative_jump = InterpreterAssembler::load_and_untag_constant_pool_entry_at_operand_index(
            this as *mut InterpreterAssembler,
            0,
        );
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool.
    }
}

impl rt::Destroy for JumpConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpConstantAssembler) { JumpConstantAssembler::destroy(this) }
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

impl JumpIfTrueAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // jump_if_true <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the
        // accumulator contains true. This only works for boolean inputs, and
        // will misbehave if passed arbitrary input values.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfTrue, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfTrue".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2179,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::jump_if_tagged_equal_i32(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // jump_if_true <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the
        // accumulator contains true. This only works for boolean inputs, and
        // will misbehave if passed arbitrary input values.
    }
}

impl rt::Destroy for JumpIfTrueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfTrueAssembler) { JumpIfTrueAssembler::destroy(this) }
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

impl JumpIfTrueConstantAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfTrueConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the accumulator contains true. This only works for boolean inputs,
        // and will misbehave if passed arbitrary input values.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfTrueConstant, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfTrueConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2190,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::jump_if_tagged_equal_constant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfTrueConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the accumulator contains true. This only works for boolean inputs,
        // and will misbehave if passed arbitrary input values.
    }
}

impl rt::Destroy for JumpIfTrueConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfTrueConstantAssembler) { JumpIfTrueConstantAssembler::destroy(this) }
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

impl JumpIfFalseAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // jump_if_false <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the
        // accumulator contains false. This only works for boolean inputs, and
        // will misbehave if passed arbitrary input values.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfFalse, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfFalse".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2201,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::jump_if_tagged_equal_i32(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // jump_if_false <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the
        // accumulator contains false. This only works for boolean inputs, and
        // will misbehave if passed arbitrary input values.
    }
}

impl rt::Destroy for JumpIfFalseAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfFalseAssembler) { JumpIfFalseAssembler::destroy(this) }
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

impl JumpIfFalseConstantAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfFalseConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the accumulator contains false. This only works for boolean inputs,
        // and will misbehave if passed arbitrary input values.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfFalseConstant, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfFalseConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2212,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::jump_if_tagged_equal_constant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfFalseConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the accumulator contains false. This only works for boolean inputs,
        // and will misbehave if passed arbitrary input values.
    }
}

impl rt::Destroy for JumpIfFalseConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfFalseConstantAssembler) { JumpIfFalseConstantAssembler::destroy(this) }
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

impl JumpIfToBooleanTrueAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfToBooleanTrue <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is true when the object is cast to boolean.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfToBooleanTrue, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfToBooleanTrue".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2222,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            if_true = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeStubAssembler::branch_if_to_boolean_is_true(this as *mut CodeStubAssembler, value, if_true, if_false);
        bind!(this, if_true);
        let relative_jump = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_u_imm_word(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
        bind!(this, if_false);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfToBooleanTrue <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is true when the object is cast to boolean.
    }
}

impl rt::Destroy for JumpIfToBooleanTrueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfToBooleanTrueAssembler) { JumpIfToBooleanTrueAssembler::destroy(this) }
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

impl JumpIfToBooleanTrueConstantAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfToBooleanTrueConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is true when the object is
        // cast to boolean.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfToBooleanTrueConstant, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfToBooleanTrueConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2238,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            if_true = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeStubAssembler::branch_if_to_boolean_is_true(this as *mut CodeStubAssembler, value, if_true, if_false);
        bind!(this, if_true);
        let relative_jump = InterpreterAssembler::load_and_untag_constant_pool_entry_at_operand_index(
            this as *mut InterpreterAssembler,
            0,
        );
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
        bind!(this, if_false);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
        JumpIfToBooleanTrueConstantAssembler::destroy(this)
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

impl JumpIfToBooleanFalseAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfToBooleanFalse <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is false when the object is cast to boolean.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfToBooleanFalse, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfToBooleanFalse".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2253,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            if_true = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeStubAssembler::branch_if_to_boolean_is_true(this as *mut CodeStubAssembler, value, if_true, if_false);
        bind!(this, if_true);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, if_false);
        let relative_jump = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_u_imm_word(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfToBooleanFalse <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is false when the object is cast to boolean.
    }
}

impl rt::Destroy for JumpIfToBooleanFalseAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfToBooleanFalseAssembler) { JumpIfToBooleanFalseAssembler::destroy(this) }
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

impl JumpIfToBooleanFalseConstantAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfToBooleanFalseConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is false when the object is
        // cast to boolean.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfToBooleanFalseConstant, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfToBooleanFalseConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2269,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            if_true = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeStubAssembler::branch_if_to_boolean_is_true(this as *mut CodeStubAssembler, value, if_true, if_false);
        bind!(this, if_true);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, if_false);
        let relative_jump = InterpreterAssembler::load_and_untag_constant_pool_entry_at_operand_index(
            this as *mut InterpreterAssembler,
            0,
        );
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
        JumpIfToBooleanFalseConstantAssembler::destroy(this)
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

impl JumpIfNullAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // jump_if_null <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the null constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfNull, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2284,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::jump_if_tagged_equal_i32(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // jump_if_null <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the null constant.
    }
}

impl rt::Destroy for JumpIfNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNullAssembler) { JumpIfNullAssembler::destroy(this) }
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

impl JumpIfNullConstantAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the null constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfNullConstant, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfNullConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2293,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::jump_if_tagged_equal_constant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the null constant.
    }
}

impl rt::Destroy for JumpIfNullConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNullConstantAssembler) { JumpIfNullConstantAssembler::destroy(this) }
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

impl JumpIfNotNullAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // jump_if_not_null <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is not the null constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfNotNull, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfNotNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2302,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::jump_if_tagged_not_equal_i32(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // jump_if_not_null <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is not the null constant.
    }
}

impl rt::Destroy for JumpIfNotNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNotNullAssembler) { JumpIfNotNullAssembler::destroy(this) }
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

impl JumpIfNotNullConstantAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfNotNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is not the null constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfNotNullConstant, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfNotNullConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2311,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::jump_if_tagged_not_equal_constant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfNotNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is not the null constant.
    }
}

impl rt::Destroy for JumpIfNotNullConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNotNullConstantAssembler) { JumpIfNotNullConstantAssembler::destroy(this) }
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

impl JumpIfUndefinedAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // jump_if_undefined <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the undefined constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfUndefined, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfUndefined".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2320,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::jump_if_tagged_equal_i32(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // jump_if_undefined <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the undefined constant.
    }
}

impl rt::Destroy for JumpIfUndefinedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfUndefinedAssembler) { JumpIfUndefinedAssembler::destroy(this) }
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

impl JumpIfUndefinedConstantAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfUndefinedConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the undefined constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfUndefinedConstant, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfUndefinedConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2329,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::jump_if_tagged_equal_constant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfUndefinedConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the undefined constant.
    }
}

impl rt::Destroy for JumpIfUndefinedConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfUndefinedConstantAssembler) { JumpIfUndefinedConstantAssembler::destroy(this) }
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

impl JumpIfNotUndefinedAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // jump_if_not_undefined <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is not the undefined constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfNotUndefined, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfNotUndefined".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2338,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::jump_if_tagged_not_equal_i32(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // jump_if_not_undefined <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is not the undefined constant.
    }
}

impl rt::Destroy for JumpIfNotUndefinedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNotUndefinedAssembler) { JumpIfNotUndefinedAssembler::destroy(this) }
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

impl JumpIfNotUndefinedConstantAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfNotUndefinedConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is not the undefined
        // constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfNotUndefinedConstant, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfNotUndefinedConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2348,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::jump_if_tagged_not_equal_constant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
        JumpIfNotUndefinedConstantAssembler::destroy(this)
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

impl JumpIfUndefinedOrNullAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // jump_if_undefined_or_null <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the undefined constant or the null constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfUndefinedOrNull, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfUndefinedOrNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2357,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            do_jump = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                accumulator,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1738_VALUE.p() }),
            )),
            do_jump,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                this as *mut CodeStubAssembler,
                accumulator,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_716_VALUE.p() }),
            )),
            do_jump,
            GotoHint::None,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, do_jump);
        let relative_jump = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_u_imm_word(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // jump_if_undefined_or_null <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the undefined constant or the null constant.
    }
}

impl rt::Destroy for JumpIfUndefinedOrNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfUndefinedOrNullAssembler) { JumpIfUndefinedOrNullAssembler::destroy(this) }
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

impl JumpIfUndefinedOrNullConstantAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfUndefinedOrNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the undefined constant or
        // the null constant.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfUndefinedOrNullConstant, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfUndefinedOrNullConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2375,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            do_jump = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                accumulator,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_541_VALUE.p() }),
            )),
            do_jump,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                this as *mut CodeStubAssembler,
                accumulator,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1420_VALUE.p() }),
            )),
            do_jump,
            GotoHint::None,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, do_jump);
        let relative_jump = InterpreterAssembler::load_and_untag_constant_pool_entry_at_operand_index(
            this as *mut InterpreterAssembler,
            0,
        );
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
        JumpIfUndefinedOrNullConstantAssembler::destroy(this)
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

impl JumpIfJSReceiverAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // jump_if_js_receiver <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is a JSReceiver.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfJSReceiver, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfJSReceiver".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2392,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            if_object = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_notobject = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_notsmi = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(accumulator),
            )),
            if_notobject,
            if_notsmi,
            BranchHint::None,
        );
        bind!(this, if_notsmi);
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver(
                this as *mut CodeStubAssembler,
                cast!(this, accumulator),
            )),
            if_object,
            if_notobject,
            BranchHint::None,
        );
        bind!(this, if_object);
        let relative_jump = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_u_imm_word(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
        bind!(this, if_notobject);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // jump_if_js_receiver <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is a JSReceiver.
    }
}

impl rt::Destroy for JumpIfJSReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfJSReceiverAssembler) { JumpIfJSReceiverAssembler::destroy(this) }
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

impl JumpIfJSReceiverConstantAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfJSReceiverConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is a JSReceiver.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfJSReceiverConstant, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfJSReceiverConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2412,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            if_object = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_notobject =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_notsmi = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(accumulator),
            )),
            if_notobject,
            if_notsmi,
            BranchHint::None,
        );
        bind!(this, if_notsmi);
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver(
                this as *mut CodeStubAssembler,
                cast!(this, accumulator),
            )),
            if_object,
            if_notobject,
            BranchHint::None,
        );
        bind!(this, if_object);
        let relative_jump = InterpreterAssembler::load_and_untag_constant_pool_entry_at_operand_index(
            this as *mut InterpreterAssembler,
            0,
        );
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
        bind!(this, if_notobject);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfJSReceiverConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is a JSReceiver.
    }
}

impl rt::Destroy for JumpIfJSReceiverConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfJSReceiverConstantAssembler) { JumpIfJSReceiverConstantAssembler::destroy(this) }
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

impl JumpIfForInDoneAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // jump_if_for_in_done <imm> <index> <cache_length>
        //
        // Jump by the number of bytes represented by an immediate operand if the end of
        // the enumerable properties has been reached.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfForInDone, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfForInDone".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2433,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let index = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 1);
        let cache_length = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 2);
        // Check if {index} is at {cache_length} already.
        rt::object!(
            if_done = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_done =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(index),
                TNode::<UnionObject>::from_t_node_object(cache_length),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1192_VALUE.p() }),
            )),
            if_done,
            if_not_done,
            BranchHint::None,
        );
        bind!(this, if_done);
        let relative_jump = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_u_imm_word(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
        bind!(this, if_not_done);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // jump_if_for_in_done <imm> <index> <cache_length>
        //
        // Jump by the number of bytes represented by an immediate operand if the end of
        // the enumerable properties has been reached.
    }
}

impl rt::Destroy for JumpIfForInDoneAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfForInDoneAssembler) { JumpIfForInDoneAssembler::destroy(this) }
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

impl JumpIfForInDoneConstantAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfForInDoneConstant <idx> <index> <cache_length>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the end of the enumerable properties has been reached.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpIfForInDoneConstant, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpIfForInDoneConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2453,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let index = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 1);
        let cache_length = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 2);
        // Check if {index} is at {cache_length} already.
        rt::object!(
            if_done = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_done =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(index),
                TNode::<UnionObject>::from_t_node_object(cache_length),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_530_VALUE.p() }),
            )),
            if_done,
            if_not_done,
            BranchHint::None,
        );
        bind!(this, if_done);
        let relative_jump = InterpreterAssembler::load_and_untag_constant_pool_entry_at_operand_index(
            this as *mut InterpreterAssembler,
            0,
        );
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
        bind!(this, if_not_done);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfForInDoneConstant <idx> <index> <cache_length>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the end of the enumerable properties has been reached.
    }
}

impl rt::Destroy for JumpIfForInDoneConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfForInDoneConstantAssembler) { JumpIfForInDoneConstantAssembler::destroy(this) }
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

impl JumpLoopAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpLoop <imm> <loop_depth>
        //
        // Jump by the number of bytes represented by the immediate operand |imm|. Also
        // performs a loop nesting check, a stack check, and potentially triggers OSR.
        rt::object!(assembler = Self::construct(state, Bytecode::JumpLoop, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JumpLoop".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2473,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let relative_jump = CodeAssembler::change_int32_to_int_ptr(
            this as *mut CodeAssembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::signed(
                this as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(InterpreterAssembler::bytecode_operand_u_imm(
                    this as *mut InterpreterAssembler,
                    0,
                )),
            )),
        );
        InterpreterAssembler::clobber_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            maybe_feedback_vector = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        rt::object!(
            ok = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            fbv_loaded = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        // Load FeedbackVector from Cache.
        TypedCodeAssemblerVariable::<HeapObject>::assign(
            maybe_feedback_vector,
            TNode::<HeapObject>::from_t_node_feedback_vector_union(InterpreterAssembler::load_feedback_vector(
                this as *mut InterpreterAssembler,
            )),
        );
        // If cache is empty, try to load from function closure.
        CodeAssembler::goto_if_not(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(TypedCodeAssemblerVariable::<HeapObject>::value(
                    maybe_feedback_vector,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_911_VALUE.p() }),
            )),
            fbv_loaded,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<HeapObject>::assign(
            maybe_feedback_vector,
            TNode::<HeapObject>::from_t_node_feedback_vector(
                CodeStubAssembler::load_feedback_vector_with_if_no_feedback_vector(
                    this as *mut CodeStubAssembler,
                    InterpreterAssembler::load_function_closure(this as *mut InterpreterAssembler),
                    ok,
                ),
            ),
        );
        // Update feedback vector stack cache.
        InterpreterAssembler::store_register(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_heap_object(TypedCodeAssemblerVariable::<HeapObject>::value(
                maybe_feedback_vector,
            )),
            Register::feedback_vector(),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, fbv_loaded);
        bind!(this, fbv_loaded);
        let feedback_vector =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                this as *mut CodeAssembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(maybe_feedback_vector),
                rt::EMPTY.as_ptr(),
            ));
        let osr_state = InterpreterAssembler::load_osr_state(this as *mut InterpreterAssembler, feedback_vector);
        let loop_depth = InterpreterAssembler::bytecode_operand_imm(this as *mut InterpreterAssembler, 1);
        rt::object!(
            maybe_osr_because_osr_state =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        // The quick initial OSR check. If it passes, we proceed on to more expensive
        // OSR logic.
        CodeAssembler::goto_if_not(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_greater_than_or_equal(
                this as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_int32_t(loop_depth),
                TNode::<Word32T>::from_t_node_int8_t(osr_state),
            )),
            maybe_osr_because_osr_state,
            GotoHint::None,
        );
        // Perhaps we've got cached baseline code?
        rt::object!(
            maybe_osr_because_baseline =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let sfi = CodeStubAssembler::load_object_field_shared_function_info(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_function(InterpreterAssembler::load_function_closure(
                this as *mut InterpreterAssembler,
            )),
            offset_of!(JSFunction, shared_function_info) as i32,
        );
        CodeStubAssembler::goto_if_shared_function_info_has_baseline_code(
            this as *mut CodeStubAssembler,
            sfi,
            maybe_osr_because_baseline,
        );
        CodeAssembler::goto(this as *mut CodeAssembler, ok);
        bind!(this, ok);
        // The backward jump can trigger a budget interrupt, which can handle stack
        // interrupts, so we don't need to explicitly handle them here.
        InterpreterAssembler::jump_backward(this as *mut InterpreterAssembler, relative_jump);
        bind!(this, maybe_osr_because_baseline);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_feedback_slot(
                this as *mut InterpreterAssembler,
                2,
            )),
        );
        InterpreterAssembler::on_stack_replacement(
            this as *mut InterpreterAssembler,
            context,
            feedback_vector,
            relative_jump,
            loop_depth,
            slot_index,
            osr_state,
            OnStackReplacementParams::BaselineCodeIsCached,
        );
        bind!(this, maybe_osr_because_osr_state);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_feedback_slot(
                this as *mut InterpreterAssembler,
                2,
            )),
        );
        InterpreterAssembler::on_stack_replacement(
            this as *mut InterpreterAssembler,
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
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpLoop <imm> <loop_depth>
        //
        // Jump by the number of bytes represented by the immediate operand |imm|. Also
        // performs a loop nesting check, a stack check, and potentially triggers OSR.
    }
}

impl rt::Destroy for JumpLoopAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpLoopAssembler) { JumpLoopAssembler::destroy(this) }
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

impl SwitchOnSmiNoFeedbackAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // switch_on_smi_no_feedback <table_start> <table_length> <case_value_base>
        //
        // Jump by the number of bytes defined by a Smi in a table in the constant pool,
        // where the table starts at |table_start| and has |table_length| entries.
        // The table is indexed by the accumulator, minus |case_value_base|. If the
        // case_value falls outside of the table |table_length|, fall-through to the
        // next bytecode.
        rt::object!(assembler = Self::construct(state, Bytecode::SwitchOnSmiNoFeedback, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SwitchOnSmiNoFeedback".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2553,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        // The accumulator must be a Smi.
        let acc = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let table_start =
            InterpreterAssembler::bytecode_operand_constant_pool_index(this as *mut InterpreterAssembler, 0);
        let table_length = InterpreterAssembler::bytecode_operand_u_imm_word(this as *mut InterpreterAssembler, 1);
        let case_value_base = InterpreterAssembler::bytecode_operand_imm_int_ptr(this as *mut InterpreterAssembler, 2);
        rt::object!(
            fall_through =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        // TODO(leszeks): Use this as an alternative to adding extra bytecodes ahead
        // of a jump-table optimized switch statement, using this code, in lieu of the
        // current case_value line.
        // TNode<IntPtrT> acc_intptr = try_tagged_to_int32_as_int_ptr(acc, &fall_through);
        // TNode<IntPtrT> case_value = IntPtrSub(acc_intptr, case_value_base);

        let case_value = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, cast_3!(this, acc)),
            case_value_base,
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(case_value),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0)),
            )),
            fall_through,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than_or_equal(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(case_value),
                TNode::<WordT>::from_t_node_uint_ptr_t(table_length),
            )),
            fall_through,
            GotoHint::None,
        );
        let entry = CodeAssembler::int_ptr_add_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(table_start),
            TNode::<WordT>::from_t_node_int_ptr_t(case_value),
        );
        let constant_entry = InterpreterAssembler::load_constant_pool_entry(this as *mut InterpreterAssembler, entry);
        CodeStubAssembler::fast_check(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(constant_entry),
            ),
        );
        let relative_jump = CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, cast_3!(this, constant_entry));
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
        bind!(this, fall_through);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
    unsafe fn destroy(this: *mut SwitchOnSmiNoFeedbackAssembler) { SwitchOnSmiNoFeedbackAssembler::destroy(this) }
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

impl CreateRegExpLiteralAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateRegExpLiteral <pattern_idx> <literal_idx> <flags>
        //
        // Creates a regular expression literal for literal index <literal_idx> with
        // <flags> and the pattern in <pattern_idx>.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateRegExpLiteral, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateRegExpLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2589,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let pattern =
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 1);
        let flags = CodeStubAssembler::smi_from_int32(
            this as *mut CodeStubAssembler,
            CodeAssembler::unchecked_cast_t_node::<Uint32T, Int32T>(
                this as *mut CodeAssembler,
                InterpreterAssembler::bytecode_operand_flag16(this as *mut InterpreterAssembler, 2),
            ),
        );
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            TypedCodeAssemblerVariable<JSRegExp>,
            result = TypedCodeAssemblerVariable::<JSRegExp>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP as u8 },
            >(this as *mut CodeAssembler)
        );
        rt::object!(
            constructor_assembler =
                ConstructorBuiltinsAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler))
        );
        TypedCodeAssemblerVariable::<JSRegExp>::assign(
            result,
            ConstructorBuiltinsAssembler::create_regexp_literal(
                constructor_assembler,
                feedback_vector,
                slot,
                TNode::<Object>::from_t_node_string(pattern),
                flags,
                context,
            ),
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_js_regexp(TypedCodeAssemblerVariable::<JSRegExp>::value(result)),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateRegExpLiteral <pattern_idx> <literal_idx> <flags>
        //
        // Creates a regular expression literal for literal index <literal_idx> with
        // <flags> and the pattern in <pattern_idx>.
    }
}

impl rt::Destroy for CreateRegExpLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateRegExpLiteralAssembler) { CreateRegExpLiteralAssembler::destroy(this) }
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

impl CreateArrayLiteralAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateArrayLiteral <element_idx> <literal_idx> <flags>
        //
        // Creates an array literal for literal index <literal_idx> with
        // CreateArrayLiteral flags <flags> and constant elements in <element_idx>.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateArrayLiteral, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateArrayLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2610,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let bytecode_flags = InterpreterAssembler::bytecode_operand_flag8(this as *mut InterpreterAssembler, 2);
        rt::object!(
            fast_shallow_clone =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            slow_clone = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        let flags_raw = CodeStubAssembler::decode_word_from_word32::<i32, 0, 5, u8, 0, 0>(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::from_t_node_uint32_t(bytecode_flags),
        );
        let flags = CodeStubAssembler::smi_tag(
            this as *mut CodeStubAssembler,
            CodeAssembler::signed_word_t(this as *mut CodeAssembler, TNode::<WordT>::from_t_node_uint_ptr_t(flags_raw)),
        );
        let array_boilerplate_description =
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 0);
        //  No feedback, so handle it as a slow case.
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_428_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_2::<{ BitFieldBool5U8::MASK_BOOL }>(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(bytecode_flags),
            )),
            fast_shallow_clone,
            slow_clone,
            BranchHint::None,
        );
        bind!(this, fast_shallow_clone);
        {
            rt::object!(
                constructor_assembler =
                    ConstructorBuiltinsAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler))
            );
            let result = ConstructorBuiltinsAssembler::create_shallow_array_literal(
                constructor_assembler,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        this as *mut CodeAssembler,
                        feedback_vector,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                slot,
                context,
                AllocationSiteMode::TRACK_ALLOCATION_SITE,
                call_runtime,
            );
            InterpreterAssembler::set_accumulator(
                this as *mut InterpreterAssembler,
                TNode::<Object>::from_t_node_js_array(result),
            );
            InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        }
        bind!(this, slow_clone);
        let result =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_array_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                CodeAssembler::call_builtin_t_node_builtin::<HeapObject, TaggedIndex, Object, Smi, Object>(
                    this as *mut CodeAssembler,
                    builtin::CreateArrayFromSlowBoilerplate,
                    TNode::<Object>::from_t_node_context(context),
                    feedback_vector,
                    slot,
                    array_boilerplate_description,
                    flags,
                ),
                rt::EMPTY.as_ptr(),
            ));
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_js_array(result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, call_runtime);
        let result = CodeAssembler::call_runtime_object_function_id_t_node::<HeapObject, TaggedIndex, Smi>(
            this as *mut CodeAssembler,
            FunctionId::CreateArrayLiteral,
            TNode::<Object>::from_t_node_context(context),
            feedback_vector,
            slot,
            array_boilerplate_description,
            flags,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateArrayLiteral <element_idx> <literal_idx> <flags>
        //
        // Creates an array literal for literal index <literal_idx> with
        // CreateArrayLiteral flags <flags> and constant elements in <element_idx>.
    }
}

impl rt::Destroy for CreateArrayLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateArrayLiteralAssembler) { CreateArrayLiteralAssembler::destroy(this) }
}

/// CreateEmptyArrayLiteral <literal_idx>
///
/// Creates an empty JSArray literal for literal index <literal_idx>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEmptyArrayLiteralAssembler {
    pub base: InterpreterAssembler,
}

impl CreateEmptyArrayLiteralAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateEmptyArrayLiteral <literal_idx>
        //
        // Creates an empty JSArray literal for literal index <literal_idx>.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateEmptyArrayLiteral, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateEmptyArrayLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2665,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let maybe_feedback_vector = InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler);
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 0);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            no_feedback = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            result = TypedCodeAssemblerVariable::<JSArray>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 }>(
                this as *mut CodeAssembler
            )
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_feedback_vector_union(maybe_feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1915_VALUE.p() }),
            )),
            no_feedback,
            GotoHint::None,
        );
        rt::object!(
            constructor_assembler =
                ConstructorBuiltinsAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler))
        );
        TypedCodeAssemblerVariable::<JSArray>::assign(
            result,
            ConstructorBuiltinsAssembler::create_empty_array_literal(
                constructor_assembler,
                CodeAssemblerCheckedNodeFeedbackVector::to_feedback_vector_t_node(&mut CodeAssembler::cast_t_node::<
                    Union<FeedbackVector, Undefined>,
                >(
                    this as *mut CodeAssembler,
                    maybe_feedback_vector,
                    rt::EMPTY.as_ptr(),
                )),
                slot,
                context,
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, no_feedback);
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            this as *mut CodeStubAssembler,
            get_initial_fast_elements_kind(),
            CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context),
        );
        let length = CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 0);
        let capacity = CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0);
        TypedCodeAssemblerVariable::<JSArray>::assign(
            result,
            CodeStubAssembler::allocate_js_array_int_ptr_t(
                this as *mut CodeStubAssembler,
                get_initial_fast_elements_kind(),
                array_map,
                capacity,
                length,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, end);
        bind!(this, end);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_js_array(TypedCodeAssemblerVariable::<JSArray>::value(result)),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateEmptyArrayLiteral <literal_idx>
        //
        // Creates an empty JSArray literal for literal index <literal_idx>.
    }
}

impl rt::Destroy for CreateEmptyArrayLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateEmptyArrayLiteralAssembler) { CreateEmptyArrayLiteralAssembler::destroy(this) }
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

impl CreateArrayFromIterableAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // create_array_from_iterable
        //
        // Spread the given iterable from the accumulator into a new JSArray.
        // TODO(neis): Turn this into an intrinsic when we're running out of bytecodes.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateArrayFromIterable, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateArrayFromIterable".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2700,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let iterable = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_builtin_object::<Object>(
            this as *mut CodeAssembler,
            builtin::IterableToListWithSymbolLookup,
            TNode::<Object>::from_t_node_context(context),
            iterable,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // create_array_from_iterable
        //
        // Spread the given iterable from the accumulator into a new JSArray.
        // TODO(neis): Turn this into an intrinsic when we're running out of bytecodes.
    }
}

impl rt::Destroy for CreateArrayFromIterableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateArrayFromIterableAssembler) { CreateArrayFromIterableAssembler::destroy(this) }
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

impl CreateObjectLiteralAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateObjectLiteral <element_idx> <literal_idx> <flags>
        //
        // Creates an object literal for literal index <literal_idx> with
        // CreateObjectLiteralFlags <flags> and constant elements in <element_idx>.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateObjectLiteral, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateObjectLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2713,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 1);
        let bytecode_flags = InterpreterAssembler::bytecode_operand_flag8(this as *mut InterpreterAssembler, 2);
        let object_boilerplate_description =
            <CodeAssemblerCheckedNode<Object, true>>::to_object_boilerplate_description_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    this as *mut CodeAssembler,
                    InterpreterAssembler::load_constant_pool_entry_at_operand_index(
                        this as *mut InterpreterAssembler,
                        0,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
        let flags_raw = CodeStubAssembler::decode_word_from_word32::<i32, 0, 5, u8, 0, 0>(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::from_t_node_uint32_t(bytecode_flags),
        );
        let flags = CodeStubAssembler::smi_tag(
            this as *mut CodeStubAssembler,
            CodeAssembler::signed_word_t(this as *mut CodeAssembler, TNode::<WordT>::from_t_node_uint_ptr_t(flags_raw)),
        );
        rt::object!(
            fast_shallow_clone =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            slow_clone = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        // No feedback, so handle it as a slow case.

        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_125_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        // Check if we can do a fast clone or have to call the runtime.
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_2::<{ BitFieldBool5U8::MASK_BOOL }>(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(bytecode_flags),
            )),
            fast_shallow_clone,
            slow_clone,
            BranchHint::None,
        );
        bind!(this, fast_shallow_clone);
        {
            // If we can do a fast clone do the fast-path in CreateShallowObjectLiteral.
            rt::object!(
                constructor_assembler =
                    ConstructorBuiltinsAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler))
            );
            let result = ConstructorBuiltinsAssembler::create_shallow_object_literal(
                constructor_assembler,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        this as *mut CodeAssembler,
                        feedback_vector,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                slot,
                call_runtime,
            );
            InterpreterAssembler::set_accumulator(
                this as *mut InterpreterAssembler,
                TNode::<Object>::from_t_node_heap_object(result),
            );
            InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        }
        bind!(this, slow_clone);
        let result =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                CodeAssembler::call_builtin_t_node_builtin::<
                    HeapObject,
                    TaggedIndex,
                    ObjectBoilerplateDescription,
                    Smi,
                    Object,
                >(
                    this as *mut CodeAssembler,
                    builtin::CreateObjectFromSlowBoilerplate,
                    TNode::<Object>::from_t_node_context(context),
                    feedback_vector,
                    slot,
                    object_boilerplate_description,
                    flags,
                ),
                rt::EMPTY.as_ptr(),
            ));
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, call_runtime);
        let result =
            CodeAssembler::call_runtime_t_node::<HeapObject, TaggedIndex, ObjectBoilerplateDescription, Smi, Object>(
                this as *mut CodeAssembler,
                FunctionId::CreateObjectLiteral,
                TNode::<Object>::from_t_node_context(context),
                feedback_vector,
                slot,
                object_boilerplate_description,
                flags,
            );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        // TODO(klaasb) build a single dispatch once the call is inlined
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateObjectLiteral <element_idx> <literal_idx> <flags>
        //
        // Creates an object literal for literal index <literal_idx> with
        // CreateObjectLiteralFlags <flags> and constant elements in <element_idx>.
    }
}

impl rt::Destroy for CreateObjectLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateObjectLiteralAssembler) { CreateObjectLiteralAssembler::destroy(this) }
}

/// CreateEmptyObjectLiteral
///
/// Creates an empty JSObject literal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEmptyObjectLiteralAssembler {
    pub base: InterpreterAssembler,
}

impl CreateEmptyObjectLiteralAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateEmptyObjectLiteral
        //
        // Creates an empty JSObject literal.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateEmptyObjectLiteral, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateEmptyObjectLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2769,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            constructor_assembler =
                ConstructorBuiltinsAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler))
        );
        let result = ConstructorBuiltinsAssembler::create_empty_object_literal(constructor_assembler, context);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateEmptyObjectLiteral
        //
        // Creates an empty JSObject literal.
    }
}

impl rt::Destroy for CreateEmptyObjectLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateEmptyObjectLiteralAssembler) { CreateEmptyObjectLiteralAssembler::destroy(this) }
}

/// get_private_field <context> <slot_index> <depth> <object> <slot>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPrivateFieldAssembler {
    pub base: InterpreterAssembler,
}

impl GetPrivateFieldAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // get_private_field <context> <slot_index> <depth> <object> <slot>
        rt::object!(assembler = Self::construct(state, Bytecode::GetPrivateField, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GetPrivateField".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2779,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context =
            <CodeAssemblerCheckedNode<Object, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_context_slot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 2);
        let symbol_context =
            InterpreterAssembler::get_context_at_depth(this as *mut InterpreterAssembler, context, depth);
        let symbol = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            symbol_context,
            slot_index,
        );
        let object = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 3);
        let feedback_slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 4);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let result = CodeAssembler::call_builtin_t_node_builtin::<Object, Object, TaggedIndex, HeapObject, Object>(
            this as *mut CodeAssembler,
            builtin::KeyedLoadIC,
            TNode::<Object>::from_t_node_context(context),
            object,
            symbol,
            feedback_slot,
            feedback_vector,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // get_private_field <context> <slot_index> <depth> <object> <slot>
    }
}

impl rt::Destroy for GetPrivateFieldAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetPrivateFieldAssembler) { GetPrivateFieldAssembler::destroy(this) }
}

/// set_private_field <context> <slot_index> <depth> <object> <value> <slot>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrivateFieldAssembler {
    pub base: InterpreterAssembler,
}

impl SetPrivateFieldAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // set_private_field <context> <slot_index> <depth> <object> <value> <slot>
        rt::object!(assembler = Self::construct(state, Bytecode::SetPrivateField, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetPrivateField".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2796,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context =
            <CodeAssemblerCheckedNode<Object, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(InterpreterAssembler::bytecode_operand_context_slot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 2);
        let symbol_context =
            InterpreterAssembler::get_context_at_depth(this as *mut InterpreterAssembler, context, depth);
        let symbol = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            symbol_context,
            slot_index,
        );
        let object = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 3);
        let feedback_slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 4);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let result = CodeAssembler::call_builtin_t_node_t_node::<Object, Object, Object, TaggedIndex, HeapObject, Object>(
            this as *mut CodeAssembler,
            builtin::KeyedStoreIC,
            TNode::<Object>::from_t_node_context(context),
            object,
            symbol,
            InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler),
            feedback_slot,
            feedback_vector,
        );
        InterpreterAssembler::clobber_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // set_private_field <context> <slot_index> <depth> <object> <value> <slot>
    }
}

impl rt::Destroy for SetPrivateFieldAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrivateFieldAssembler) { SetPrivateFieldAssembler::destroy(this) }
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

impl SetPrototypePropertiesAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // set_prototype_properties <name_index>
        //
        // Merges the boilerpateObject at <name_index> into the prototype of the object
        // currently in accumulator
        rt::object!(assembler = Self::construct(state, Bytecode::SetPrototypeProperties, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetPrototypeProperties".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2817,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let proto_boilerplate_description =
            <CodeAssemblerCheckedNode<Object, true>>::to_object_boilerplate_description_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    this as *mut CodeAssembler,
                    InterpreterAssembler::load_constant_pool_entry_at_operand_index(
                        this as *mut InterpreterAssembler,
                        0,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
        let start_slot = InterpreterAssembler::bytecode_operand_feedback_slot_smi(this as *mut InterpreterAssembler, 1);
        let feedback_cell_array = CodeStubAssembler::load_closure_feedback_array(
            this as *mut CodeStubAssembler,
            InterpreterAssembler::load_function_closure(this as *mut InterpreterAssembler),
        );
        // The object (in accumulator) upon whose prototype
        // boilerplate shall be applied
        // ObjectBoilerplateDescription whose properties will be
        // merged in to the above object
        // Array of feedback cells. Needed to instantiate
        // ShareFunctionInfo(s) from the boilerplate
        // Index of the feedback cell of the first ShareFunctionInfo.
        // We may assume all other SFI to be tightly packed.
        let result = CodeAssembler::call_runtime_closure_feedback_cell_array(
            this as *mut CodeAssembler,
            FunctionId::SetPrototypeProperties,
            TNode::<Object>::from_t_node_context(context),
            object,
            proto_boilerplate_description,
            feedback_cell_array,
            start_slot,
        );
        InterpreterAssembler::clobber_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterLoadGlobalAssembler::destroy(this as *mut InterpreterLoadGlobalAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLoadGlobalAssembler::construct(this as *mut InterpreterLoadGlobalAssembler, state, bytecode, scale);
        // set_prototype_properties <name_index>
        //
        // Merges the boilerpateObject at <name_index> into the prototype of the object
        // currently in accumulator
    }
}

impl rt::Destroy for SetPrototypePropertiesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypePropertiesAssembler) { SetPrototypePropertiesAssembler::destroy(this) }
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

impl CloneObjectAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // clone_object <source_idx> <flags> <feedback_slot>
        //
        // Allocates a new JSObject with each enumerable own property copied from
        // {source}, converting getters into data properties.
        rt::object!(assembler = Self::construct(state, Bytecode::CloneObject, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CloneObject".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2850,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let source = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let bytecode_flags = InterpreterAssembler::bytecode_operand_flag8(this as *mut InterpreterAssembler, 1);
        let raw_flags = CodeStubAssembler::decode_word_from_word32::<i32, 0, 5, u8, 0, 0>(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::from_t_node_uint32_t(bytecode_flags),
        );
        let smi_flags = CodeStubAssembler::smi_tag(
            this as *mut CodeStubAssembler,
            CodeAssembler::signed_word_t(this as *mut CodeAssembler, TNode::<WordT>::from_t_node_uint_ptr_t(raw_flags)),
        );
        let slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 2);
        let maybe_feedback_vector = InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_builtin_t_node_builtin::<
            Object,
            Smi,
            TaggedIndex,
            Union<FeedbackVector, Undefined>,
            Object,
        >(
            this as *mut CodeAssembler,
            builtin::CloneObjectIC,
            TNode::<Object>::from_t_node_context(context),
            source,
            smi_flags,
            slot,
            maybe_feedback_vector,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // clone_object <source_idx> <flags> <feedback_slot>
        //
        // Allocates a new JSObject with each enumerable own property copied from
        // {source}, converting getters into data properties.
    }
}

impl rt::Destroy for CloneObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CloneObjectAssembler) { CloneObjectAssembler::destroy(this) }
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

impl GetTemplateObjectAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // GetTemplateObject <descriptor_idx> <literal_idx>
        //
        // Creates the template to pass for tagged templates and returns it in the
        // accumulator, creating and caching the site object on-demand as per the
        // specification.
        rt::object!(assembler = Self::construct(state, Bytecode::GetTemplateObject, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GetTemplateObject".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2872,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let closure = InterpreterAssembler::load_function_closure(this as *mut InterpreterAssembler);
        let shared_info = CodeStubAssembler::load_object_field_shared_function_info(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_function(closure),
            offset_of!(JSFunction, shared_function_info) as i32,
        );
        let description =
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 0);
        let slot = InterpreterAssembler::bytecode_operand_feedback_slot(this as *mut InterpreterAssembler, 1);
        let maybe_feedback_vector = InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_builtin_t_node_builtin::<
            SharedFunctionInfo,
            Object,
            UintPtrT,
            Union<FeedbackVector, Undefined>,
            Object,
        >(
            this as *mut CodeAssembler,
            builtin::GetTemplateObject,
            TNode::<Object>::from_t_node_context(context),
            shared_info,
            description,
            slot,
            maybe_feedback_vector,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // GetTemplateObject <descriptor_idx> <literal_idx>
        //
        // Creates the template to pass for tagged templates and returns it in the
        // accumulator, creating and caching the site object on-demand as per the
        // specification.
    }
}

impl rt::Destroy for GetTemplateObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetTemplateObjectAssembler) { GetTemplateObjectAssembler::destroy(this) }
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

impl CreateClosureAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateClosure <index> <slot> <flags>
        //
        // Creates a new closure for SharedFunctionInfo at position |index| in the
        // constant pool. Uses the FastNewClosure builtin if FastNewClosureBit is set
        // in |flags|, otherwise calls the runtime.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateClosure, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateClosure".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2893,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let shared =
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 0);
        let flags = InterpreterAssembler::bytecode_operand_flag8(this as *mut InterpreterAssembler, 2);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::bytecode_operand_feedback_slot(this as *mut InterpreterAssembler, 1);
        let feedback_cell_array = CodeStubAssembler::load_closure_feedback_array(
            this as *mut CodeStubAssembler,
            InterpreterAssembler::load_function_closure(this as *mut InterpreterAssembler),
        );
        let feedback_cell = CodeStubAssembler::load_array_element::<ClosureFeedbackCellArray, UintPtrT, FeedbackCell>(
            this as *mut CodeStubAssembler,
            feedback_cell_array,
            slot,
            0,
        );
        rt::object!(
            if_fast = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_slow = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_2::<{ BitFieldBool0U8::MASK_BOOL }>(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(flags),
            )),
            if_fast,
            if_slow,
            BranchHint::None,
        );
        bind!(this, if_fast);
        let result = CodeAssembler::call_builtin::<Object, FeedbackCell, Object>(
            this as *mut CodeAssembler,
            builtin::FastNewClosure,
            TNode::<Object>::from_t_node_context(context),
            shared,
            feedback_cell,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, if_slow);
        let result = CodeAssembler::call_runtime_function_id_object::<FeedbackCell>(
            this as *mut CodeAssembler,
            FunctionId::NewClosure,
            TNode::<Object>::from_t_node_context(context),
            shared,
            feedback_cell,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateClosure <index> <slot> <flags>
        //
        // Creates a new closure for SharedFunctionInfo at position |index| in the
        // constant pool. Uses the FastNewClosure builtin if FastNewClosureBit is set
        // in |flags|, otherwise calls the runtime.
    }
}

impl rt::Destroy for CreateClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateClosureAssembler) { CreateClosureAssembler::destroy(this) }
}

/// create_block_context <index>
///
/// Creates a new block context with the scope info constant at |index|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateBlockContextAssembler {
    pub base: InterpreterAssembler,
}

impl CreateBlockContextAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // create_block_context <index>
        //
        // Creates a new block context with the scope info constant at |index|.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateBlockContext, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateBlockContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2928,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let scope_info =
            <CodeAssemblerCheckedNode<Object, true>>::to_scope_info_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            CodeAssembler::call_runtime_object_function_id::<ScopeInfo, Object>(
                this as *mut CodeAssembler,
                FunctionId::PushBlockContext,
                TNode::<Object>::from_t_node_context(context),
                scope_info,
            ),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // create_block_context <index>
        //
        // Creates a new block context with the scope info constant at |index|.
    }
}

impl rt::Destroy for CreateBlockContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateBlockContextAssembler) { CreateBlockContextAssembler::destroy(this) }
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

impl CreateCatchContextAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // create_catch_context <exception> <scope_info_idx>
        //
        // Creates a new context for a catch block with the |exception| in a register
        // and the ScopeInfo at |scope_info_idx|.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateCatchContext, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateCatchContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2939,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let exception = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let scope_info =
            <CodeAssemblerCheckedNode<Object, true>>::to_scope_info_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 1),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            CodeAssembler::call_runtime_function_id_object::<ScopeInfo>(
                this as *mut CodeAssembler,
                FunctionId::PushCatchContext,
                TNode::<Object>::from_t_node_context(context),
                exception,
                scope_info,
            ),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // create_catch_context <exception> <scope_info_idx>
        //
        // Creates a new context for a catch block with the |exception| in a register
        // and the ScopeInfo at |scope_info_idx|.
    }
}

impl rt::Destroy for CreateCatchContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateCatchContextAssembler) { CreateCatchContextAssembler::destroy(this) }
}

/// CreateFunctionContext <scope_info_idx> <slots>
///
/// Creates a new context with number of |slots| for the function closure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateFunctionContextAssembler {
    pub base: InterpreterAssembler,
}

impl CreateFunctionContextAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateFunctionContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for the function closure.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateFunctionContext, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateFunctionContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2951,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let scope_info_idx =
            InterpreterAssembler::bytecode_operand_constant_pool_index(this as *mut InterpreterAssembler, 0);
        let scope_info =
            <CodeAssemblerCheckedNode<Object, true>>::to_scope_info_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_constant_pool_entry(
                    this as *mut InterpreterAssembler,
                    TNode::<WordT>::from_t_node_uint_ptr_t(scope_info_idx),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let slots = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            constructor_assembler =
                ConstructorBuiltinsAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler))
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_context(ConstructorBuiltinsAssembler::fast_new_function_context(
                constructor_assembler,
                scope_info,
                slots,
                context,
                ScopeType::FUNCTION_SCOPE,
                ContextMode::NoContextCells,
            )),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateFunctionContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for the function closure.
    }
}

impl rt::Destroy for CreateFunctionContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateFunctionContextAssembler) { CreateFunctionContextAssembler::destroy(this) }
}

/// CreateFunctionContext <scope_info_idx> <slots>
///
/// Creates a new context with number of |slots| for the function closure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateFunctionContextWithCellsAssembler {
    pub base: InterpreterAssembler,
}

impl CreateFunctionContextWithCellsAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateFunctionContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for the function closure.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateFunctionContextWithCells, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateFunctionContextWithCells".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2966,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let scope_info_idx =
            InterpreterAssembler::bytecode_operand_constant_pool_index(this as *mut InterpreterAssembler, 0);
        let scope_info =
            <CodeAssemblerCheckedNode<Object, true>>::to_scope_info_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_constant_pool_entry(
                    this as *mut InterpreterAssembler,
                    TNode::<WordT>::from_t_node_uint_ptr_t(scope_info_idx),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let slots = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            constructor_assembler =
                ConstructorBuiltinsAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler))
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_context(ConstructorBuiltinsAssembler::fast_new_function_context(
                constructor_assembler,
                scope_info,
                slots,
                context,
                ScopeType::FUNCTION_SCOPE,
                ContextMode::HasContextCells,
            )),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateFunctionContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for the function closure.
    }
}

impl rt::Destroy for CreateFunctionContextWithCellsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateFunctionContextWithCellsAssembler) {
        CreateFunctionContextWithCellsAssembler::destroy(this)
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

impl CreateEvalContextAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // create_eval_context <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for an eval closure.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateEvalContext, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateEvalContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2981,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let scope_info_idx =
            InterpreterAssembler::bytecode_operand_constant_pool_index(this as *mut InterpreterAssembler, 0);
        let scope_info =
            <CodeAssemblerCheckedNode<Object, true>>::to_scope_info_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_constant_pool_entry(
                    this as *mut InterpreterAssembler,
                    TNode::<WordT>::from_t_node_uint_ptr_t(scope_info_idx),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let slots = InterpreterAssembler::bytecode_operand_u_imm(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            constructor_assembler =
                ConstructorBuiltinsAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler))
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_context(ConstructorBuiltinsAssembler::fast_new_function_context(
                constructor_assembler,
                scope_info,
                slots,
                context,
                ScopeType::EVAL_SCOPE,
                ContextMode::NoContextCells,
            )),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // create_eval_context <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for an eval closure.
    }
}

impl rt::Destroy for CreateEvalContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateEvalContextAssembler) { CreateEvalContextAssembler::destroy(this) }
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

impl CreateWithContextAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // create_with_context <register> <scope_info_idx>
        //
        // Creates a new context with the ScopeInfo at |scope_info_idx| for a
        // with-statement with the object in |register|.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateWithContext, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateWithContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2996,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let scope_info =
            <CodeAssemblerCheckedNode<Object, true>>::to_scope_info_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 1),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            CodeAssembler::call_runtime_function_id_object::<ScopeInfo>(
                this as *mut CodeAssembler,
                FunctionId::PushWithContext,
                TNode::<Object>::from_t_node_context(context),
                object,
                scope_info,
            ),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // create_with_context <register> <scope_info_idx>
        //
        // Creates a new context with the ScopeInfo at |scope_info_idx| for a
        // with-statement with the object in |register|.
    }
}

impl rt::Destroy for CreateWithContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateWithContextAssembler) { CreateWithContextAssembler::destroy(this) }
}

/// CreateMappedArguments
///
/// Creates a new mapped arguments object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateMappedArgumentsAssembler {
    pub base: InterpreterAssembler,
}

impl CreateMappedArgumentsAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateMappedArguments
        //
        // Creates a new mapped arguments object.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateMappedArguments, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateMappedArguments".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3008,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let closure = InterpreterAssembler::load_function_closure(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            if_duplicate_parameters =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_not_duplicate_parameters =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        // Check if function has duplicate parameters.
        // TODO(rmcilroy): Remove this check when FastNewSloppyArgumentsStub supports
        // duplicate parameters.
        let shared_info = CodeStubAssembler::load_object_field_shared_function_info(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_function(closure),
            offset_of!(JSFunction, shared_function_info) as i32,
        );
        let flags = CodeStubAssembler::load_object_field_uint32_t(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_shared_function_info(shared_info),
            offset_of!(SharedFunctionInfo, flags) as i32,
        );
        let has_duplicate_parameters = CodeStubAssembler::is_set_word32::<{ BitFieldBool11U32::MASK_BOOL }>(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::from_t_node_uint32_t(flags),
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(has_duplicate_parameters),
            if_duplicate_parameters,
            if_not_duplicate_parameters,
            BranchHint::None,
        );
        bind!(this, if_not_duplicate_parameters);
        let result = TNode::<JSObject>::from_t_node_js_arguments_object(
            TorqueGeneratedExportedMacrosAssembler::EmitFastNewSloppyArguments(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                context,
                closure,
            ),
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, if_duplicate_parameters);
        let result = CodeAssembler::call_runtime_object_function_id::<JSFunction, Object>(
            this as *mut CodeAssembler,
            FunctionId::NewSloppyArguments,
            TNode::<Object>::from_t_node_context(context),
            closure,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateMappedArguments
        //
        // Creates a new mapped arguments object.
    }
}

impl rt::Destroy for CreateMappedArgumentsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateMappedArgumentsAssembler) { CreateMappedArgumentsAssembler::destroy(this) }
}

/// CreateUnmappedArguments
///
/// Creates a new unmapped arguments object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateUnmappedArgumentsAssembler {
    pub base: InterpreterAssembler,
}

impl CreateUnmappedArgumentsAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateUnmappedArguments
        //
        // Creates a new unmapped arguments object.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateUnmappedArguments, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateUnmappedArguments".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3046,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let closure = InterpreterAssembler::load_function_closure(this as *mut InterpreterAssembler);
        rt::local!(
            builtins_assembler =
                TorqueGeneratedExportedMacrosAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler))
        );
        let result = TNode::<JSObject>::from_t_node_js_arguments_object(
            TorqueGeneratedExportedMacrosAssembler::EmitFastNewStrictArguments(builtins_assembler, context, closure),
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateUnmappedArguments
        //
        // Creates a new unmapped arguments object.
    }
}

impl rt::Destroy for CreateUnmappedArgumentsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateUnmappedArgumentsAssembler) { CreateUnmappedArgumentsAssembler::destroy(this) }
}

/// CreateRestParameter
///
/// Creates a new rest parameter array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateRestParameterAssembler {
    pub base: InterpreterAssembler,
}

impl CreateRestParameterAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateRestParameter
        //
        // Creates a new rest parameter array.
        rt::object!(assembler = Self::construct(state, Bytecode::CreateRestParameter, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateRestParameter".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3059,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let closure = InterpreterAssembler::load_function_closure(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::local!(
            builtins_assembler =
                TorqueGeneratedExportedMacrosAssembler::construct(CodeAssembler::state(this as *mut CodeAssembler))
        );
        let result = TNode::<JSObject>::from_t_node_js_array(
            TorqueGeneratedExportedMacrosAssembler::EmitFastNewRestArguments(builtins_assembler, context, closure),
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateRestParameter
        //
        // Creates a new rest parameter array.
    }
}

impl rt::Destroy for CreateRestParameterAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateRestParameterAssembler) { CreateRestParameterAssembler::destroy(this) }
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

impl SetPendingMessageAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // SetPendingMessage
        //
        // Sets the pending message to the value in the accumulator, and returns the
        // previous pending message in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::SetPendingMessage, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetPendingMessage".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3073,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let previous_message = TNode::<HeapObject>::from_t_node_the_hole_union(CodeStubAssembler::get_pending_message(
            this as *mut CodeStubAssembler,
        ));
        CodeStubAssembler::set_pending_message(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_the_hole_union_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    this as *mut CodeAssembler,
                    InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler),
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_heap_object(previous_message),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // SetPendingMessage
        //
        // Sets the pending message to the value in the accumulator, and returns the
        // previous pending message in the accumulator.
    }
}

impl rt::Destroy for SetPendingMessageAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPendingMessageAssembler) { SetPendingMessageAssembler::destroy(this) }
}

/// Throw
///
/// Throws the exception in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowAssembler {
    pub base: InterpreterAssembler,
}

impl ThrowAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Throw
        //
        // Throws the exception in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Throw, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Throw".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3083,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let exception = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            this as *mut CodeAssembler,
            FunctionId::Throw,
            TNode::<Object>::from_t_node_context(context),
            exception,
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::abort(this as *mut InterpreterAssembler, AbortReason::UnexpectedReturnFromThrow);
        CodeAssembler::unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Throw
        //
        // Throws the exception in the accumulator.
    }
}

impl rt::Destroy for ThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowAssembler) { ThrowAssembler::destroy(this) }
}

/// ReThrow
///
/// Re-throws the exception in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReThrowAssembler {
    pub base: InterpreterAssembler,
}

impl ReThrowAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ReThrow
        //
        // Re-throws the exception in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::ReThrow, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ReThrow".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3095,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let exception = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            this as *mut CodeAssembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(context),
            exception,
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::abort(this as *mut InterpreterAssembler, AbortReason::UnexpectedReturnFromThrow);
        CodeAssembler::unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ReThrow
        //
        // Re-throws the exception in the accumulator.
    }
}

impl rt::Destroy for ReThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReThrowAssembler) { ReThrowAssembler::destroy(this) }
}

/// Abort <abort_reason>
///
/// Aborts execution (via a call to the runtime function).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortAssembler {
    pub base: InterpreterAssembler,
}

impl AbortAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Abort <abort_reason>
        //
        // Aborts execution (via a call to the runtime function).
        rt::object!(assembler = Self::construct(state, Bytecode::Abort, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Abort".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3107,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let reason = InterpreterAssembler::bytecode_operand_abort_reason(this as *mut InterpreterAssembler, 0);
        CodeAssembler::call_runtime_object_function_id::<Smi, Object>(
            this as *mut CodeAssembler,
            FunctionId::Abort,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(this as *mut CodeStubAssembler)),
            CodeStubAssembler::smi_from_uint32(this as *mut CodeStubAssembler, reason),
        );
        CodeAssembler::unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Abort <abort_reason>
        //
        // Aborts execution (via a call to the runtime function).
    }
}

impl rt::Destroy for AbortAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbortAssembler) { AbortAssembler::destroy(this) }
}

/// Return
///
/// Return the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAssembler {
    pub base: InterpreterAssembler,
}

impl ReturnAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Return
        //
        // Return the value in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::Return, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Return".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3116,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        CodeAssembler::return_(this as *mut CodeAssembler, accumulator);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Return
        //
        // Return the value in the accumulator.
    }
}

impl rt::Destroy for ReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnAssembler) { ReturnAssembler::destroy(this) }
}

/// ThrowReferenceErrorIfTdzHole <variable_name>
///
/// Throws an exception if the value in the accumulator is TdzHole.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowReferenceErrorIfTdzHoleAssembler {
    pub base: InterpreterAssembler,
}

impl ThrowReferenceErrorIfTdzHoleAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ThrowReferenceErrorIfTdzHole <variable_name>
        //
        // Throws an exception if the value in the accumulator is TdzHole.
        rt::object!(assembler = Self::construct(state, Bytecode::ThrowReferenceErrorIfTdzHole, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ThrowReferenceErrorIfTdzHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3124,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            throw_error = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(value),
                TNode::<UnionObject>::from_t_node_tdz_hole(CodeStubAssembler::tdz_hole_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1129_VALUE.p() }),
            )),
            throw_error,
            GotoHint::None,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, throw_error);
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::load_constant_pool_entry_at_operand_index(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::call_runtime_object_function_id::<Name, Object>(
            this as *mut CodeAssembler,
            FunctionId::ThrowAccessedUninitializedVariable,
            TNode::<Object>::from_t_node_context(InterpreterAssembler::get_context(this as *mut InterpreterAssembler)),
            name,
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::abort(this as *mut InterpreterAssembler, AbortReason::UnexpectedReturnFromThrow);
        CodeAssembler::unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ThrowReferenceErrorIfTdzHole <variable_name>
        //
        // Throws an exception if the value in the accumulator is TdzHole.
    }
}

impl rt::Destroy for ThrowReferenceErrorIfTdzHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowReferenceErrorIfTdzHoleAssembler) {
        ThrowReferenceErrorIfTdzHoleAssembler::destroy(this)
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

impl ThrowSuperNotCalledIfTdzHoleAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ThrowSuperNotCalledIfTdzHole
        //
        // Throws an exception if the value in the accumulator is TdzHole.
        rt::object!(assembler = Self::construct(state, Bytecode::ThrowSuperNotCalledIfTdzHole, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ThrowSuperNotCalledIfTdzHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3148,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            throw_error = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(value),
                TNode::<UnionObject>::from_t_node_tdz_hole(CodeStubAssembler::tdz_hole_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_898_VALUE.p() }),
            )),
            throw_error,
            GotoHint::None,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, throw_error);
        CodeAssembler::call_runtime::<Object>(
            this as *mut CodeAssembler,
            FunctionId::ThrowSuperNotCalled,
            TNode::<Object>::from_t_node_context(InterpreterAssembler::get_context(this as *mut InterpreterAssembler)),
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::abort(this as *mut InterpreterAssembler, AbortReason::UnexpectedReturnFromThrow);
        CodeAssembler::unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ThrowSuperNotCalledIfTdzHole
        //
        // Throws an exception if the value in the accumulator is TdzHole.
    }
}

impl rt::Destroy for ThrowSuperNotCalledIfTdzHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowSuperNotCalledIfTdzHoleAssembler) {
        ThrowSuperNotCalledIfTdzHoleAssembler::destroy(this)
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

impl ThrowSuperAlreadyCalledIfNotTdzHoleAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ThrowSuperAlreadyCalledIfNotTdzHole
        //
        // Throws SuperAlreadyCalled exception if the value in the accumulator is not
        // TdzHole.
        rt::object!(assembler = Self::construct(state, Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ThrowSuperAlreadyCalledIfNotTdzHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3171,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let value = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        rt::object!(
            throw_error = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(value),
                TNode::<UnionObject>::from_t_node_tdz_hole(CodeStubAssembler::tdz_hole_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1835_VALUE.p() }),
            )),
            throw_error,
            GotoHint::None,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, throw_error);
        CodeAssembler::call_runtime::<Object>(
            this as *mut CodeAssembler,
            FunctionId::ThrowSuperAlreadyCalledError,
            TNode::<Object>::from_t_node_context(InterpreterAssembler::get_context(this as *mut InterpreterAssembler)),
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::abort(this as *mut InterpreterAssembler, AbortReason::UnexpectedReturnFromThrow);
        CodeAssembler::unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ThrowSuperAlreadyCalledIfNotTdzHole
        //
        // Throws SuperAlreadyCalled exception if the value in the accumulator is not
        // TdzHole.
    }
}

impl rt::Destroy for ThrowSuperAlreadyCalledIfNotTdzHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowSuperAlreadyCalledIfNotTdzHoleAssembler) {
        ThrowSuperAlreadyCalledIfNotTdzHoleAssembler::destroy(this)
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

impl ThrowIfNotSuperConstructorAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ThrowIfNotSuperConstructor <constructor>
        //
        // Throws an exception if the value in |constructor| is not in fact a
        // constructor.
        rt::object!(assembler = Self::construct(state, Bytecode::ThrowIfNotSuperConstructor, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ThrowIfNotSuperConstructor".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3194,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let constructor =
            cast!(this, InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0));
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            is_not_constructor =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        let constructor_map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, constructor);
        CodeAssembler::goto_if_not(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_constructor_map(
                this as *mut CodeStubAssembler,
                constructor_map,
            )),
            is_not_constructor,
            GotoHint::None,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, is_not_constructor);
        let function = InterpreterAssembler::load_function_closure(this as *mut InterpreterAssembler);
        CodeAssembler::call_runtime_function_id::<HeapObject, JSFunction, Object>(
            this as *mut CodeAssembler,
            FunctionId::ThrowNotSuperConstructor,
            TNode::<Object>::from_t_node_context(context),
            constructor,
            function,
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::abort(this as *mut InterpreterAssembler, AbortReason::UnexpectedReturnFromThrow);
        CodeAssembler::unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ThrowIfNotSuperConstructor <constructor>
        //
        // Throws an exception if the value in |constructor| is not in fact a
        // constructor.
    }
}

impl rt::Destroy for ThrowIfNotSuperConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowIfNotSuperConstructorAssembler) {
        ThrowIfNotSuperConstructorAssembler::destroy(this)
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

impl FindNonDefaultConstructorOrConstructAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // find_non_default_constructor_or_construct <this_function> <new_target> <output>
        //
        // Walks the prototype chain from <this_function>'s super ctor until we see a
        // non-default ctor. If the walk ends at a default base ctor, creates an
        // instance and stores it in <output[1]> and stores true into output[0].
        // Otherwise, stores the first non-default ctor into <output[1]> and false into
        // <output[0]>.
        rt::object!(assembler = Self::construct(state, Bytecode::FindNonDefaultConstructorOrConstruct, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"FindNonDefaultConstructorOrConstruct".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3221,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            constructor = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        rt::object!(
            found_default_base_ctor = CodeAssemblerLabel::construct_with_merged_variable(
                this as *mut CodeAssembler,
                constructor as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            found_something_else = CodeAssemblerLabel::construct_with_merged_variable(
                this as *mut CodeAssembler,
                constructor as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let this_function =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::find_non_default_constructor(
            this as *mut CodeStubAssembler,
            this_function,
            constructor,
            found_default_base_ctor,
            found_something_else,
        );
        bind!(this, found_default_base_ctor);
        // Create an object directly, without calling the default base ctor.
        let new_target = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 1);
        let instance = CodeAssembler::call_builtin::<Object, Object, Object>(
            this as *mut CodeAssembler,
            builtin::FastNewObject,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(constructor),
            new_target,
        );
        InterpreterAssembler::store_register_pair_at_operand_index(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
            instance,
            2,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, found_something_else);
        // Not a base ctor (or bailed out).
        InterpreterAssembler::store_register_pair_at_operand_index(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
            TypedCodeAssemblerVariable::<Object>::value(constructor),
            2,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
        FindNonDefaultConstructorOrConstructAssembler::destroy(this)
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

impl DebuggerAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Debugger
        //
        // Call runtime to handle debugger statement.
        rt::object!(assembler = Self::construct(state, Bytecode::Debugger, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Debugger".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3254,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let result = CodeAssembler::call_runtime::<Object>(
            this as *mut CodeAssembler,
            FunctionId::HandleDebuggerStatement,
            TNode::<Object>::from_t_node_context(context),
        );
        InterpreterAssembler::clobber_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Debugger
        //
        // Call runtime to handle debugger statement.
    }
}

impl rt::Destroy for DebuggerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebuggerAssembler) { DebuggerAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak0Assembler {
    pub base: InterpreterAssembler,
}

impl DebugBreak0Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak0, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DebugBreak0".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::call_runtime_object_function_id_2::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            FunctionId::DebugBreakOnBytecode,
            TNode::<Object>::from_t_node_context(context),
            accumulator,
        );
        let return_value = CodeAssembler::projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            CodeAssembler::projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::dispatch_to_bytecode_with_optional_star_lookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::from_t_node_int_ptr_t(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak1Assembler {
    pub base: InterpreterAssembler,
}

impl DebugBreak1Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak1, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DebugBreak1".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::call_runtime_object_function_id_2::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            FunctionId::DebugBreakOnBytecode,
            TNode::<Object>::from_t_node_context(context),
            accumulator,
        );
        let return_value = CodeAssembler::projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            CodeAssembler::projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::dispatch_to_bytecode_with_optional_star_lookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::from_t_node_int_ptr_t(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak2Assembler {
    pub base: InterpreterAssembler,
}

impl DebugBreak2Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak2, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DebugBreak2".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::call_runtime_object_function_id_2::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            FunctionId::DebugBreakOnBytecode,
            TNode::<Object>::from_t_node_context(context),
            accumulator,
        );
        let return_value = CodeAssembler::projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            CodeAssembler::projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::dispatch_to_bytecode_with_optional_star_lookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::from_t_node_int_ptr_t(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak3Assembler {
    pub base: InterpreterAssembler,
}

impl DebugBreak3Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak3, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DebugBreak3".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::call_runtime_object_function_id_2::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            FunctionId::DebugBreakOnBytecode,
            TNode::<Object>::from_t_node_context(context),
            accumulator,
        );
        let return_value = CodeAssembler::projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            CodeAssembler::projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::dispatch_to_bytecode_with_optional_star_lookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::from_t_node_int_ptr_t(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak4Assembler {
    pub base: InterpreterAssembler,
}

impl DebugBreak4Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak4, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DebugBreak4".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::call_runtime_object_function_id_2::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            FunctionId::DebugBreakOnBytecode,
            TNode::<Object>::from_t_node_context(context),
            accumulator,
        );
        let return_value = CodeAssembler::projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            CodeAssembler::projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::dispatch_to_bytecode_with_optional_star_lookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::from_t_node_int_ptr_t(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak5Assembler {
    pub base: InterpreterAssembler,
}

impl DebugBreak5Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak5, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DebugBreak5".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::call_runtime_object_function_id_2::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            FunctionId::DebugBreakOnBytecode,
            TNode::<Object>::from_t_node_context(context),
            accumulator,
        );
        let return_value = CodeAssembler::projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            CodeAssembler::projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::dispatch_to_bytecode_with_optional_star_lookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::from_t_node_int_ptr_t(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak6Assembler {
    pub base: InterpreterAssembler,
}

impl DebugBreak6Assembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreak6, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DebugBreak6".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::call_runtime_object_function_id_2::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            FunctionId::DebugBreakOnBytecode,
            TNode::<Object>::from_t_node_context(context),
            accumulator,
        );
        let return_value = CodeAssembler::projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            CodeAssembler::projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::dispatch_to_bytecode_with_optional_star_lookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::from_t_node_int_ptr_t(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreakExtraWideAssembler {
    pub base: InterpreterAssembler,
}

impl DebugBreakExtraWideAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreakExtraWide, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DebugBreakExtraWide".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::call_runtime_object_function_id_2::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            FunctionId::DebugBreakOnBytecode,
            TNode::<Object>::from_t_node_context(context),
            accumulator,
        );
        let return_value = CodeAssembler::projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            CodeAssembler::projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::dispatch_to_bytecode_with_optional_star_lookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::from_t_node_int_ptr_t(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreakWideAssembler {
    pub base: InterpreterAssembler,
}

impl DebugBreakWideAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::object!(assembler = Self::construct(state, Bytecode::DebugBreakWide, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DebugBreakWide".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::call_runtime_object_function_id_2::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            FunctionId::DebugBreakOnBytecode,
            TNode::<Object>::from_t_node_context(context),
            accumulator,
        );
        let return_value = CodeAssembler::projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            CodeAssembler::projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::dispatch_to_bytecode_with_optional_star_lookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::from_t_node_int_ptr_t(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }
}

impl DebugBreak0Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
    }
}

impl DebugBreak1Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
    }
}

impl DebugBreak2Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
    }
}

impl DebugBreak3Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
    }
}

impl DebugBreak4Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
    }
}

impl DebugBreak5Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
    }
}

impl DebugBreak6Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
    }
}

impl DebugBreakExtraWideAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
    }
}

impl DebugBreakWideAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
    }
}

impl rt::Destroy for DebugBreak0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak0Assembler) { DebugBreak0Assembler::destroy(this) }
}

impl rt::Destroy for DebugBreak1Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak1Assembler) { DebugBreak1Assembler::destroy(this) }
}

impl rt::Destroy for DebugBreak2Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak2Assembler) { DebugBreak2Assembler::destroy(this) }
}

impl rt::Destroy for DebugBreak3Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak3Assembler) { DebugBreak3Assembler::destroy(this) }
}

impl rt::Destroy for DebugBreak4Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak4Assembler) { DebugBreak4Assembler::destroy(this) }
}

impl rt::Destroy for DebugBreak5Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak5Assembler) { DebugBreak5Assembler::destroy(this) }
}

impl rt::Destroy for DebugBreak6Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak6Assembler) { DebugBreak6Assembler::destroy(this) }
}

impl rt::Destroy for DebugBreakExtraWideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreakExtraWideAssembler) { DebugBreakExtraWideAssembler::destroy(this) }
}

impl rt::Destroy for DebugBreakWideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreakWideAssembler) { DebugBreakWideAssembler::destroy(this) }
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

impl IncBlockCounterAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // inc_block_counter <slot>
        //
        // Increment the execution count for the given slot. Used for block code
        // coverage.
        rt::object!(assembler = Self::construct(state, Bytecode::IncBlockCounter, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"IncBlockCounter".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3283,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let closure = InterpreterAssembler::load_function_closure(this as *mut InterpreterAssembler);
        let coverage_array_slot =
            InterpreterAssembler::bytecode_operand_coverage_slot_smi(this as *mut InterpreterAssembler, 0);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        CodeAssembler::call_builtin::<JSFunction, Smi, Object>(
            this as *mut CodeAssembler,
            builtin::IncBlockCounter,
            TNode::<Object>::from_t_node_context(context),
            closure,
            coverage_array_slot,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // inc_block_counter <slot>
        //
        // Increment the execution count for the given slot. Used for block code
        // coverage.
    }
}

impl rt::Destroy for IncBlockCounterAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncBlockCounterAssembler) { IncBlockCounterAssembler::destroy(this) }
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

impl ForInEnumerateAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // for_in_enumerate <receiver>
        //
        // Enumerates the enumerable keys of the |receiver| and either returns the
        // map of the |receiver| if it has a usable enum cache or a fixed array
        // with the keys to enumerate in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::ForInEnumerate, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ForInEnumerate".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3298,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let receiver =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        rt::object!(
            if_empty = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_runtime = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        let receiver_map =
            CodeStubAssembler::check_enum_cache(this as *mut CodeStubAssembler, receiver, if_empty, if_runtime);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_map(receiver_map),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, if_empty);
        let result = TNode::<FixedArray>::from_t_node_read_only(CodeStubAssembler::empty_fixed_array_constant(
            this as *mut CodeStubAssembler,
        ));
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_fixed_array(result),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, if_runtime);
        let result = CodeAssembler::call_runtime_object_function_id::<JSReceiver, Object>(
            this as *mut CodeAssembler,
            FunctionId::ForInEnumerate,
            TNode::<Object>::from_t_node_context(context),
            receiver,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // for_in_enumerate <receiver>
        //
        // Enumerates the enumerable keys of the |receiver| and either returns the
        // map of the |receiver| if it has a usable enum cache or a fixed array
        // with the keys to enumerate in the accumulator.
    }
}

impl rt::Destroy for ForInEnumerateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInEnumerateAssembler) { ForInEnumerateAssembler::destroy(this) }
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

impl ForInPrepareAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ForInPrepare <cache_info_triple>
        //
        // Returns state for for..in loop execution based on the enumerator in
        // the accumulator register, which is the result of calling for_in_enumerate
        // on a JSReceiver object.
        // The result is output in registers |cache_info_triple| to
        // |cache_info_triple + 2|, with the registers holding cache_type, cache_array,
        // and cache_length respectively.
        rt::object!(assembler = Self::construct(state, Bytecode::ForInPrepare, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ForInPrepare".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3331,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        // The {enumerator} is either a Map, a FixedArray, or a ForInEnumeratorHolder.
        let enumerator = cast!(this, InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler));
        let vector_index = InterpreterAssembler::bytecode_operand_feedback_slot(this as *mut InterpreterAssembler, 1);
        let maybe_feedback_vector = InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler);
        let cache_type = enumerator; // Just to clarify the rename.
        let mut cache_array = TNodeFixedArrayForInEnumeratorHolder::new();
        let mut cache_length = TNode::<Smi>::new();
        CodeStubAssembler::for_in_prepare(
            this as *mut CodeStubAssembler,
            enumerator,
            vector_index,
            TNode::<HeapObject>::from_t_node_feedback_vector_union(maybe_feedback_vector),
            &raw mut cache_array,
            &raw mut cache_length,
            UpdateFeedbackMode::OptionalFeedback,
        );
        InterpreterAssembler::clobber_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 0)),
        );
        InterpreterAssembler::store_register_triple_at_operand_index(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_heap_object(cache_type),
            TNode::<Object>::from_t_node_fixed_array_union_object(cache_array),
            TNode::<Object>::from_t_node_smi(cache_length),
            0,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
    unsafe fn destroy(this: *mut ForInPrepareAssembler) { ForInPrepareAssembler::destroy(this) }
}

/// ForInNext <receiver> <index> <cache_info_pair>
///
/// Returns the next enumerable property in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInNextAssembler {
    pub base: InterpreterAssembler,
}

impl ForInNextAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ForInNext <receiver> <index> <cache_info_pair>
        //
        // Returns the next enumerable property in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::ForInNext, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ForInNext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3353,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let receiver = <CodeAssemblerCheckedNode<Object, true>>::to_js_any_not_smi_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ),
        );
        let index =
            cast_3!(this, InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 1));
        let mut cache_type = TNode::<Object>::new();
        let mut cache_array = TNode::<Object>::new();
        let mut t = InterpreterAssembler::load_register_pair_at_operand_index(this as *mut InterpreterAssembler, 2);
        TupleObjectTNodeRefObject::assign_pair(
            &mut tie::<*mut TNode<Object>, *mut TNode<Object>>(&raw mut cache_type, &raw mut cache_array),
            &raw mut t,
        );
        let vector_index = InterpreterAssembler::bytecode_operand_feedback_slot(this as *mut InterpreterAssembler, 3);
        let maybe_feedback_vector = InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler);
        // Check if the expected map still matches that of the {receiver}. If so,
        // {cache_array} is the enum cache keys FixedArray.
        rt::object!(
            if_fast_enum_cache =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_fast_enum_cache =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let receiver_map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_any_not_smi(receiver),
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_map(receiver_map),
                TNode::<UnionObject>::from_t_node_object(cache_type),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1033_VALUE.p() }),
            )),
            if_fast_enum_cache,
            if_not_fast_enum_cache,
            BranchHint::None,
        );
        bind!(this, if_fast_enum_cache);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            CodeStubAssembler::load_fixed_array_element_t_node::<Smi>(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    this as *mut CodeAssembler,
                    cache_array,
                    rt::EMPTY.as_ptr(),
                )),
                index,
                0,
                CheckBounds::Always,
            ),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        bind!(this, if_not_fast_enum_cache);
        {
            rt::object!(
                TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
                var_key = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
                >(this as *mut CodeAssembler)
            );
            rt::object!(
                if_holder =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_fixed_array =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_slow = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
            );
            let instance_type =
                CodeStubAssembler::load_instance_type(this as *mut CodeStubAssembler, cast!(this, cache_array));
            CodeAssembler::branch_integral_t(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                    instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32,
                )),
                if_holder,
                if_fixed_array,
                BranchHint::None,
            );
            bind!(this, if_holder);
            {
                let holder = <CodeAssemblerCheckedNode<Object, true>>::to_for_in_enumerator_holder_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        this as *mut CodeAssembler,
                        cache_array,
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let elements_length = CodeStubAssembler::load_object_field_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_for_in_enumerator_holder(holder),
                    ObjectTraitsForInEnumeratorHolder::ELEMENTS_LENGTH_OFFSET,
                );
                rt::object!(
                    if_elements =
                        CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
                );
                rt::object!(
                    if_named =
                        CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
                );
                rt::object!(
                    check_validity =
                        CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
                );
                CodeAssembler::branch_integral_t(
                    this as *mut CodeAssembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_less_than(
                        this as *mut CodeStubAssembler,
                        index,
                        elements_length,
                    )),
                    if_elements,
                    if_named,
                    BranchHint::None,
                );
                bind!(this, if_elements);
                TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
                    var_key,
                    TNode::<UnionHeapNumberBigInt>::from_t_node_string(CodeStubAssembler::number_to_string(
                        this as *mut CodeStubAssembler,
                        TNodeNumber::from_t_node_smi(index),
                    )),
                );
                CodeAssembler::goto(this as *mut CodeAssembler, check_validity);
                bind!(this, if_named);
                let named_keys = CodeStubAssembler::load_object_field_fixed_array(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_for_in_enumerator_holder(holder),
                    ObjectTraitsForInEnumeratorHolder::NAMED_KEYS_OFFSET,
                );
                let named_index = CodeStubAssembler::smi_sub(this as *mut CodeStubAssembler, index, elements_length);
                TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
                    var_key,
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            this as *mut CodeAssembler,
                            CodeStubAssembler::load_fixed_array_element_t_node::<Smi>(
                                this as *mut CodeStubAssembler,
                                named_keys,
                                named_index,
                                0,
                                CheckBounds::Always,
                            ),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                CodeAssembler::goto(this as *mut CodeAssembler, check_validity);
                bind!(this, check_validity);
                {
                    rt::object!(
                        if_holder_valid = CodeAssemblerLabel::construct(
                            this as *mut CodeAssembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    CodeAssembler::branch_integral_t(
                        this as *mut CodeAssembler,
                        TNode::<IntegralT>::from_t_node(CodeStubAssembler::check_holder_validity(
                            this as *mut CodeStubAssembler,
                            TNode::<HeapObject>::from_t_node_js_any_not_smi(receiver),
                            holder,
                        )),
                        if_holder_valid,
                        if_slow,
                        BranchHint::None,
                    );
                    bind!(this, if_holder_valid);
                    // Record feedback in case the FeedbackVector was lazily allocated
                    // inside the loop (after ForInPrepare). This avoids a deopt on OSR
                    // or subsequent optimization, because Maglev assumes
                    // kEnumCacheKeys/kEnumCacheKeysAndIndices when feedback is missing
                    // (kNone). UpdateFeedback only writes to the slot if the feedback
                    // value actually changes.
                    CodeStubAssembler::update_feedback_heap_object(
                        this as *mut CodeStubAssembler,
                        CodeAssembler::smi_constant_for_in_feedback(
                            this as *mut CodeAssembler,
                            ForInFeedback::EnumeratorHolder,
                        ),
                        TNode::<HeapObject>::from_t_node_feedback_vector_union(maybe_feedback_vector),
                        vector_index,
                        UpdateFeedbackMode::OptionalFeedback,
                    );
                    InterpreterAssembler::set_accumulator(
                        this as *mut InterpreterAssembler,
                        TNode::<Object>::from_t_node_js_any(
                            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(var_key),
                        ),
                    );
                    InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
                }
            }
            bind!(this, if_fixed_array);
            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
                var_key,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    this as *mut CodeAssembler,
                    CodeStubAssembler::load_fixed_array_element_t_node::<Smi>(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<Object, true>>::to_fixed_array_t_node(
                            &mut CodeAssembler::cast_t_node::<Object>(
                                this as *mut CodeAssembler,
                                cache_array,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        index,
                        0,
                        CheckBounds::Always,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::goto(this as *mut CodeAssembler, if_slow);
            bind!(this, if_slow);
            let result = TNode::<Object>::from_t_node_js_any(TorqueGeneratedExportedMacrosAssembler::ForInNextSlow(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                InterpreterAssembler::get_context(this as *mut InterpreterAssembler),
                vector_index,
                TNode::<UnionBooleanString>::from_t_node_js_any_not_smi(receiver),
                TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(var_key),
                cache_type,
                maybe_feedback_vector,
                UpdateFeedbackMode::OptionalFeedback,
            ));
            InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, result);
            InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ForInNext <receiver> <index> <cache_info_pair>
        //
        // Returns the next enumerable property in the accumulator.
    }
}

impl rt::Destroy for ForInNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInNextAssembler) { ForInNextAssembler::destroy(this) }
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

impl ForInStepAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // for_in_step <index>
        //
        // Increments the loop counter in register |index| and stores the result
        // back into the same register.
        rt::object!(assembler = Self::construct(state, Bytecode::ForInStep, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ForInStep".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3454,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let index =
            cast_3!(this, InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0));
        let one = CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 1);
        let result = CodeStubAssembler::smi_add(this as *mut CodeStubAssembler, index, one);
        InterpreterAssembler::store_register_at_operand_index(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_smi(result),
            0,
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // for_in_step <index>
        //
        // Increments the loop counter in register |index| and stores the result
        // back into the same register.
    }
}

impl rt::Destroy for ForInStepAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInStepAssembler) { ForInStepAssembler::destroy(this) }
}

/// for_of_next <object> <next> <value_done> <call_slot>
///
/// Get the next value of the iterable, or TheHole if done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextAssembler {
    pub base: InterpreterAssembler,
}

impl ForOfNextAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // for_of_next <object> <next> <value_done> <call_slot>
        //
        // Get the next value of the iterable, or TheHole if done.
        rt::object!(assembler = Self::construct(state, Bytecode::ForOfNext, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ForOfNext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3465,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let object = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let next = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let feedback_vector = InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler);
        let call_slot = InterpreterAssembler::bytecode_operand_feedback_slot(this as *mut InterpreterAssembler, 2);
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_smi_union_smi_union_t_node(CodeStubAssembler::for_of_next_helper(
                this as *mut CodeStubAssembler,
                context,
                object,
                next,
                feedback_vector,
                call_slot,
            )),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // for_of_next <object> <next> <value_done> <call_slot>
        //
        // Get the next value of the iterable, or TheHole if done.
    }
}

impl rt::Destroy for ForOfNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextAssembler) { ForOfNextAssembler::destroy(this) }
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

impl GetIteratorAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // GetIterator <object>
        //
        // Retrieves the object[Symbol.iterator] method, calls it and stores
        // the result in the accumulator. If the result is not JSReceiver,
        // throw SymbolIteratorInvalid runtime exception.
        rt::object!(assembler = Self::construct(state, Bytecode::GetIterator, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GetIterator".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3483,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let receiver = InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(
            InterpreterAssembler::load_feedback_vector(this as *mut InterpreterAssembler),
        );
        let load_slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 1);
        let call_slot =
            InterpreterAssembler::bytecode_operand_feedback_slot_tagged_index(this as *mut InterpreterAssembler, 2);
        let iterator = CodeAssembler::call_builtin_t_node_builtin::<Object, TaggedIndex, TaggedIndex, HeapObject, Object>(
            this as *mut CodeAssembler,
            builtin::GetIteratorWithFeedback,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            load_slot,
            call_slot,
            feedback_vector,
        );
        InterpreterAssembler::set_accumulator(this as *mut InterpreterAssembler, iterator);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // GetIterator <object>
        //
        // Retrieves the object[Symbol.iterator] method, calls it and stores
        // the result in the accumulator. If the result is not JSReceiver,
        // throw SymbolIteratorInvalid runtime exception.
    }
}

impl rt::Destroy for GetIteratorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetIteratorAssembler) { GetIteratorAssembler::destroy(this) }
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

impl ArrayDestructureAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // array_destructure <reglist> <regcount>
        //
        // Destructures the object in the accumulator into registers starting at
        // <reglist>.
        rt::object!(assembler = Self::construct(state, Bytecode::ArrayDestructure, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayDestructure".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3501,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let receiver = InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let outputs = InterpreterAssembler::get_register_list_at_operand_index(this as *mut InterpreterAssembler, 0);
        CodeAssembler::call_builtin_t_node_object::<Object, Word32T, IntPtrT, Object>(
            this as *mut CodeAssembler,
            builtin::ArrayDestructure,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            outputs.reg_count(),
            outputs.base_reg_location(),
        );
        InterpreterAssembler::clobber_accumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // array_destructure <reglist> <regcount>
        //
        // Destructures the object in the accumulator into registers starting at
        // <reglist>.
    }
}

impl rt::Destroy for ArrayDestructureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayDestructureAssembler) { ArrayDestructureAssembler::destroy(this) }
}

/// Wide
///
/// Prefix bytecode indicating next bytecode has wide (16-bit) operands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WideAssembler {
    pub base: InterpreterAssembler,
}

impl WideAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Wide
        //
        // Prefix bytecode indicating next bytecode has wide (16-bit) operands.
        rt::object!(assembler = Self::construct(state, Bytecode::Wide, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Wide".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3515,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterAssembler::dispatch_wide(this as *mut InterpreterAssembler, operand_scale::DOUBLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Wide
        //
        // Prefix bytecode indicating next bytecode has wide (16-bit) operands.
    }
}

impl rt::Destroy for WideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WideAssembler) { WideAssembler::destroy(this) }
}

/// ExtraWide
///
/// Prefix bytecode indicating next bytecode has extra-wide (32-bit) operands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtraWideAssembler {
    pub base: InterpreterAssembler,
}

impl ExtraWideAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ExtraWide
        //
        // Prefix bytecode indicating next bytecode has extra-wide (32-bit) operands.
        rt::object!(assembler = Self::construct(state, Bytecode::ExtraWide, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ExtraWide".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3522,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        InterpreterAssembler::dispatch_wide(this as *mut InterpreterAssembler, operand_scale::QUADRUPLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ExtraWide
        //
        // Prefix bytecode indicating next bytecode has extra-wide (32-bit) operands.
    }
}

impl rt::Destroy for ExtraWideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExtraWideAssembler) { ExtraWideAssembler::destroy(this) }
}

/// Illegal
///
/// An invalid bytecode aborting execution if dispatched.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IllegalAssembler {
    pub base: InterpreterAssembler,
}

impl IllegalAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Illegal
        //
        // An invalid bytecode aborting execution if dispatched.
        rt::object!(assembler = Self::construct(state, Bytecode::Illegal, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Illegal".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3529,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        CodeStubAssembler::abort_with_sandbox_violation(this as *mut CodeStubAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Illegal
        //
        // An invalid bytecode aborting execution if dispatched.
    }
}

impl rt::Destroy for IllegalAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IllegalAssembler) { IllegalAssembler::destroy(this) }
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

impl SuspendGeneratorAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // suspend_generator <generator> <first input register> <register count>
        // <suspend_id>
        //
        // Stores the parameters and the register file in the generator. Also stores
        // the current context, |suspend_id|, and the current bytecode offset
        // (for debugging purposes) into the generator. Then, returns the value
        // in the accumulator.
        rt::object!(assembler = Self::construct(state, Bytecode::SuspendGenerator, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SuspendGenerator".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3538,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let generator =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_generator_object_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let array =
            <CodeAssemblerCheckedNode<Object, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_generator_object(generator),
                    offset_of!(JSGeneratorObject, parameters_and_registers) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::get_context(this as *mut InterpreterAssembler);
        let registers = InterpreterAssembler::get_register_list_at_operand_index(this as *mut InterpreterAssembler, 1);
        let suspend_id = InterpreterAssembler::bytecode_operand_u_imm_smi(this as *mut InterpreterAssembler, 3);
        InterpreterAssembler::export_parameters_and_register_file(
            this as *mut InterpreterAssembler,
            array,
            &raw const registers,
        );
        CodeStubAssembler::store_object_field_object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, context) as i32,
            TNode::<Object>::from_t_node_context(context),
        );
        CodeStubAssembler::store_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, continuation) as i32,
            suspend_id,
        );
        // Store the bytecode offset in the [input_or_debug_pos] field, to be used by
        // the inspector.
        let offset = CodeStubAssembler::smi_tag(
            this as *mut CodeStubAssembler,
            InterpreterAssembler::bytecode_offset(this as *mut InterpreterAssembler),
        );
        CodeStubAssembler::store_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, input_or_debug_pos) as i32,
            offset,
        );
        CodeAssembler::return_(
            this as *mut CodeAssembler,
            InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
    unsafe fn destroy(this: *mut SuspendGeneratorAssembler) { SuspendGeneratorAssembler::destroy(this) }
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

impl SwitchOnGeneratorStateAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // switch_on_generator_state <generator> <table_start> <table_length>
        //
        // If |generator| is undefined, falls through. Otherwise, loads the
        // generator's state (overwriting it with GENERATOR_EXECUTING), sets the context
        // to the generator's resume context, and performs state dispatch on the
        // generator's state by looking up the generator state in a jump table in the
        // constant pool, starting at |table_start|, and of length |table_length|.
        rt::object!(assembler = Self::construct(state, Bytecode::SwitchOnGeneratorState, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SwitchOnGeneratorState".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3567,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let maybe_generator =
            InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0);
        rt::object!(
            fallthrough =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(maybe_generator),
                TNode::<UnionObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_630_VALUE.p() }),
            )),
            fallthrough,
            GotoHint::None,
        );
        let generator =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_generator_object_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                this as *mut CodeAssembler,
                maybe_generator,
                rt::EMPTY.as_ptr(),
            ));
        let state = cast_3!(
            this,
            CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_generator_object(generator),
                offset_of!(JSGeneratorObject, continuation) as i32
            )
        );
        let new_state =
            CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, JSGeneratorObject::GENERATOR_EXECUTING);
        CodeStubAssembler::store_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, continuation) as i32,
            new_state,
        );
        let context =
            <CodeAssemblerCheckedNode<Object, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_generator_object(generator),
                    offset_of!(JSGeneratorObject, context) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        InterpreterAssembler::set_context(this as *mut InterpreterAssembler, context);
        let table_start =
            InterpreterAssembler::bytecode_operand_constant_pool_index(this as *mut InterpreterAssembler, 1);
        let table_length = InterpreterAssembler::bytecode_operand_u_imm_word(this as *mut InterpreterAssembler, 2);
        // The state must be a Smi.
        let case_value = CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, state);
        // When the sandbox is enabled, the generator state must be assumed to be
        // untrusted as it is located inside the sandbox, so validate it here.
        CodeStubAssembler::fast_check(
            this as *mut CodeStubAssembler,
            CodeAssembler::uint_ptr_less_than(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(case_value),
                TNode::<WordT>::from_t_node_uint_ptr_t(table_length),
            ),
        );
        let entry = CodeAssembler::int_ptr_add_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(table_start),
            TNode::<WordT>::from_t_node_int_ptr_t(case_value),
        );
        let constant_entry = InterpreterAssembler::load_constant_pool_entry(this as *mut InterpreterAssembler, entry);
        CodeStubAssembler::fast_check(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(constant_entry),
            ),
        );
        let relative_jump = CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, cast_3!(this, constant_entry));
        InterpreterAssembler::jump(this as *mut InterpreterAssembler, relative_jump);
        bind!(this, fallthrough);
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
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
    unsafe fn destroy(this: *mut SwitchOnGeneratorStateAssembler) { SwitchOnGeneratorStateAssembler::destroy(this) }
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

impl ResumeGeneratorAssembler {
    pub unsafe fn generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // resume_generator <generator> <first output register> <register count>
        //
        // Imports the register file stored in the generator and marks the generator
        // state as executing.
        rt::object!(assembler = Self::construct(state, Bytecode::ResumeGenerator, scale));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ResumeGenerator".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3611,
        );
        Self::generate_impl(assembler);
    }

    pub unsafe fn generate_impl(this: *mut Self) {
        let generator =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_generator_object_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                this as *mut CodeAssembler,
                InterpreterAssembler::load_register_at_operand_index(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let registers = InterpreterAssembler::get_register_list_at_operand_index(this as *mut InterpreterAssembler, 1);
        InterpreterAssembler::import_register_file(
            this as *mut InterpreterAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_generator_object(generator),
                    offset_of!(JSGeneratorObject, parameters_and_registers) as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
            &raw const registers,
        );
        // Return the generator's input_or_debug_pos in the accumulator.
        InterpreterAssembler::set_accumulator(
            this as *mut InterpreterAssembler,
            CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_generator_object(generator),
                offset_of!(JSGeneratorObject, input_or_debug_pos) as i32,
            ),
        );
        InterpreterAssembler::dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssembler::destroy(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::construct(this as *mut InterpreterAssembler, state, bytecode, scale);
        // resume_generator <generator> <first output register> <register count>
        //
        // Imports the register file stored in the generator and marks the generator
        // state as executing.
    }
}

impl rt::Destroy for ResumeGeneratorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResumeGeneratorAssembler) { ResumeGeneratorAssembler::destroy(this) }
}

pub unsafe fn generate_bytecode_handler_tsa(
    data: *mut PipelineData,
    isolate: *mut Isolate,
    graph: *mut Graph,
    zone: *mut Zone,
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
    state: *mut CodeAssemblerState,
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
