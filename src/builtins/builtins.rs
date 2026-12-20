// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-inl.h, src/builtins/builtins.cc, src/builtins/builtins.h

use crate::imports::stdout;
use crate::lib::string::basic_string;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::{check, check_eq, unreachable};
use crate::src::common::globals::{
    ArgvMode, ConvertReceiverMode, InterpreterPushArgsMode, OrdinaryToPrimitiveHint, SaveFPRegsMode, ToPrimitiveHint,
    TypeofMode, js_parameter_count, kDontAdaptArgumentsSentinel,
};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::interpreter::bytecodes::Bytecodes;
#[cfg(feature = "v8")]
use crate::builtin_definitions::builtin;
#[cfg(feature = "v8")]
use crate::src::base::bounds::is_in_range;
#[cfg(feature = "v8")]
use crate::src::builtins::data_view_ops::{DataViewOp, to_string};
#[cfg(feature = "v8")]
use crate::src::codegen::callable::Callable;
#[cfg(feature = "v8")]
use crate::src::codegen::code_desc::CodeDesc;
#[cfg(feature = "v8")]
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, InterpreterDispatchDescriptor, JSTrampolineDescriptor,
};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::execution::isolate_data::IsolateData;
#[cfg(feature = "v8")]
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
#[cfg(feature = "v8")]
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
#[cfg(feature = "v8")]
use crate::src::handles::handles::HandleScope;
#[cfg(feature = "v8")]
use crate::src::heap::factory::CodeBuilder;
#[cfg(feature = "v8")]
use crate::src::logging::code_events::{CodeTag, Logger};
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
#[cfg(feature = "v8")]
use crate::src::objects::casting::{cast, trusted_cast};
#[cfg(feature = "v8")]
use crate::src::objects::code::Code;
#[cfg(feature = "v8")]
use crate::src::objects::code_kind::CodeKind;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::js_function::JSFunction;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::JSObject;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::slots::FullObjectSlot;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedObject};
#[cfg(feature = "v8")]
use crate::src::objects::type_hints::StringAddFlags;
#[cfg(feature = "v8")]
use crate::src::sandbox::code_entrypoint_tag::{BYTECODE_HANDLER_ENTRYPOINT_TAG, CodeEntrypointTag, JS_ENTRYPOINT_TAG};
#[cfg(feature = "v8")]
use crate::src::sandbox::code_sandboxing_mode::CodeSandboxingMode;
#[cfg(feature = "v8")]
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData, OffHeapInstructionStream};
#[cfg(feature = "v8")]
use crate::src::utils::utils::{BytecodeOffset, print_f_io_file};

/// For cpp2rt, which moves the functions of builtins into these: `Generate_X` is
/// `Generate::X`, and `Builtin_X` is `CppBuiltin::X`. A list in Rust can put a
/// path in front of a name, but it can't add to the name.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Generate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppBuiltin {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
pub type Builtin = i32;

pub type TieringBuiltin = i32;
pub mod tiering_builtin {
    pub const START_MAGLEV_OPTIMIZE_JOB: i32 = 107;
    pub const OPTIMIZE_MAGLEV_EAGER: i32 = 108;
    pub const START_TURBOFAN_OPTIMIZE_JOB: i32 = 109;
    pub const OPTIMIZE_TURBOFAN_EAGER: i32 = 110;
    pub const FUNCTION_LOG_NEXT_EXECUTION: i32 = 111;
    pub const MARK_REOPTIMIZE_LAZY_DEOPTIMIZED: i32 = 112;
    pub const MARK_LAZY_DEOPTIMIZED: i32 = 113;
    pub const MARK_FLUSHED: i32 = 114;
}

pub trait Lt: Sized {
    unsafe fn lt(a: Self, b: Self) -> bool;
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn lt(a: Builtin, b: Builtin) -> bool { a < b }

#[cfg(feature = "v8")]
impl Lt for Builtin {
    #[inline(always)]
    unsafe fn lt(a: Self, b: Self) -> bool { lt(a, b) }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn inc(builtin: *mut Builtin) -> Builtin {
    *builtin = (*builtin).wrapping_add(1);
    *builtin
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtins {
    pub isolate: *mut Isolate,
    pub initialized: bool,
    /// Stores the offset of exception handler entry point (the handler_entry
    /// label) in js_entry and its variants. It's used to generate the handler table
    /// during codegen (mksnapshot-only).
    pub js_entry_handler_offset: i32,
    /// Do the same for the JSPI prompt, which catches uncaught exceptions and
    /// rejects the corresponding promise.
    pub jspi_prompt_handler_offset: i32,
}

/// The different builtin kinds are documented in builtins-definitions.h.
#[cfg(feature = "v8")]
pub type Builtins_Kind = u32;
#[cfg(feature = "v8")]
impl Builtins {
    pub const CPP: Builtins_Kind = 0;
    pub const TFJ_TSA: Builtins_Kind = 1;
    pub const TFJ: Builtins_Kind = 2;
    pub const TFC_TSA: Builtins_Kind = 3;
    pub const TFC: Builtins_Kind = 4;
    pub const TFS: Builtins_Kind = 5;
    pub const TFH: Builtins_Kind = 6;
    pub const BCH_TSA: Builtins_Kind = 7;
    pub const BCH: Builtins_Kind = 8;
    pub const ASM: Builtins_Kind = 9;
}

/// Public for ia32-specific helper.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ForwardWhichFrame {
    CurrentFrame,
    ParentFrame,
}

/// Flags describing properties of a builtin with JS calling convention.
/// Builtins with non-JS linkage have DisabledNonJSBuiltin flags.
///
/// This machinery is used by V8 Sandbox to ensure that builtins that belong
/// to disabled features can't be made callable (i.e. can't be installed
/// into a JSFunction).
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSBuiltinStateFlag {
    None = 0,
    /// Builtin is allowed to be installed as Code object into a JSFunction:
    ///  - it has a JS calling convention,
    ///  - it's an entry point builtin and not an arbitrary helper builtin that
    ///    has JS calling convention for convenience.
    Enabled = 1 << 0,
    /// Builtin represents some JS trampoline builtin that can be set as a
    /// JSFunction's code (for example, compile_lazy). It might or might not
    /// be currently used.
    CoreV8JSTrampoline = 1 << 1,
    /// The builtin belongs to a JS language feature that's always available,
    /// i.e. the builtin must be installed in some JSFunction by default.
    /// For example, ArrayPrototypePush or StringPrototypeConcat.
    CoreJS = 1 << 2,
    /// The builtin belongs to a feature that's enabled by a runtime flag,
    /// unlike core JS language builtins which are always available.
    FlagDependent = 1 << 3,
    /// The builtin might belong either to core JS language feature or to
    /// to a feature behind runtime flag but in either case it's is installed
    /// to JSFunctions lazily. This means that there might be no JSFunction
    /// instances with this builtin in the heap even though the corresponding
    /// JS feature is enabled.
    /// For example, V8 lazily creates JSFunctions with
    /// AsyncGeneratorAwaitResolveClosure and AsyncGeneratorAwaitRejectClosure
    /// builtins as a part of async_generator_await logic, see
    /// AsyncGeneratorBuiltinsAssembler::async_generator_await().
    Lazy = 1 << 4,
    /// Builtin has non-JS linkage. State of this flag must be equivalent to
    /// (!has_js_linkage(..)) predicate.
    NonJSLinkage = 1 << 5,
    /// Common combinations.
    JSTrampoline = 3,
    CoreJSMandatory = 5,
    CoreJSLazy = 21,
    EnabledFlagDependent = 9,
    EnabledFlagDependentLazy = 25,
    DisabledFlagDependentLazy = 24,
}

impl JSBuiltinStateFlag {
    pub const DisabledJSBuiltin: Self = Self::None;

    pub const DisabledNonJSBuiltin: Self = Self::NonJSLinkage;

    pub const DisabledFlagDependent: Self = Self::FlagDependent;
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallOrConstructMode {
    Call,
    Construct,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InterpreterEntryTrampolineMode {
    /// The version of InterpreterEntryTrampoline used by default.
    Default,
    /// The position independent version of InterpreterEntryTrampoline used as
    /// a template to create copies of the builtin at runtime. The copies are
    /// used to create better profiling information for ticks in bytecode
    /// execution. See v8_flags.interpreted_frames_native_stack for details.
    ForProfiling,
}

#[cfg(feature = "v8")]
impl Builtins {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { isolate, initialized: false, js_entry_handler_offset: 0, jspi_prompt_handler_offset: 0 }
    }

    pub const kCodeObjectsAreInROSpace: bool = true;

    pub const kFirst: Builtin = 0;

    pub const kLast: Builtin = crate::builtin_definitions::COUNT - 1;

    pub const kLastTier0: Builtin = crate::builtin_definitions::TIER0_COUNT - 1;

    #[inline]
    pub unsafe fn IsBuiltinId(builtin: Builtin) -> bool { builtin != builtin::NoBuiltinId }

    #[inline]
    pub unsafe fn IsBuiltinId_2(maybe_id: i32) -> bool {
        const { assert!(builtin::NoBuiltinId == -1) };
        (maybe_id as u32) < crate::builtin_definitions::COUNT as u32
    }

    #[inline]
    pub unsafe fn IsTier0(builtin: Builtin) -> bool { builtin <= Self::kLastTier0 && Self::IsBuiltinId(builtin) }

    #[inline]
    pub unsafe fn FromInt(id: i32) -> Builtin { id }

    #[inline]
    pub unsafe fn ToInt(id: Builtin) -> i32 { id }

    /// True, iff the given builtin contains no isolate-specific code and can be
    /// embedded into the binary.
    pub const kAllBuiltinsAreIsolateIndependent: bool = true;

    #[inline]
    pub unsafe fn IsIsolateIndependent(builtin: Builtin) -> bool {
        const { assert!(Self::kAllBuiltinsAreIsolateIndependent) };
        Self::kAllBuiltinsAreIsolateIndependent
    }

    /// Used by SetupIsolateDelegate and Deserializer.
    #[inline]
    pub unsafe fn MarkInitialized(this: *mut Self) { (*this).initialized = true; }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn js_entry_handler_offset(this: *const Self) -> i32 { (*this).js_entry_handler_offset }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn jspi_prompt_handler_offset(this: *const Self) -> i32 { (*this).jspi_prompt_handler_offset }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn SetJSEntryHandlerOffset(this: *mut Self, offset: i32) {
        // Check the stored offset is either uninitialized or unchanged (we
        // generate multiple variants of this builtin but they should all have the
        // same handler offset).
        check!(
            (*this).js_entry_handler_offset == 0 || (*this).js_entry_handler_offset == offset,
            c"js_entry_handler_offset_ == 0 || js_entry_handler_offset_ == offset"
        );
        (*this).js_entry_handler_offset = offset;
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn SetJSPIPromptHandlerOffset(this: *mut Self, offset: i32) {
        check_eq!((*this).jspi_prompt_handler_offset, 0, c"jspi_prompt_handler_offset_ == 0");
        (*this).jspi_prompt_handler_offset = offset;
    }
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_interpreter_trampoline_builtin(builtin_id: Builtin) -> bool {
    // Check for kNoBuiltinId first to abort early when the current
    // InstructionStream object is not a builtin.
    builtin_id != builtin::NoBuiltinId
        && (builtin_id == builtin::InterpreterEntryTrampoline
            || builtin_id == builtin::InterpreterEnterAtBytecode
            || builtin_id == builtin::InterpreterEnterAtNextBytecode)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_baseline_trampoline_builtin(builtin_id: Builtin) -> bool {
    // Check for kNoBuiltinId first to abort early when the current
    // InstructionStream object is not a builtin.
    builtin_id != builtin::NoBuiltinId
        && (builtin_id == builtin::BaselineOutOfLinePrologue || builtin_id == builtin::BaselineOutOfLinePrologueDeopt)
}

/// The Lower/Upper bound macro arguments should match the definition order in
/// builtins-definitions.h.
#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_equal_builtin(builtin_id: Builtin) -> bool {
    // The Lower/Upper bound macro arguments should match the definition order in
    // builtins-definitions.h.
    is_in_range(builtin_id, builtin::Equal_Any_Baseline, builtin::Equal_None_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_strict_equal_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::StrictEqual_Any_Baseline, builtin::StrictEqual_None_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_less_than_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::LessThan_Number_Baseline, builtin::LessThan_None_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_greater_than_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::GreaterThan_Number_Baseline, builtin::GreaterThan_None_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_less_than_or_equal_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::LessThanOrEqual_Number_Baseline, builtin::LessThanOrEqual_None_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_greater_than_or_equal_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::GreaterThanOrEqual_Number_Baseline, builtin::GreaterThanOrEqual_None_Baseline)
}

/// Binary op typed-stub families.
#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_add_builtin(builtin_id: Builtin) -> bool {
    // Binary op typed-stub families.
    is_in_range(builtin_id, builtin::Add_None_Baseline, builtin::Add_String_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_subtract_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::Subtract_None_Baseline, builtin::Subtract_Number_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_multiply_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::Multiply_None_Baseline, builtin::Multiply_Number_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_divide_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::Divide_None_Baseline, builtin::Divide_Number_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_modulus_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::Modulus_None_Baseline, builtin::Modulus_Number_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_exponentiate_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::Exponentiate_None_Baseline, builtin::Exponentiate_Number_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_bitwise_or_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::BitwiseOr_None_Baseline, builtin::BitwiseOr_SignedSmall_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_bitwise_xor_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::BitwiseXor_None_Baseline, builtin::BitwiseXor_SignedSmall_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_bitwise_and_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::BitwiseAnd_None_Baseline, builtin::BitwiseAnd_SignedSmall_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_shift_left_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::ShiftLeft_None_Baseline, builtin::ShiftLeft_SignedSmall_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_shift_right_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::ShiftRight_None_Baseline, builtin::ShiftRight_SignedSmall_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_shift_right_logical_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::ShiftRightLogical_None_Baseline, builtin::ShiftRightLogical_SignedSmall_Baseline)
}

/// Unary op typed-stub families.
#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_increment_builtin(builtin_id: Builtin) -> bool {
    // Unary op typed-stub families.
    is_in_range(builtin_id, builtin::Increment_None_Baseline, builtin::Increment_SignedSmall_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_decrement_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::Decrement_None_Baseline, builtin::Decrement_SignedSmall_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_negate_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::Negate_None_Baseline, builtin::Negate_Number_Baseline)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_typed_bitwise_not_builtin(builtin_id: Builtin) -> bool {
    is_in_range(builtin_id, builtin::BitwiseNot_None_Baseline, builtin::BitwiseNot_SignedSmall_Baseline)
}

#[cfg(feature = "v8")]
impl Builtins {
    ///
    /// Convenience wrappers.
    ///
    #[inline]
    pub unsafe fn RecordWrite(fp_mode: SaveFPRegsMode) -> Builtin {
        match fp_mode {
            SaveFPRegsMode::Ignore => builtin::RecordWriteIgnoreFP,
            SaveFPRegsMode::Save => builtin::RecordWriteSaveFP,
        }
    }

    #[inline]
    pub unsafe fn TrustedPointerBarrier(fp_mode: SaveFPRegsMode) -> Builtin {
        match fp_mode {
            SaveFPRegsMode::Ignore => builtin::TrustedPointerBarrierIgnoreFP,
            SaveFPRegsMode::Save => builtin::TrustedPointerBarrierSaveFP,
        }
    }

    #[inline]
    pub unsafe fn EphemeronKeyBarrier(fp_mode: SaveFPRegsMode) -> Builtin {
        match fp_mode {
            SaveFPRegsMode::Ignore => builtin::EphemeronKeyBarrierIgnoreFP,
            SaveFPRegsMode::Save => builtin::EphemeronKeyBarrierSaveFP,
        }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn AdaptorWithBuiltinExitFrame(formal_parameter_count: i32) -> Builtin {
        match formal_parameter_count {
            0 /* kDontAdaptArgumentsSentinel */ | 1 => return builtin::AdaptorWithBuiltinExitFrame0,
            2 => return builtin::AdaptorWithBuiltinExitFrame1,
            3 => return builtin::AdaptorWithBuiltinExitFrame2,
            4 => return builtin::AdaptorWithBuiltinExitFrame3,
            5 => return builtin::AdaptorWithBuiltinExitFrame4,
            6 => return builtin::AdaptorWithBuiltinExitFrame5,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn CallFunction(mode: ConvertReceiverMode) -> Builtin {
        match mode {
            ConvertReceiverMode::NullOrUndefined => builtin::CallFunction_ReceiverIsNullOrUndefined,
            ConvertReceiverMode::NotNullOrUndefined => builtin::CallFunction_ReceiverIsNotNullOrUndefined,
            ConvertReceiverMode::Any => builtin::CallFunction_ReceiverIsAny,
        }
    }

    #[inline]
    pub unsafe fn Call(mode: ConvertReceiverMode) -> Builtin {
        match mode {
            ConvertReceiverMode::NullOrUndefined => builtin::Call_ReceiverIsNullOrUndefined,
            ConvertReceiverMode::NotNullOrUndefined => builtin::Call_ReceiverIsNotNullOrUndefined,
            ConvertReceiverMode::Any => builtin::Call_ReceiverIsAny,
        }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn NonPrimitiveToPrimitive(hint: ToPrimitiveHint) -> Builtin {
        match hint {
            ToPrimitiveHint::Default => builtin::NonPrimitiveToPrimitive_Default,
            ToPrimitiveHint::Number => builtin::NonPrimitiveToPrimitive_Number,
            ToPrimitiveHint::String => builtin::NonPrimitiveToPrimitive_String,
        }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn OrdinaryToPrimitive(hint: OrdinaryToPrimitiveHint) -> Builtin {
        match hint {
            OrdinaryToPrimitiveHint::Number => builtin::OrdinaryToPrimitive_Number,
            OrdinaryToPrimitiveHint::String => builtin::OrdinaryToPrimitive_String,
        }
    }

    #[inline]
    pub unsafe fn StringAdd(flags: StringAddFlags) -> Builtin {
        match flags {
            StringAddFlags::STRING_ADD_CHECK_NONE => builtin::StringAdd_NoMapCheck,
            StringAddFlags::STRING_ADD_CONVERT_LEFT => builtin::StringAddConvertLeft,
            StringAddFlags::STRING_ADD_CONVERT_RIGHT => builtin::StringAddConvertRight,
        }
    }

    #[inline]
    pub unsafe fn LoadGlobalIC(typeof_mode: TypeofMode) -> Builtin {
        if matches!(typeof_mode, TypeofMode::NotInside) {
            builtin::LoadGlobalICTrampoline
        } else {
            builtin::LoadGlobalICInsideTypeofTrampoline
        }
    }

    #[inline]
    pub unsafe fn LoadGlobalICInOptimizedCode(typeof_mode: TypeofMode) -> Builtin {
        if matches!(typeof_mode, TypeofMode::NotInside) {
            builtin::LoadGlobalIC
        } else {
            builtin::LoadGlobalICInsideTypeof
        }
    }

    #[inline]
    pub unsafe fn CEntry(
        result_size: i32,
        argv_mode: ArgvMode,
        builtin_exit_frame: bool,
        switch_to_central_stack: bool,
    ) -> Builtin {
        // Aliases for readability below.
        let rs = result_size;
        let am = argv_mode;
        let be = builtin_exit_frame;
        if switch_to_central_stack {
            return builtin::WasmCEntry;
        }
        if rs == 1 && matches!(am, ArgvMode::Stack) && !be {
            return builtin::CEntry_Return1_ArgvOnStack_NoBuiltinExit;
        } else if rs == 1 && matches!(am, ArgvMode::Stack) && be {
            return builtin::CEntry_Return1_ArgvOnStack_BuiltinExit;
        } else if rs == 1 && matches!(am, ArgvMode::Register) && !be {
            return builtin::CEntry_Return1_ArgvInRegister_NoBuiltinExit;
        } else if rs == 2 && matches!(am, ArgvMode::Stack) && !be {
            return builtin::CEntry_Return2_ArgvOnStack_NoBuiltinExit;
        } else if rs == 2 && matches!(am, ArgvMode::Register) && !be {
            return builtin::CEntry_Return2_ArgvInRegister_NoBuiltinExit;
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn RuntimeCEntry(result_size: i32, switch_to_central_stack: bool) -> Builtin {
        Self::CEntry(result_size, ArgvMode::Stack, false, switch_to_central_stack)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn InterpreterCEntry(result_size: i32) -> Builtin {
        Self::CEntry(result_size, ArgvMode::Register, false, false)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn InterpreterPushArgsThenCall(
        receiver_mode: ConvertReceiverMode,
        mode: InterpreterPushArgsMode,
    ) -> Builtin {
        match mode {
            InterpreterPushArgsMode::ArrayFunction => {
                // There is no special-case handling of calls to Array. They will all go
                // through the Other case below.
                unreachable!()
            }
            InterpreterPushArgsMode::WithFinalSpread => builtin::InterpreterPushArgsThenCallWithFinalSpread,
            InterpreterPushArgsMode::Other => match receiver_mode {
                ConvertReceiverMode::NullOrUndefined => builtin::InterpreterPushUndefinedAndArgsThenCall,
                ConvertReceiverMode::NotNullOrUndefined | ConvertReceiverMode::Any => {
                    builtin::InterpreterPushArgsThenCall
                }
            },
        }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn InterpreterPushArgsThenConstruct(mode: InterpreterPushArgsMode) -> Builtin {
        match mode {
            InterpreterPushArgsMode::ArrayFunction => builtin::InterpreterPushArgsThenConstructArrayFunction,
            InterpreterPushArgsMode::WithFinalSpread => builtin::InterpreterPushArgsThenConstructWithFinalSpread,
            InterpreterPushArgsMode::Other => builtin::InterpreterPushArgsThenConstruct,
        }
    }

    /// Loads the builtin's entry (start of instruction stream) from the isolate's
    /// builtin_entry_table, initialized earlier via {initialize_isolate_data_tables}.
    #[inline]
    pub unsafe fn EntryOf(builtin: Builtin, isolate: *mut Isolate) -> usize {
        // We don't use the isolate-specific copy of the WasmToJS wrapper; use
        // embedded_entry_of() instead to get the isolate-independent copy.
        *Isolate::builtin_entry_table(isolate).offset(Self::ToInt(builtin) as isize)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn IsJSEntryVariant(builtin: Builtin) -> bool {
        match builtin {
            builtin::JSEntry | builtin::JSConstructEntry | builtin::JSRunMicrotasksEntry => true,
            _ => false,
        }
    }

    /// Formal parameter count is the minimum number of JS arguments that's
    /// expected to be present on the stack when a builtin is called. When
    /// a JavaScript function is called with less arguments than expected by
    /// a builtin the stack is "adapted" - i.e. the required number of undefined
    /// values is pushed to the stack to match the target builtin expectations.
    /// In case the builtin does not require arguments adaptation it returns
    /// kDontAdaptArgumentsSentinel.
    #[inline]
    pub unsafe fn GetFormalParameterCount(builtin: Builtin) -> i32 {
        check!(Self::HasJSLinkage(builtin), c"HasJSLinkage(builtin)");
        // TODO(saelo): consider merging get_formal_parameter_count and
        // get_stack_parameter_count into a single function.
        let kind = Self::KindOf(builtin);
        if kind == Self::TFJ_TSA || kind == Self::TFJ {
            Self::GetStackParameterCount(builtin)
        } else if kind == Self::ASM || kind == Self::TFC {
            // WasmResume and WasmReject have fixed stack cleanup for the receiver and
            // one explicit argument.
            if builtin == builtin::WasmResume || builtin == builtin::WasmReject {
                return js_parameter_count(1);
            }
            // Other ASM and TFC builtins with JS linkage are varargs builtins. This is
            // verified in check_formal_parameter_count.
            kDontAdaptArgumentsSentinel as i32
        } else if kind == Self::CPP {
            crate::builtin_table::ParameterCount(builtin)
        } else {
            unreachable!()
        }
    }

    /// Returns true for disabled builtins with JS linkage (all non-JS builtins
    /// are considered enabled).
    #[inline]
    pub unsafe fn IsDisabled(builtin: Builtin) -> bool {
        let flags = Self::GetJSBuiltinState(builtin);
        if bitand_4::<JSBuiltinStateFlag, i32>(flags, JSBuiltinStateFlag::NonJSLinkage).not_2()
            && bitand_4::<JSBuiltinStateFlag, i32>(flags, JSBuiltinStateFlag::Enabled).not_2()
        {
            return true;
        }
        false
    }

    /// Returns true if given builtin is a JS trampoline builtin - the builtin
    /// that can be installed into JSFunction as a code object. Note, that
    /// for example tiering trampoines are not allowed to be installed into
    /// JSFunctions. This predicate is used as an allow-list of cases where
    /// a signature mismatch is allowed. See JSDispatchTable::is_compatible_code().
    #[inline]
    pub unsafe fn IsJSTrampoline(builtin: Builtin) -> bool {
        let mut is_js_trampoline = false;
        // This allow list is the same as "GetJSBuiltinState() & CoreV8JSTrampoline"
        // but we keep it here in explicit form in order to make it easier to
        // reason about.
        match builtin {
            builtin::Illegal
            | builtin::CompileLazy
            | builtin::MarkFlushed
            | builtin::InterpreterEntryTrampoline
            | builtin::DebugBreakTrampoline
            | builtin::JSToWasmWrapper
            | builtin::WasmPromising
            | builtin::WasmStressSwitch => {
                is_js_trampoline = true;
            }
            _ => {}
        }
        is_js_trampoline
    }

    /// Returns true if given builtin is enabled and it's not a JS trampoline
    /// builtin.
    #[inline]
    pub unsafe fn IsEnabledAndNotJSTrampoline(builtin: Builtin) -> bool {
        let flags = Self::GetJSBuiltinState(builtin);
        if bitand_4::<JSBuiltinStateFlag, i32>(flags, JSBuiltinStateFlag::Enabled).to_i32() != 0
            && bitand_4::<JSBuiltinStateFlag, i32>(flags, JSBuiltinStateFlag::CoreV8JSTrampoline).not_2()
        {
            return true;
        }
        false
    }

    /// Checks that a call to this JS builtin is allowed to be generated in user
    /// code. Ensures that the formal parameter count matches the builtin's
    /// parameter count and that the builtin is not a JS trampoline. The latter
    /// is a sanity check against generating direct calls to JS trampolines - this
    /// just doesn't make sense.
    /// This is a similar to JSDispatchTable::is_compatible_code(..) but for
    /// builtins.
    /// LINT.IfChange(is_compatible_js_builtin)
    /// static
    #[inline]
    pub unsafe fn IsCompatibleJSBuiltin(builtin: Builtin, parameter_count: u16) -> bool {
        parameter_count as i32 == Self::GetFormalParameterCount(builtin) && Self::IsEnabledAndNotJSTrampoline(builtin)
    }

    pub unsafe fn GetContinuationBytecodeOffset(builtin: Builtin) -> BytecodeOffset {
        BytecodeOffset::new(BytecodeOffset::FIRST_BUILTIN_CONTINUATION_ID.wrapping_add(Self::ToInt(builtin)))
    }

    pub unsafe fn GetBuiltinFromBytecodeOffset(id: BytecodeOffset) -> Builtin {
        let builtin = Self::FromInt(id.to_int().wrapping_sub(BytecodeOffset::FIRST_BUILTIN_CONTINUATION_ID));
        builtin
    }

    pub unsafe fn TearDown(this: *mut Self) { (*this).initialized = false; }

    /// Disassembler support.
    pub unsafe fn Lookup(this: *mut Self, pc: usize) -> *const i8 {
        // Off-heap pc's can be looked up through binary search.
        let builtin = OffHeapInstructionStream::try_lookup_code((*this).isolate, pc);
        if Self::IsBuiltinId(builtin) {
            return Self::name(builtin);
        }
        // May be called during initialization (disassembler).
        if !(*this).initialized {
            return std::ptr::null::<i8>();
        }
        let mut builtin_ix = Self::kFirst;
        while builtin_ix <= Self::kLast {
            if Code::contains(Self::code(this, builtin_ix).arrow(), (*this).isolate, pc) {
                return Self::name(builtin_ix);
            }
            inc(&raw mut builtin_ix);
        }
        std::ptr::null::<i8>()
    }

    /// Returns given builtin's slot in the main builtin table.
    pub unsafe fn builtin_slot(this: *mut Self, builtin: Builtin) -> FullObjectSlot {
        let location = Isolate::builtin_table((*this).isolate).offset(Self::ToInt(builtin) as isize);
        FullObjectSlot::with_ptr_ptr(location)
    }

    /// Returns given builtin's slot in the tier0 builtin table.
    pub unsafe fn builtin_tier0_slot(this: *mut Self, builtin: Builtin) -> FullObjectSlot {
        let location = Isolate::builtin_tier0_table((*this).isolate).offset(Self::ToInt(builtin) as isize);
        FullObjectSlot::with_ptr_ptr(location)
    }

    /// Used by CreateOffHeapTrampolines in isolate.cc.
    pub unsafe fn set_code(this: *mut Self, builtin: Builtin, code: Tagged<Code>) {
        // The given builtin may be uninitialized thus we cannot check its type here.
        *Isolate::builtin_table((*this).isolate).offset(Self::ToInt(builtin) as isize) = code.base.base.ptr();
    }

    pub unsafe fn code(this: *mut Self, builtin: Builtin) -> Tagged<Code> {
        let ptr = *Isolate::builtin_table((*this).isolate).offset(Self::ToInt(builtin) as isize);
        trusted_cast::<TaggedObject, Tagged<Code>, Code, Object>(TaggedObject::with_o(ptr))
    }

    pub unsafe fn code_handle(this: *mut Self, builtin: Builtin) -> Handle<Code> {
        let location = Isolate::builtin_table((*this).isolate).offset(Self::ToInt(builtin) as isize);
        Handle::with_location(location)
    }

    pub unsafe fn GetStackParameterCount(builtin: Builtin) -> i32 { crate::builtin_table::ParameterCount(builtin) }

    /// Checks that the formal parameter count specified in CPP macro matches
    /// the value set in SharedFunctionInfo.
    pub unsafe fn CheckFormalParameterCount(
        builtin: Builtin,
        function_length: i32,
        formal_parameter_count_with_receiver: i32,
    ) -> bool {
        if !Self::IsBuiltinId(builtin) {
            return true;
        }
        if !Self::HasJSLinkage(builtin) {
            return true;
        }
        // Some special builtins are allowed to be installed on functions with
        // different parameter counts.
        if builtin == builtin::CompileLazy {
            return true;
        }
        let parameter_count = Self::GetFormalParameterCount(builtin);
        parameter_count == formal_parameter_count_with_receiver
    }

    pub unsafe fn CallInterfaceDescriptorFor(builtin: Builtin) -> CallInterfaceDescriptor {
        match Self::KindOf(builtin) {
            Self::CPP | Self::TFJ => JSTrampolineDescriptor::new().base.base.base,
            Self::BCH => InterpreterDispatchDescriptor::new().base.base,
            _ => CallInterfaceDescriptor::new(crate::builtin_table::Descriptor(builtin)),
        }
    }

    pub unsafe fn CallableFor(isolate: *mut Isolate, builtin: Builtin) -> Callable {
        let code = Self::code_handle(Isolate::builtins(isolate), builtin);
        Callable::new(code, Self::CallInterfaceDescriptorFor(builtin))
    }

    pub unsafe fn HasJSLinkage(builtin: Builtin) -> bool {
        Self::CallInterfaceDescriptorFor(builtin).eq(JSTrampolineDescriptor::new().base.base.base)
    }

    pub unsafe fn name(builtin: Builtin) -> *const i8 { crate::builtin_table::Name(builtin) }

    pub unsafe fn NameForStackTrace(isolate: *mut Isolate, builtin: Builtin) -> *const i8 {
        // Most builtins are never shown in stack traces. Those that are exposed
        // to JavaScript get their name from the object referring to them. Here
        // we only support a few internal builtins that have special reasons for
        // being shown on stack traces:
        // - builtins that are allowlisted in {StubFrame::summarize}.
        // - builtins that throw the same error as one of those above, but would
        //   lose information and e.g. print "indexOf" instead of "String.indexOf".
        match builtin {
            builtin::DataViewPrototypeGetBigInt64 => c"DataView.prototype.getBigInt64".as_ptr(),
            builtin::DataViewPrototypeGetBigUint64 => c"DataView.prototype.getBigUint64".as_ptr(),
            builtin::DataViewPrototypeGetFloat16 => c"DataView.prototype.getFloat16".as_ptr(),
            builtin::DataViewPrototypeGetFloat32 => c"DataView.prototype.getFloat32".as_ptr(),
            builtin::DataViewPrototypeGetFloat64 => c"DataView.prototype.getFloat64".as_ptr(),
            builtin::DataViewPrototypeGetInt8 => c"DataView.prototype.getInt8".as_ptr(),
            builtin::DataViewPrototypeGetInt16 => c"DataView.prototype.getInt16".as_ptr(),
            builtin::DataViewPrototypeGetInt32 => c"DataView.prototype.getInt32".as_ptr(),
            builtin::DataViewPrototypeGetUint8 => c"DataView.prototype.getUint8".as_ptr(),
            builtin::DataViewPrototypeGetUint16 => c"DataView.prototype.getUint16".as_ptr(),
            builtin::DataViewPrototypeGetUint32 => c"DataView.prototype.getUint32".as_ptr(),
            builtin::DataViewPrototypeSetBigInt64 => c"DataView.prototype.setBigInt64".as_ptr(),
            builtin::DataViewPrototypeSetBigUint64 => c"DataView.prototype.setBigUint64".as_ptr(),
            builtin::DataViewPrototypeSetFloat16 => c"DataView.prototype.setFloat16".as_ptr(),
            builtin::DataViewPrototypeSetFloat32 => c"DataView.prototype.setFloat32".as_ptr(),
            builtin::DataViewPrototypeSetFloat64 => c"DataView.prototype.setFloat64".as_ptr(),
            builtin::DataViewPrototypeSetInt8 => c"DataView.prototype.setInt8".as_ptr(),
            builtin::DataViewPrototypeSetInt16 => c"DataView.prototype.setInt16".as_ptr(),
            builtin::DataViewPrototypeSetInt32 => c"DataView.prototype.setInt32".as_ptr(),
            builtin::DataViewPrototypeSetUint8 => c"DataView.prototype.setUint8".as_ptr(),
            builtin::DataViewPrototypeSetUint16 => c"DataView.prototype.setUint16".as_ptr(),
            builtin::DataViewPrototypeSetUint32 => c"DataView.prototype.setUint32".as_ptr(),
            builtin::DataViewPrototypeGetByteLength => c"get DataView.prototype.byteLength".as_ptr(),
            builtin::ThrowDataViewDetachedError
            | builtin::ThrowDataViewOutOfBounds
            | builtin::ThrowDataViewTypeError => {
                let op = DataViewOp::data_view_op(Isolate::error_message_param(isolate));
                to_string(op)
            }
            builtin::StringPrototypeToLocaleLowerCase => c"String.toLocaleLowerCase".as_ptr(),
            builtin::StringPrototypeIndexOf | builtin::ThrowIndexOfCalledOnNull => c"String.indexOf".as_ptr(),
            builtin::StringPrototypeToLowerCaseIntl | builtin::ThrowToLowerCaseCalledOnNull => {
                c"String.toLowerCase".as_ptr()
            }
            builtin::WasmIntToString => c"Number.toString".as_ptr(),
            _ => {
                // Callers getting this might well crash, which might be desirable
                // because it's similar to {UNREACHABLE()}, but contrary to that a
                // careful caller can also check the value and use it as an "is a
                // name available for this builtin?" check.
                std::ptr::null::<i8>()
            }
        }
    }

    /// Support for --print-builtin-size and --print-builtin-code.
    pub unsafe fn PrintBuiltinCode(this: *mut Self) {}

    pub unsafe fn PrintBuiltinSize(this: *mut Self) {
        let mut builtin = Self::kFirst;
        while builtin <= Self::kLast {
            let builtin_name = Self::name(builtin);
            let kind = Self::KindNameOf(builtin);
            let code = Self::code(this, builtin);
            print_f_io_file(
                *stdout.p(),
                c"%s Builtin, %s, %d\n".as_ptr(),
                rt::va!(kind, builtin_name, Code::instruction_size(code.arrow())),
            );
            inc(&raw mut builtin);
        }
    }

    /// Returns the C++ entry point for builtins implemented in C++, and the null
    /// Address otherwise.
    pub unsafe fn CppEntryOf(builtin: Builtin) -> usize { crate::builtin_table::CppEntry(builtin) }

    pub unsafe fn EmbeddedEntryOf(builtin: Builtin) -> usize {
        const { assert!(Self::kAllBuiltinsAreIsolateIndependent) };
        EmbeddedData::instruction_start_of(&EmbeddedData::from_blob(), builtin)
    }

    /// True, iff the given code object is a builtin. Note that this does not
    /// necessarily mean that its kind is InstructionStream::BUILTIN.
    pub unsafe fn IsBuiltin(code: Tagged<Code>) -> bool { Self::IsBuiltinId(Code::builtin_id(code.arrow())) }

    /// As above, but safe to access off the main thread since the check is done
    /// by handle location. Similar to Heap::is_root_handle.
    pub unsafe fn IsBuiltinHandle(this: *const Self, maybe_code: Handle<HeapObject>, builtin: *mut Builtin) -> bool {
        let handle_location = maybe_code.base.location();
        let builtins_table = Isolate::builtin_table((*this).isolate);
        if handle_location < builtins_table {
            return false;
        }
        let builtins_table_end = builtins_table.offset(crate::builtin_definitions::COUNT as isize);
        if handle_location >= builtins_table_end {
            return false;
        }
        *builtin = Self::FromInt(rt::ptr_diff(handle_location, builtins_table) as i32);
        true
    }

    /// True, iff the given code object is a builtin with off-heap embedded code.
    pub unsafe fn IsIsolateIndependentBuiltin(code: Tagged<Code>) -> bool {
        let builtin = Code::builtin_id(code.arrow());
        Self::IsBuiltinId(builtin) && Self::IsIsolateIndependent(builtin)
    }

    pub unsafe fn InitializeIsolateDataTables(isolate: *mut Isolate) {
        let embedded_data = EmbeddedData::from_blob_with_isolate(isolate);
        let isolate_data = Isolate::isolate_data_mut(isolate);
        // The entry table.
        let mut i = Self::kFirst;
        while i <= Self::kLast {
            let builtin_id = i;
            *IsolateData::builtin_entry_table(isolate_data).offset(Self::ToInt(i) as isize) =
                EmbeddedData::instruction_start_of(&raw const embedded_data, builtin_id);
            inc(&raw mut i);
        }
        // T0 tables.
        let mut i = Self::kFirst;
        while i <= Self::kLastTier0 {
            let ii = Self::ToInt(i);
            *IsolateData::builtin_tier0_entry_table(isolate_data).offset(ii as isize) =
                *IsolateData::builtin_entry_table(isolate_data).offset(ii as isize);
            *IsolateData::builtin_tier0_table(isolate_data).offset(ii as isize) =
                *IsolateData::builtin_table(isolate_data).offset(ii as isize);
            inc(&raw mut i);
        }
    }

    /// Emits a code_create_event for every builtin.
    pub unsafe fn EmitCodeCreateEvents(isolate: *mut Isolate) {
        if !Isolate::is_logging_code_creation(isolate) {
            return;
        }
        let builtins = Isolate::builtin_table(isolate);
        let mut i: i32 = 0;
        let _scope = rt::scoped(HandleScope::new(isolate));
        while i < Self::ToInt(builtin::FirstBytecodeHandler) {
            let builtin_code = DirectHandle::<Code>::from_slot(builtins.offset(i as isize));
            let code = cast::<DirectHandle<Code>, DirectHandle<AbstractCode>, AbstractCode, Code>(builtin_code);
            Logger::code_create_event(Isolate::logger(isolate), CodeTag::Builtin, code, Self::name(Self::FromInt(i)));
            i += 1;
        }
        while i < crate::builtin_definitions::COUNT {
            let builtin_code = DirectHandle::<Code>::from_slot(builtins.offset(i as isize));
            let code = cast::<DirectHandle<Code>, DirectHandle<AbstractCode>, AbstractCode, Code>(builtin_code);
            let bytecode = crate::builtin_table::BytecodeOf(Self::FromInt(i));
            let scale = crate::builtin_table::OperandScaleOf(Self::FromInt(i));
            {
                rt::temp!(t, basic_string<i8>);
                Logger::code_create_event(
                    Isolate::logger(isolate),
                    CodeTag::BytecodeHandler,
                    code,
                    <basic_string<i8>>::c_str({
                        Bytecodes::to_string_with_operand_scale(t.p(), bytecode, scale, c".".as_ptr());
                        t.live()
                    }),
                );
            }
            i += 1;
        }
    }

    /// Creates a copy of InterpreterEntryTrampolineForProfiling in the code space.
    pub unsafe fn CreateInterpreterEntryTrampolineForProfiling(isolate: *mut Isolate) -> DirectHandle<Code> {
        let code = Self::code(Isolate::builtins(isolate), builtin::InterpreterEntryTrampolineForProfiling);
        let mut desc = CodeDesc::new();
        desc.buffer = Code::instruction_start(code.arrow()) as *mut u8;
        let instruction_size = Code::instruction_size(code.arrow());
        desc.buffer_size = instruction_size;
        desc.instr_size = instruction_size;
        // Ensure the code doesn't require creation of metadata, otherwise respective
        // fields of CodeDesc should be initialized.
        // TODO(v8:11036): The following DCHECK currently fails if the mksnapshot is
        // run with enabled code comments, i.e. --interpreted_frames_native_stack is
        // incompatible with --code-comments at mksnapshot-time. If ever needed,
        // implement support.
        desc.safepoint_table_offset = instruction_size;
        desc.handler_table_offset = instruction_size;
        desc.constant_pool_offset = instruction_size;
        desc.code_comments_offset = instruction_size;
        desc.jump_table_info_offset = instruction_size;
        // Mimic the InterpreterEntryTrampoline.
        {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::BUILTIN));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(CodeBuilder::set_builtin(
                t,
                builtin::InterpreterEntryTrampoline,
            )))
        }
    }

    pub unsafe fn KindOf(builtin: Builtin) -> Builtins_Kind { crate::builtin_table::KindOf(builtin) }

    pub unsafe fn KindNameOf(builtin: Builtin) -> *const i8 {
        let kind = Self::KindOf(builtin);
        // clang-format off
        match kind {
            Self::CPP => return c"CPP".as_ptr(),
            Self::TFJ_TSA => return c"TFJ_TSA".as_ptr(),
            Self::TFJ => return c"TFJ".as_ptr(),
            Self::TFC_TSA => return c"TFC_TSA".as_ptr(),
            Self::TFC => return c"TFC".as_ptr(),
            Self::TFS => return c"TFS".as_ptr(),
            Self::TFH => return c"TFH".as_ptr(),
            Self::BCH_TSA => return c"BCH_TSA".as_ptr(),
            Self::BCH => return c"BCH".as_ptr(),
            Self::ASM => return c"ASM".as_ptr(),
            _ => {}
        }
        // clang-format on
        unreachable!()
    }

    pub unsafe fn IsCpp(builtin: Builtin) -> bool { Self::KindOf(builtin) == Self::CPP }

    pub unsafe fn EntrypointTagFor(builtin: Builtin) -> CodeEntrypointTag {
        let kind = Self::KindOf(builtin);
        match kind {
            Self::CPP | Self::TFJ_TSA | Self::TFJ => return JS_ENTRYPOINT_TAG,
            Self::BCH_TSA | Self::BCH => return BYTECODE_HANDLER_ENTRYPOINT_TAG,
            Self::TFC | Self::TFC_TSA | Self::TFS | Self::TFH | Self::ASM => {
                return Self::CallInterfaceDescriptorFor(builtin).tag();
            }
            _ => {}
        }
        unreachable!()
    }

    /// Returns the sandboxing mode of the given builtin.
    ///
    /// Note that this indicates the sandboxing mode that the builtin expects at
    /// the start of its execution (in a sense part of its calling convention).
    /// Some builtins change the sandboxing mode (for example, js_entry expects to
    /// be invoked in unsandboxed execution mode, then transitions into sandboxed
    /// execution mode), which is not represented here.
    pub unsafe fn SandboxingModeOf(builtin: Builtin) -> CodeSandboxingMode {
        let kind = Self::KindOf(builtin);
        match kind {
            Self::CPP => {
                // CPP builtins are invoked in sandboxed execution mode, but the c_entry
                // trampoline will exit sandboxed mode before calling the actual C++ code.
                // TODO(422994386): investigate running the C++ code in sandboxed mode.
                return CodeSandboxingMode::Sandboxed;
            }
            Self::TFJ_TSA | Self::TFJ => {
                // All builtins with JS linkage run sandboxed.
                return CodeSandboxingMode::Sandboxed;
            }
            Self::TFH | Self::BCH_TSA | Self::BCH => {
                // Bytecode handlers and inline caches run sandboxed.
                return CodeSandboxingMode::Sandboxed;
            }
            Self::TFS => {
                match builtin {
                    // Microtask-related builtins run in privileged mode as they need write
                    // access to the MicrotaskQueue object.
                    builtin::EnqueueMicrotask => return CodeSandboxingMode::Unsandboxed,
                    _ => return CodeSandboxingMode::Sandboxed,
                }
            }
            Self::TFC_TSA | Self::TFC | Self::ASM => {
                return Self::CallInterfaceDescriptorFor(builtin).sandboxing_mode();
            }
            _ => {}
        }
        unreachable!()
    }

    pub unsafe fn AllowDynamicFunction(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        target_global_proxy: DirectHandle<JSObject>,
    ) -> bool {
        if (*V8_FLAGS.p()).allow_unsafe_function_constructor.to_bool() {
            return true;
        }
        let impl_ = Isolate::handle_scope_implementer(isolate);
        let responsible_context = HandleScopeImplementer::last_entered_context(impl_);
        // TODO(verwaest): Remove this.
        if responsible_context.is_null() {
            return true;
        }
        if responsible_context.deref().base.base.eq(JSFunction::context(target.arrow().arrow().arrow()).base.base) {
            return true;
        }
        Isolate::may_access(isolate, responsible_context, target_global_proxy)
    }

    pub unsafe fn GetJSBuiltinState(builtin: Builtin) -> Flags<JSBuiltinStateFlag, i32> {
        if crate::builtin_table::IsTemporal(builtin) {
            return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                if (*V8_FLAGS.p()).harmony_temporal.to_bool() {
                    JSBuiltinStateFlag::EnabledFlagDependentLazy
                } else {
                    JSBuiltinStateFlag::DisabledFlagDependentLazy
                },
            );
        }
        match builtin {
            builtin::ConstructFunction => {
                // Technically ConstructFunction belongs in the section below (helper
                // builtin with JS calling convention never supposed to be called directly
                // from user JS code).
                // We classify it as (unconditionally) flag dependent just for testing.
                // See test/mjsunit/sandbox/regress/regress-435630464-disabled.js
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    JSBuiltinStateFlag::DisabledFlagDependent,
                );
            }
            // Helper builtins with JS calling convention which are not supposed to be
            // called directly from user JS code.
            // Tiering builtins are set directly into the dispatch table and never
            // via Code object.
            // All *DeoptContinuation builtins.
            builtin::ConstructBoundFunction
            | builtin::ConstructedNonConstructable
            | builtin::ConstructProxy
            | builtin::HandleApiConstruct
            | builtin::ArrayConcat
            | builtin::ArrayPop
            | builtin::ArrayPush
            | builtin::ArrayShift
            | builtin::ArrayUnshift
            | builtin::FunctionPrototypeBind
            | builtin::InterpreterEntryTrampolineForProfiling
            | builtin::StartMaglevOptimizeJob
            | builtin::OptimizeMaglevEager
            | builtin::StartTurbofanOptimizeJob
            | builtin::OptimizeTurbofanEager
            | builtin::FunctionLogNextExecution
            | builtin::MarkReoptimizeLazyDeoptimized
            | builtin::MarkLazyDeoptimized
            | builtin::MarkFlushed
            | builtin::ArrayEveryLoopEagerDeoptContinuation
            | builtin::ArrayEveryLoopLazyDeoptContinuation
            | builtin::ArrayFilterLoopEagerDeoptContinuation
            | builtin::ArrayFilterLoopLazyDeoptContinuation
            | builtin::ArrayFindLoopEagerDeoptContinuation
            | builtin::ArrayFindLoopLazyDeoptContinuation
            | builtin::ArrayFindLoopAfterCallbackLazyDeoptContinuation
            | builtin::ArrayFindIndexLoopEagerDeoptContinuation
            | builtin::ArrayFindIndexLoopLazyDeoptContinuation
            | builtin::ArrayFindIndexLoopAfterCallbackLazyDeoptContinuation
            | builtin::ArrayForEachLoopEagerDeoptContinuation
            | builtin::ArrayForEachLoopLazyDeoptContinuation
            | builtin::ArraySortContinueFromSnapshotEagerDeoptContinuation
            | builtin::ArraySortContinueFromSnapshotLazyDeoptContinuation
            | builtin::ArrayMapPreLoopLazyDeoptContinuation
            | builtin::ArrayMapLoopEagerDeoptContinuation
            | builtin::ArrayMapLoopLazyDeoptContinuation
            | builtin::ArrayReduceRightPreLoopEagerDeoptContinuation
            | builtin::ArrayReduceRightLoopEagerDeoptContinuation
            | builtin::ArrayReduceRightLoopLazyDeoptContinuation
            | builtin::ArrayReducePreLoopEagerDeoptContinuation
            | builtin::ArrayReduceLoopEagerDeoptContinuation
            | builtin::ArrayReduceLoopLazyDeoptContinuation
            | builtin::ArraySomeLoopEagerDeoptContinuation
            | builtin::ArraySomeLoopLazyDeoptContinuation
            | builtin::StringCreateLazyDeoptContinuation
            | builtin::GenericLazyDeoptContinuation
            | builtin::GeneratorPrototypeNextLazyDeoptContinuation
            | builtin::PromiseConstructorLazyDeoptContinuation => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    JSBuiltinStateFlag::DisabledJSBuiltin,
                );
            }
            // These builtins with JS calling convention are not JS language builtins
            // but are allowed to be installed into JSFunctions.
            builtin::CompileLazy
            | builtin::DebugBreakTrampoline
            | builtin::HandleApiCallOrConstruct
            | builtin::InterpreterEntryTrampoline => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    JSBuiltinStateFlag::JSTrampoline,
                );
            }
            // This is rather not a JS trampoline but a crash pad which is allowed
            // to be installed into any JSFunction because it doesn't return.
            builtin::Illegal => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    JSBuiltinStateFlag::JSTrampoline,
                );
            }
            // These are core JS builtins which are instantiated lazily.
            builtin::ConsoleAssert
            | builtin::ArrayFromAsyncIterableOnFulfilled
            | builtin::ArrayFromAsyncIterableOnRejected
            | builtin::ArrayFromAsyncArrayLikeOnFulfilled
            | builtin::ArrayFromAsyncArrayLikeOnRejected
            | builtin::AsyncFromSyncIteratorCloseSyncAndRethrow
            | builtin::AsyncFunctionAwaitRejectClosure
            | builtin::AsyncFunctionAwaitResolveClosure
            | builtin::AsyncDisposableStackOnFulfilled
            | builtin::AsyncDisposableStackOnRejected
            | builtin::AsyncDisposeFromSyncDispose
            | builtin::AsyncGeneratorAwaitResolveClosure
            | builtin::AsyncGeneratorAwaitRejectClosure
            | builtin::AsyncGeneratorYieldWithAwaitResolveClosure
            | builtin::AsyncGeneratorReturnClosedResolveClosure
            | builtin::AsyncGeneratorReturnClosedRejectClosure
            | builtin::AsyncGeneratorReturnResolveClosure
            | builtin::AsyncIteratorPrototypeAsyncDisposeResolveClosure
            | builtin::AsyncIteratorValueUnwrap
            | builtin::CallAsyncModuleFulfilled
            | builtin::CallAsyncModuleRejected
            | builtin::PromiseCapabilityDefaultReject
            | builtin::PromiseCapabilityDefaultResolve
            | builtin::PromiseGetCapabilitiesExecutor
            | builtin::PromiseAllResolveElementClosure
            | builtin::PromiseAllSettledResolveElementClosure
            | builtin::PromiseAllSettledRejectElementClosure
            | builtin::PromiseAnyRejectElementClosure
            | builtin::PromiseValueThunkFinally
            | builtin::PromiseThrowerFinally
            | builtin::PromiseCatchFinally
            | builtin::PromiseThenFinally
            | builtin::ProxyRevoke => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    JSBuiltinStateFlag::CoreJSLazy,
                );
            }
            // These builtins with JS calling convention are not JS language builtins
            // but are allowed to be installed into JSFunctions.
            builtin::JSToWasmWrapper | builtin::WasmPromising | builtin::WasmStressSwitch => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    JSBuiltinStateFlag::JSTrampoline,
                );
            }
            // These are core JS builtins which are instantiated lazily.
            // Well known import functions.
            builtin::WasmConstructorWrapper
            | builtin::WasmMethodWrapper
            | builtin::WasmResume
            | builtin::WasmReject
            | builtin::WebAssemblyStringCast
            | builtin::WebAssemblyStringTest
            | builtin::WebAssemblyStringFromWtf16Array
            | builtin::WebAssemblyStringFromWtf16ArrayShared
            | builtin::WebAssemblyStringFromUtf8Array
            | builtin::WebAssemblyStringFromUtf8ArrayShared
            | builtin::WebAssemblyStringIntoUtf8Array
            | builtin::WebAssemblyStringIntoUtf8ArrayShared
            | builtin::WebAssemblyStringToUtf8Array
            | builtin::WebAssemblyStringToUtf8ArrayShared
            | builtin::WebAssemblyStringToWtf16Array
            | builtin::WebAssemblyStringToWtf16ArrayShared
            | builtin::WebAssemblyStringFromCharCode
            | builtin::WebAssemblyStringFromCharCodeShared
            | builtin::WebAssemblyStringFromCodePoint
            | builtin::WebAssemblyStringFromCodePointShared
            | builtin::WebAssemblyStringCodePointAt
            | builtin::WebAssemblyStringCharCodeAt
            | builtin::WebAssemblyStringLength
            | builtin::WebAssemblyStringMeasureUtf8
            | builtin::WebAssemblyStringConcat
            | builtin::WebAssemblyStringSubstring
            | builtin::WebAssemblyStringEquals
            | builtin::WebAssemblyStringCompare
            | builtin::WebAssemblyConfigureAllPrototypes => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    JSBuiltinStateFlag::CoreJSLazy,
                );
            }
            builtin::WebAssemblySuspending => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    if !FlagValues::WASM_JITLESS.to_bool() {
                        JSBuiltinStateFlag::EnabledFlagDependent
                    } else {
                        JSBuiltinStateFlag::DisabledFlagDependent
                    },
                );
            }
            // Some Intl builtins are lazily instantiated.
            builtin::CollatorInternalCompare
            | builtin::DateTimeFormatInternalFormat
            | builtin::NumberFormatInternalFormatNumber
            | builtin::V8BreakIteratorInternalAdoptText
            | builtin::V8BreakIteratorInternalBreakType
            | builtin::V8BreakIteratorInternalCurrent
            | builtin::V8BreakIteratorInternalFirst
            | builtin::V8BreakIteratorInternalNext => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    JSBuiltinStateFlag::CoreJSLazy,
                );
            }
            //
            // Various feature-dependent builtins.
            //
            // --enable-experimental-regexp-engine
            builtin::RegExpPrototypeLinearGetter => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    if (*V8_FLAGS.p()).enable_experimental_regexp_engine.to_bool() {
                        JSBuiltinStateFlag::EnabledFlagDependent
                    } else {
                        JSBuiltinStateFlag::DisabledFlagDependent
                    },
                );
            }
            // --js-source-phase-imports
            builtin::IllegalInvocationThrower | builtin::AbstractModuleSourceToStringTag => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    if (*V8_FLAGS.p()).js_source_phase_imports.to_bool() {
                        JSBuiltinStateFlag::EnabledFlagDependent
                    } else {
                        JSBuiltinStateFlag::DisabledFlagDependent
                    },
                );
            }
            // --harmony-shadow-realm
            builtin::ShadowRealmConstructor
            | builtin::ShadowRealmPrototypeEvaluate
            | builtin::ShadowRealmPrototypeImportValue
            | builtin::ShadowRealmImportValueRejected => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    if (*V8_FLAGS.p()).harmony_shadow_realm.to_bool() {
                        JSBuiltinStateFlag::EnabledFlagDependent
                    } else {
                        JSBuiltinStateFlag::DisabledFlagDependent
                    },
                );
            }
            builtin::ShadowRealmImportValueFulfilled => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    if (*V8_FLAGS.p()).harmony_shadow_realm.to_bool() {
                        JSBuiltinStateFlag::EnabledFlagDependentLazy
                    } else {
                        JSBuiltinStateFlag::DisabledFlagDependentLazy
                    },
                );
            }
            // --js-iterator-sequencing:
            builtin::IteratorConcat => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    if (*V8_FLAGS.p()).js_iterator_sequencing.to_bool() {
                        JSBuiltinStateFlag::EnabledFlagDependent
                    } else {
                        JSBuiltinStateFlag::DisabledFlagDependent
                    },
                );
            }
            // --js-joint-iteration:
            builtin::IteratorZip | builtin::IteratorZipKeyed => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    if (*V8_FLAGS.p()).js_joint_iteration.to_bool() {
                        JSBuiltinStateFlag::EnabledFlagDependent
                    } else {
                        JSBuiltinStateFlag::DisabledFlagDependent
                    },
                );
            }
            // --js-immutable-arraybuffer
            builtin::ArrayBufferPrototypeGetImmutable
            | builtin::ArrayBufferPrototypeTransferToImmutable
            | builtin::ArrayBufferPrototypeSliceToImmutable => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    if (*V8_FLAGS.p()).js_immutable_arraybuffer.to_bool() {
                        JSBuiltinStateFlag::EnabledFlagDependent
                    } else {
                        JSBuiltinStateFlag::DisabledFlagDependent
                    },
                );
            }
            // --enable-queue-microtask
            builtin::GlobalQueueMicrotask => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    if (*V8_FLAGS.p()).enable_queue_microtask.to_bool() {
                        JSBuiltinStateFlag::EnabledFlagDependent
                    } else {
                        JSBuiltinStateFlag::DisabledFlagDependent
                    },
                );
            }
            // --js-iterator-join
            builtin::IteratorPrototypeJoin => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    if (*V8_FLAGS.p()).js_iterator_join.to_bool() {
                        JSBuiltinStateFlag::EnabledFlagDependent
                    } else {
                        JSBuiltinStateFlag::DisabledFlagDependent
                    },
                );
            }
            // --js-iterator-includes
            builtin::IteratorPrototypeIncludes => {
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    if (*V8_FLAGS.p()).js_iterator_includes.to_bool() {
                        JSBuiltinStateFlag::EnabledFlagDependent
                    } else {
                        JSBuiltinStateFlag::DisabledFlagDependent
                    },
                );
            }
            _ => {
                // Treat all other JS builtins as mandatory core JS language builtins.
                // This will allow us to detect optional builtins (because mandatory JS
                // builtins must be installed somewhere by default) and we allowlist only
                // them in this switch.
                return <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(
                    if Self::HasJSLinkage(builtin) {
                        JSBuiltinStateFlag::CoreJSMandatory
                    } else {
                        JSBuiltinStateFlag::DisabledNonJSBuiltin
                    },
                );
            }
        }
    }
}

#[cfg(feature = "v8")]
pub unsafe fn example_builtin_for_torque_function_pointer_type(function_pointer_type_id: usize) -> Builtin {
    match function_pointer_type_id {
        0 => builtin::LoadJoinElement_DictionaryElements_0,
        1 => builtin::LoadTypedElement_Int32Elements_0,
        2 => builtin::StoreTypedElementNumeric_Int32Elements_0,
        3 => builtin::StoreTypedElementJSAny_Int32Elements_0,
        4 => builtin::GenericArrayToReversed,
        5 => builtin::TestHelperPlus1,
        6 => builtin::WasmTraceGlobal,
        7 => builtin::CreateAsyncFromSyncIteratorBaseline,
        8 => builtin::Load_FastSmiElements_0,
        9 => builtin::Store_FastSmiElements_0,
        10 => builtin::Delete_FastSmiElements_0,
        _ => unreachable!(),
    }
}
