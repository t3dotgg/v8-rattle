// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-inl.h, src/builtins/builtins.cc, src/builtins/builtins.h

use crate::builtin_definitions::builtin;
use crate::imports::stdout;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::string::string;
use crate::src::base::bounds::base_IsInRange_T_T_T_20_45e13;
use crate::src::base::flags::{Flags, base_op_and_T_T_10d27};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::builtins::data_view_ops::ToString;
use crate::src::codegen::callable::Callable;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, InterpreterDispatchDescriptor, JSTrampolineDescriptor,
};
use crate::src::common::globals::{
    ArgvMode, ConvertReceiverMode, InterpreterPushArgsMode, JSParameterCount, OrdinaryToPrimitiveHint, SaveFPRegsMode,
    ToPrimitiveHint, TypeofMode, argv_mode, convert_receiver_mode, interpreter_push_args_mode,
    kDontAdaptArgumentsSentinel, ordinary_to_primitive_hint, save_fp_regs_mode, to_primitive_hint, typeof_mode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory_CodeBuilder;
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::logging::code_events::{Logger, log_event_listener_code_tag};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::type_hints::{
    STRING_ADD_CHECK_NONE, STRING_ADD_CONVERT_LEFT, STRING_ADD_CONVERT_RIGHT, StringAddFlags,
};
use crate::src::sandbox::code_entrypoint_tag::{CodeEntrypointTag, kBytecodeHandlerEntrypointTag, kJSEntrypointTag};
use crate::src::sandbox::code_sandboxing_mode::{CodeSandboxingMode, code_sandboxing_mode};
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData, OffHeapInstructionStream};
use crate::src::utils::utils::{BytecodeOffset, PrintF__IO_FILE_ptr};

impl Builtins {
    ///
    /// Convenience wrappers.
    ///
    #[inline]
    pub unsafe fn RecordWrite(fp_mode: SaveFPRegsMode) -> Builtin {
        match fp_mode {
            save_fp_regs_mode::kIgnore => return builtin::RecordWriteIgnoreFP,
            save_fp_regs_mode::kSave => return builtin::RecordWriteSaveFP,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TrustedPointerBarrier(fp_mode: SaveFPRegsMode) -> Builtin {
        match fp_mode {
            save_fp_regs_mode::kIgnore => return builtin::TrustedPointerBarrierIgnoreFP,
            save_fp_regs_mode::kSave => return builtin::TrustedPointerBarrierSaveFP,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn EphemeronKeyBarrier(fp_mode: SaveFPRegsMode) -> Builtin {
        match fp_mode {
            save_fp_regs_mode::kIgnore => return builtin::EphemeronKeyBarrierIgnoreFP,
            save_fp_regs_mode::kSave => return builtin::EphemeronKeyBarrierSaveFP,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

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
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn CallFunction(mode: ConvertReceiverMode) -> Builtin {
        match mode {
            convert_receiver_mode::kNullOrUndefined => return builtin::CallFunction_ReceiverIsNullOrUndefined,
            convert_receiver_mode::kNotNullOrUndefined => return builtin::CallFunction_ReceiverIsNotNullOrUndefined,
            convert_receiver_mode::kAny => return builtin::CallFunction_ReceiverIsAny,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Call(mode: ConvertReceiverMode) -> Builtin {
        match mode {
            convert_receiver_mode::kNullOrUndefined => return builtin::Call_ReceiverIsNullOrUndefined,
            convert_receiver_mode::kNotNullOrUndefined => return builtin::Call_ReceiverIsNotNullOrUndefined,
            convert_receiver_mode::kAny => return builtin::Call_ReceiverIsAny,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn NonPrimitiveToPrimitive(hint: ToPrimitiveHint) -> Builtin {
        match hint {
            to_primitive_hint::kDefault => return builtin::NonPrimitiveToPrimitive_Default,
            to_primitive_hint::kNumber => return builtin::NonPrimitiveToPrimitive_Number,
            to_primitive_hint::kString => return builtin::NonPrimitiveToPrimitive_String,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn OrdinaryToPrimitive(hint: OrdinaryToPrimitiveHint) -> Builtin {
        match hint {
            ordinary_to_primitive_hint::kNumber => return builtin::OrdinaryToPrimitive_Number,
            ordinary_to_primitive_hint::kString => return builtin::OrdinaryToPrimitive_String,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn StringAdd(flags: StringAddFlags) -> Builtin {
        match flags {
            STRING_ADD_CHECK_NONE => return builtin::StringAdd_NoMapCheck,
            STRING_ADD_CONVERT_LEFT => return builtin::StringAddConvertLeft,
            STRING_ADD_CONVERT_RIGHT => return builtin::StringAddConvertRight,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn LoadGlobalIC(typeof_mode: TypeofMode) -> Builtin {
        if typeof_mode == typeof_mode::kNotInside {
            builtin::LoadGlobalICTrampoline
        } else {
            builtin::LoadGlobalICInsideTypeofTrampoline
        }
    }

    #[inline]
    pub unsafe fn LoadGlobalICInOptimizedCode(typeof_mode: TypeofMode) -> Builtin {
        if typeof_mode == typeof_mode::kNotInside { builtin::LoadGlobalIC } else { builtin::LoadGlobalICInsideTypeof }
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
        if rs == 1 && am == argv_mode::kStack && !be {
            return builtin::CEntry_Return1_ArgvOnStack_NoBuiltinExit;
        } else if rs == 1 && am == argv_mode::kStack && be {
            return builtin::CEntry_Return1_ArgvOnStack_BuiltinExit;
        } else if rs == 1 && am == argv_mode::kRegister && !be {
            return builtin::CEntry_Return1_ArgvInRegister_NoBuiltinExit;
        } else if rs == 2 && am == argv_mode::kStack && !be {
            return builtin::CEntry_Return2_ArgvOnStack_NoBuiltinExit;
        } else if rs == 2 && am == argv_mode::kRegister && !be {
            return builtin::CEntry_Return2_ArgvInRegister_NoBuiltinExit;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn RuntimeCEntry(result_size: i32, switch_to_central_stack: bool) -> Builtin {
        Self::CEntry(result_size, argv_mode::kStack, false, switch_to_central_stack)
    }

    #[inline]
    pub unsafe fn InterpreterCEntry(result_size: i32) -> Builtin {
        Self::CEntry(result_size, argv_mode::kRegister, false, false)
    }

    #[inline]
    pub unsafe fn InterpreterPushArgsThenCall(
        receiver_mode: ConvertReceiverMode,
        mode: InterpreterPushArgsMode,
    ) -> Builtin {
        match mode {
            interpreter_push_args_mode::kArrayFunction => {
                // There is no special-case handling of calls to Array. They will all go
                // through the kOther case below.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            interpreter_push_args_mode::kWithFinalSpread => return builtin::InterpreterPushArgsThenCallWithFinalSpread,
            interpreter_push_args_mode::kOther => match receiver_mode {
                convert_receiver_mode::kNullOrUndefined => return builtin::InterpreterPushUndefinedAndArgsThenCall,
                convert_receiver_mode::kNotNullOrUndefined | convert_receiver_mode::kAny => {
                    return builtin::InterpreterPushArgsThenCall;
                }
                _ => {}
            },
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn InterpreterPushArgsThenConstruct(mode: InterpreterPushArgsMode) -> Builtin {
        match mode {
            interpreter_push_args_mode::kArrayFunction => {
                return builtin::InterpreterPushArgsThenConstructArrayFunction;
            }
            interpreter_push_args_mode::kWithFinalSpread => {
                return builtin::InterpreterPushArgsThenConstructWithFinalSpread;
            }
            interpreter_push_args_mode::kOther => return builtin::InterpreterPushArgsThenConstruct,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Loads the builtin's entry (start of instruction stream) from the isolate's
    /// builtin_entry_table, initialized earlier via {InitializeIsolateDataTables}.
    #[inline]
    pub unsafe fn EntryOf(builtin: Builtin, isolate: *mut Isolate) -> usize {
        // We don't use the isolate-specific copy of the WasmToJS wrapper; use
        // EmbeddedEntryOf() instead to get the isolate-independent copy.
        *Isolate::builtin_entry_table(isolate).offset(Self::ToInt(builtin) as isize)
    }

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
        rt::check!(Self::HasJSLinkage(builtin), V8_Fatal, c"HasJSLinkage(builtin)");
        // TODO(saelo): consider merging GetFormalParameterCount and
        // GetStackParameterCount into a single function.
        let kind = Self::KindOf(builtin);
        if kind == Self::TFJ_TSA || kind == Self::TFJ {
            Self::GetStackParameterCount(builtin)
        } else if kind == Self::ASM || kind == Self::TFC {
            // WasmResume and WasmReject have fixed stack cleanup for the receiver and
            // one explicit argument.
            if builtin == builtin::WasmResume || builtin == builtin::WasmReject {
                return JSParameterCount(1);
            }
            // Other ASM and TFC builtins with JS linkage are varargs builtins. This is
            // verified in CheckFormalParameterCount.
            kDontAdaptArgumentsSentinel as i32
        } else if kind == Self::CPP {
            crate::builtin_table::ParameterCount(builtin)
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }

    /// Returns true for disabled builtins with JS linkage (all non-JS builtins
    /// are considered enabled).
    #[inline]
    pub unsafe fn IsDisabled(builtin: Builtin) -> bool {
        let flags = Self::GetJSBuiltinState(builtin);
        if base_op_and_T_T_10d27(flags, builtins_js_builtin_state_flag::kNonJSLinkage).base_op_lnot_const_daed5()
            && base_op_and_T_T_10d27(flags, builtins_js_builtin_state_flag::kEnabled).base_op_lnot_const_daed5()
        {
            return true;
        }
        false
    }

    /// Returns true if given builtin is a JS trampoline builtin - the builtin
    /// that can be installed into JSFunction as a code object. Note, that
    /// for example tiering trampoines are not allowed to be installed into
    /// JSFunctions. This predicate is used as an allow-list of cases where
    /// a signature mismatch is allowed. See JSDispatchTable::IsCompatibleCode().
    #[inline]
    pub unsafe fn IsJSTrampoline(builtin: Builtin) -> bool {
        let mut is_js_trampoline = false;
        // This allow list is the same as "GetJSBuiltinState() & kCoreV8JSTrampoline"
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
        if base_op_and_T_T_10d27(flags, builtins_js_builtin_state_flag::kEnabled).to_i32() != 0
            && base_op_and_T_T_10d27(flags, builtins_js_builtin_state_flag::kCoreV8JSTrampoline)
                .base_op_lnot_const_daed5()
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
    /// This is a similar to JSDispatchTable::IsCompatibleCode(..) but for
    /// builtins.
    /// LINT.IfChange(IsCompatibleJSBuiltin)
    /// static
    #[inline]
    pub unsafe fn IsCompatibleJSBuiltin(builtin: Builtin, parameter_count: u16) -> bool {
        parameter_count as i32 == Self::GetFormalParameterCount(builtin) && Self::IsEnabledAndNotJSTrampoline(builtin)
    }

    pub unsafe fn GetContinuationBytecodeOffset(builtin: Builtin) -> BytecodeOffset {
        BytecodeOffset::new(BytecodeOffset::kFirstBuiltinContinuationId.wrapping_add(Self::ToInt(builtin)))
    }

    pub unsafe fn GetBuiltinFromBytecodeOffset(id: BytecodeOffset) -> Builtin {
        let builtin = Self::FromInt(id.ToInt().wrapping_sub(BytecodeOffset::kFirstBuiltinContinuationId));
        builtin
    }

    pub unsafe fn TearDown(this: *mut Self) { (*this).initialized_ = false; }

    /// Disassembler support.
    pub unsafe fn Lookup(this: *mut Self, pc: usize) -> *const i8 {
        // Off-heap pc's can be looked up through binary search.
        let builtin = OffHeapInstructionStream::TryLookupCode((*this).isolate_, pc);
        if Self::IsBuiltinId_Builtin(builtin) {
            return Self::name(builtin);
        }
        // May be called during initialization (disassembler).
        if !(*this).initialized_ {
            return std::ptr::null::<i8>();
        }
        let mut builtin_ix = Self::kFirst;
        while builtin_ix <= Self::kLast {
            if Code::contains(Self::code(this, builtin_ix).op_arrow(), (*this).isolate_, pc) {
                return Self::name(builtin_ix);
            }
            op_inc(&raw mut builtin_ix);
        }
        std::ptr::null::<i8>()
    }

    /// Returns given builtin's slot in the main builtin table.
    pub unsafe fn builtin_slot(this: *mut Self, builtin: Builtin) -> FullObjectSlot {
        let location = Isolate::builtin_table((*this).isolate_).offset(Self::ToInt(builtin) as isize);
        FullObjectSlot::new_usize_ptr(location)
    }

    /// Returns given builtin's slot in the tier0 builtin table.
    pub unsafe fn builtin_tier0_slot(this: *mut Self, builtin: Builtin) -> FullObjectSlot {
        let location = Isolate::builtin_tier0_table((*this).isolate_).offset(Self::ToInt(builtin) as isize);
        FullObjectSlot::new_usize_ptr(location)
    }

    /// Used by CreateOffHeapTrampolines in isolate.cc.
    pub unsafe fn set_code(this: *mut Self, builtin: Builtin, code: internal_Tagged_c3d49<Code, Tagged_HeapObject>) {
        // The given builtin may be uninitialized thus we cannot check its type here.
        *Isolate::builtin_table((*this).isolate_).offset(Self::ToInt(builtin) as isize) = code.base.base.ptr();
    }

    pub unsafe fn code(this: *mut Self, builtin: Builtin) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
        let ptr = *Isolate::builtin_table((*this).isolate_).offset(Self::ToInt(builtin) as isize);
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<Code>(
            Tagged_Object::new_usize(ptr),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn code_handle(this: *mut Self, builtin: Builtin) -> Handle<Code> {
        let location = Isolate::builtin_table((*this).isolate_).offset(Self::ToInt(builtin) as isize);
        Handle::<Code>::new_usize_ptr(location)
    }

    pub unsafe fn GetStackParameterCount(builtin: Builtin) -> i32 { crate::builtin_table::ParameterCount(builtin) }

    /// Checks that the formal parameter count specified in CPP macro matches
    /// the value set in SharedFunctionInfo.
    pub unsafe fn CheckFormalParameterCount(
        builtin: Builtin,
        function_length: i32,
        formal_parameter_count_with_receiver: i32,
    ) -> bool {
        if !Self::IsBuiltinId_Builtin(builtin) {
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
        Self::CallInterfaceDescriptorFor(builtin).op_eq(JSTrampolineDescriptor::new().base.base.base)
    }

    pub unsafe fn name(builtin: Builtin) -> *const i8 { crate::builtin_table::Name(builtin) }

    pub unsafe fn NameForStackTrace(isolate: *mut Isolate, builtin: Builtin) -> *const i8 {
        // Most builtins are never shown in stack traces. Those that are exposed
        // to JavaScript get their name from the object referring to them. Here
        // we only support a few internal builtins that have special reasons for
        // being shown on stack traces:
        // - builtins that are allowlisted in {StubFrame::Summarize}.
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
                let op = Isolate::error_message_param(isolate);
                ToString(op)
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
            PrintF__IO_FILE_ptr(
                *stdout.p(),
                c"%s Builtin, %s, %d\n".as_ptr(),
                rt::va!(kind, builtin_name, Code::instruction_size(code.op_arrow())),
            );
            op_inc(&raw mut builtin);
        }
    }

    /// Returns the C++ entry point for builtins implemented in C++, and the null
    /// Address otherwise.
    pub unsafe fn CppEntryOf(builtin: Builtin) -> usize { crate::builtin_table::CppEntry(builtin) }

    pub unsafe fn EmbeddedEntryOf(builtin: Builtin) -> usize {
        EmbeddedData::InstructionStartOf(&EmbeddedData::FromBlob(), builtin)
    }

    /// True, iff the given code object is a builtin. Note that this does not
    /// necessarily mean that its kind is InstructionStream::BUILTIN.
    pub unsafe fn IsBuiltin(code: internal_Tagged_c3d49<Code, Tagged_HeapObject>) -> bool {
        Self::IsBuiltinId_Builtin(Code::builtin_id(code.op_arrow()))
    }

    /// As above, but safe to access off the main thread since the check is done
    /// by handle location. Similar to Heap::IsRootHandle.
    pub unsafe fn IsBuiltinHandle(this: *const Self, maybe_code: Handle<HeapObject>, builtin: *mut Builtin) -> bool {
        let handle_location = maybe_code.base.location();
        let builtins_table = Isolate::builtin_table((*this).isolate_);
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
    pub unsafe fn IsIsolateIndependentBuiltin(code: internal_Tagged_c3d49<Code, Tagged_HeapObject>) -> bool {
        let builtin = Code::builtin_id(code.op_arrow());
        Self::IsBuiltinId_Builtin(builtin) && Self::IsIsolateIndependent(builtin)
    }

    pub unsafe fn InitializeIsolateDataTables(isolate: *mut Isolate) {
        let embedded_data = EmbeddedData::FromBlob_Isolate_ptr(isolate);
        let isolate_data = Isolate::isolate_data(isolate);
        // The entry table.
        let mut i = Self::kFirst;
        while i <= Self::kLast {
            let builtin_id = i;
            *IsolateData::builtin_entry_table(isolate_data).offset(Self::ToInt(i) as isize) =
                EmbeddedData::InstructionStartOf(&raw const embedded_data, builtin_id);
            op_inc(&raw mut i);
        }
        // T0 tables.
        let mut i = Self::kFirst;
        while i <= Self::kLastTier0 {
            let ii = Self::ToInt(i);
            *IsolateData::builtin_tier0_entry_table(isolate_data).offset(ii as isize) =
                *IsolateData::builtin_entry_table(isolate_data).offset(ii as isize);
            *IsolateData::builtin_tier0_table(isolate_data).offset(ii as isize) =
                *IsolateData::builtin_table(isolate_data).offset(ii as isize);
            op_inc(&raw mut i);
        }
    }

    /// Emits a CodeCreateEvent for every builtin.
    pub unsafe fn EmitCodeCreateEvents(isolate: *mut Isolate) {
        if !Isolate::IsLoggingCodeCreation(isolate) {
            return;
        }
        let builtins = Isolate::builtin_table(isolate);
        let mut i: i32 = 0;
        let _scope = rt::scoped(HandleScope::new(isolate));
        while i < Self::ToInt(builtin::FirstBytecodeHandler) {
            let builtin_code = DirectHandle::<Code>::FromSlot(builtins.offset(i as isize));
            let code = internal_Cast_T_SourceLocation_520_cef79::<Code, AbstractCode>(
                builtin_code,
                SourceLocation::CurrentIfDebug(),
            );
            Logger::CodeCreateEvent(
                Isolate::logger(isolate),
                log_event_listener_code_tag::kBuiltin,
                code,
                Self::name(Self::FromInt(i)),
            );
            i = i.wrapping_add(1);
        }
        while i < crate::builtin_definitions::COUNT {
            let builtin_code = DirectHandle::<Code>::FromSlot(builtins.offset(i as isize));
            let code = internal_Cast_T_SourceLocation_520_cef79::<Code, AbstractCode>(
                builtin_code,
                SourceLocation::CurrentIfDebug(),
            );
            let bytecode = crate::builtin_table::BytecodeOf(Self::FromInt(i));
            let scale = crate::builtin_table::OperandScaleOf(Self::FromInt(i));
            {
                rt::temp!(t_1, string);
                Logger::CodeCreateEvent(
                    Isolate::logger(isolate),
                    log_event_listener_code_tag::kBytecodeHandler,
                    code,
                    string::__Cr_c_str_const_e0295({
                        Bytecodes::ToString_OperandScale(t_1.p(), bytecode, scale, c".".as_ptr());
                        t_1.live()
                    }),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    /// Creates a copy of InterpreterEntryTrampolineForProfiling in the code space.
    pub unsafe fn CreateInterpreterEntryTrampolineForProfiling(isolate: *mut Isolate) -> DirectHandle<Code> {
        let code = Self::code(Isolate::builtins(isolate), builtin::InterpreterEntryTrampolineForProfiling);
        let mut desc = CodeDesc::new();
        desc.buffer = Code::instruction_start(code.op_arrow()) as *mut u8;
        let instruction_size = Code::instruction_size(code.op_arrow());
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
            rt::local!(t_1, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_1, isolate, &raw const desc, code_kind::BUILTIN);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(
                Factory_CodeBuilder::set_builtin(t_1, builtin::InterpreterEntryTrampoline),
            ))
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
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn IsCpp(builtin: Builtin) -> bool { Self::KindOf(builtin) == Self::CPP }

    pub unsafe fn EntrypointTagFor(builtin: Builtin) -> CodeEntrypointTag {
        let kind = Self::KindOf(builtin);
        match kind {
            Self::CPP | Self::TFJ_TSA | Self::TFJ => return kJSEntrypointTag,
            Self::BCH_TSA | Self::BCH => return kBytecodeHandlerEntrypointTag,
            Self::TFC | Self::TFC_TSA | Self::TFS | Self::TFH | Self::ASM => {
                return Self::CallInterfaceDescriptorFor(builtin).tag();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Returns the sandboxing mode of the given builtin.
    ///
    /// Note that this indicates the sandboxing mode that the builtin expects at
    /// the start of its execution (in a sense part of its calling convention).
    /// Some builtins change the sandboxing mode (for example, JSEntry expects to
    /// be invoked in unsandboxed execution mode, then transitions into sandboxed
    /// execution mode), which is not represented here.
    pub unsafe fn SandboxingModeOf(builtin: Builtin) -> CodeSandboxingMode {
        let kind = Self::KindOf(builtin);
        match kind {
            Self::CPP => {
                // CPP builtins are invoked in sandboxed execution mode, but the CEntry
                // trampoline will exit sandboxed mode before calling the actual C++ code.
                // TODO(422994386): investigate running the C++ code in sandboxed mode.
                return code_sandboxing_mode::kSandboxed;
            }
            Self::TFJ_TSA | Self::TFJ => {
                // All builtins with JS linkage run sandboxed.
                return code_sandboxing_mode::kSandboxed;
            }
            Self::TFH | Self::BCH_TSA | Self::BCH => {
                // Bytecode handlers and inline caches run sandboxed.
                return code_sandboxing_mode::kSandboxed;
            }
            Self::TFS => {
                match builtin {
                    // Microtask-related builtins run in privileged mode as they need write
                    // access to the MicrotaskQueue object.
                    builtin::EnqueueMicrotask => return code_sandboxing_mode::kUnsandboxed,
                    _ => return code_sandboxing_mode::kSandboxed,
                }
            }
            Self::TFC_TSA | Self::TFC | Self::ASM => {
                return Self::CallInterfaceDescriptorFor(builtin).sandboxing_mode();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn AllowDynamicFunction(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        target_global_proxy: DirectHandle<JSObject>,
    ) -> bool {
        if (*v8_flags.p()).allow_unsafe_function_constructor.to_bool() {
            return true;
        }
        let impl_ = Isolate::handle_scope_implementer(isolate);
        let responsible_context = HandleScopeImplementer::LastEnteredContext(impl_);
        // TODO(verwaest): Remove this.
        if responsible_context.is_null() {
            return true;
        }
        if responsible_context
            .internal_op_deref_const_6bcd5()
            .base
            .base
            .op_eq::<1>(JSFunction::context(target.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base)
        {
            return true;
        }
        Isolate::MayAccess(isolate, responsible_context, target_global_proxy)
    }

    pub unsafe fn GetJSBuiltinState(builtin: Builtin) -> Flags<i32, i32> {
        if crate::builtin_table::IsTemporal(builtin) {
            return Flags::<i32, i32>::base_new_T_a7beb(if (*v8_flags.p()).harmony_temporal.to_bool() {
                builtins_js_builtin_state_flag::kEnabledFlagDependentLazy
            } else {
                builtins_js_builtin_state_flag::kDisabledFlagDependentLazy
            });
        }
        match builtin {
            builtin::ConstructFunction => {
                // Technically ConstructFunction belongs in the section below (helper
                // builtin with JS calling convention never supposed to be called directly
                // from user JS code).
                // We classify it as (unconditionally) flag dependent just for testing.
                // See test/mjsunit/sandbox/regress/regress-435630464-disabled.js
                Flags::<i32, i32>::base_new_T_a7beb(builtins_js_builtin_state_flag::kDisabledFlagDependent)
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
                Flags::<i32, i32>::base_new_T_a7beb(builtins_js_builtin_state_flag::kDisabledJSBuiltin)
            }
            // These builtins with JS calling convention are not JS language builtins
            // but are allowed to be installed into JSFunctions.
            builtin::CompileLazy
            | builtin::DebugBreakTrampoline
            | builtin::HandleApiCallOrConstruct
            | builtin::InterpreterEntryTrampoline => {
                Flags::<i32, i32>::base_new_T_a7beb(builtins_js_builtin_state_flag::kJSTrampoline)
            }
            // This is rather not a JS trampoline but a crash pad which is allowed
            // to be installed into any JSFunction because it doesn't return.
            builtin::Illegal => Flags::<i32, i32>::base_new_T_a7beb(builtins_js_builtin_state_flag::kJSTrampoline),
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
            | builtin::ProxyRevoke => Flags::<i32, i32>::base_new_T_a7beb(builtins_js_builtin_state_flag::kCoreJSLazy),
            // These builtins with JS calling convention are not JS language builtins
            // but are allowed to be installed into JSFunctions.
            builtin::JSToWasmWrapper | builtin::WasmPromising | builtin::WasmStressSwitch => {
                Flags::<i32, i32>::base_new_T_a7beb(builtins_js_builtin_state_flag::kJSTrampoline)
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
                Flags::<i32, i32>::base_new_T_a7beb(builtins_js_builtin_state_flag::kCoreJSLazy)
            }
            builtin::WebAssemblySuspending => {
                Flags::<i32, i32>::base_new_T_a7beb(if !FlagValues::wasm_jitless.to_bool() {
                    builtins_js_builtin_state_flag::kEnabledFlagDependent
                } else {
                    builtins_js_builtin_state_flag::kDisabledFlagDependent
                })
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
                Flags::<i32, i32>::base_new_T_a7beb(builtins_js_builtin_state_flag::kCoreJSLazy)
            }
            //
            // Various feature-dependent builtins.
            //
            // --enable-experimental-regexp-engine
            builtin::RegExpPrototypeLinearGetter => {
                Flags::<i32, i32>::base_new_T_a7beb(if (*v8_flags.p()).enable_experimental_regexp_engine.to_bool() {
                    builtins_js_builtin_state_flag::kEnabledFlagDependent
                } else {
                    builtins_js_builtin_state_flag::kDisabledFlagDependent
                })
            }
            // --js-source-phase-imports
            builtin::IllegalInvocationThrower | builtin::AbstractModuleSourceToStringTag => {
                Flags::<i32, i32>::base_new_T_a7beb(if (*v8_flags.p()).js_source_phase_imports.to_bool() {
                    builtins_js_builtin_state_flag::kEnabledFlagDependent
                } else {
                    builtins_js_builtin_state_flag::kDisabledFlagDependent
                })
            }
            // --harmony-shadow-realm
            builtin::ShadowRealmConstructor
            | builtin::ShadowRealmPrototypeEvaluate
            | builtin::ShadowRealmPrototypeImportValue
            | builtin::ShadowRealmImportValueRejected => {
                Flags::<i32, i32>::base_new_T_a7beb(if (*v8_flags.p()).harmony_shadow_realm.to_bool() {
                    builtins_js_builtin_state_flag::kEnabledFlagDependent
                } else {
                    builtins_js_builtin_state_flag::kDisabledFlagDependent
                })
            }
            builtin::ShadowRealmImportValueFulfilled => {
                Flags::<i32, i32>::base_new_T_a7beb(if (*v8_flags.p()).harmony_shadow_realm.to_bool() {
                    builtins_js_builtin_state_flag::kEnabledFlagDependentLazy
                } else {
                    builtins_js_builtin_state_flag::kDisabledFlagDependentLazy
                })
            }
            // --js-iterator-sequencing:
            builtin::IteratorConcat => {
                Flags::<i32, i32>::base_new_T_a7beb(if (*v8_flags.p()).js_iterator_sequencing.to_bool() {
                    builtins_js_builtin_state_flag::kEnabledFlagDependent
                } else {
                    builtins_js_builtin_state_flag::kDisabledFlagDependent
                })
            }
            // --js-joint-iteration:
            builtin::IteratorZip | builtin::IteratorZipKeyed => {
                Flags::<i32, i32>::base_new_T_a7beb(if (*v8_flags.p()).js_joint_iteration.to_bool() {
                    builtins_js_builtin_state_flag::kEnabledFlagDependent
                } else {
                    builtins_js_builtin_state_flag::kDisabledFlagDependent
                })
            }
            // --js-immutable-arraybuffer
            builtin::ArrayBufferPrototypeGetImmutable
            | builtin::ArrayBufferPrototypeTransferToImmutable
            | builtin::ArrayBufferPrototypeSliceToImmutable => {
                Flags::<i32, i32>::base_new_T_a7beb(if (*v8_flags.p()).js_immutable_arraybuffer.to_bool() {
                    builtins_js_builtin_state_flag::kEnabledFlagDependent
                } else {
                    builtins_js_builtin_state_flag::kDisabledFlagDependent
                })
            }
            // --enable-queue-microtask
            builtin::GlobalQueueMicrotask => {
                Flags::<i32, i32>::base_new_T_a7beb(if (*v8_flags.p()).enable_queue_microtask.to_bool() {
                    builtins_js_builtin_state_flag::kEnabledFlagDependent
                } else {
                    builtins_js_builtin_state_flag::kDisabledFlagDependent
                })
            }
            // --js-iterator-join
            builtin::IteratorPrototypeJoin => {
                Flags::<i32, i32>::base_new_T_a7beb(if (*v8_flags.p()).js_iterator_join.to_bool() {
                    builtins_js_builtin_state_flag::kEnabledFlagDependent
                } else {
                    builtins_js_builtin_state_flag::kDisabledFlagDependent
                })
            }
            // --js-iterator-includes
            builtin::IteratorPrototypeIncludes => {
                Flags::<i32, i32>::base_new_T_a7beb(if (*v8_flags.p()).js_iterator_includes.to_bool() {
                    builtins_js_builtin_state_flag::kEnabledFlagDependent
                } else {
                    builtins_js_builtin_state_flag::kDisabledFlagDependent
                })
            }
            _ => {
                // Treat all other JS builtins as mandatory core JS language builtins.
                // This will allow us to detect optional builtins (because mandatory JS
                // builtins must be installed somewhere by default) and we allowlist only
                // them in this switch.
                Flags::<i32, i32>::base_new_T_a7beb(if Self::HasJSLinkage(builtin) {
                    builtins_js_builtin_state_flag::kCoreJSMandatory
                } else {
                    builtins_js_builtin_state_flag::kDisabledNonJSBuiltin
                })
            }
        }
    }
}

pub unsafe fn ExampleBuiltinForTorqueFunctionPointerType(function_pointer_type_id: usize) -> Builtin {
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
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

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

pub type Builtin = i32;

pub type TieringBuiltin = i32;
pub mod tiering_builtin {
    pub const kStartMaglevOptimizeJob: i32 = 107;
    pub const kOptimizeMaglevEager: i32 = 108;
    pub const kStartTurbofanOptimizeJob: i32 = 109;
    pub const kOptimizeTurbofanEager: i32 = 110;
    pub const kFunctionLogNextExecution: i32 = 111;
    pub const kMarkReoptimizeLazyDeoptimized: i32 = 112;
    pub const kMarkLazyDeoptimized: i32 = 113;
    pub const kMarkFlushed: i32 = 114;
}

#[inline(always)]
pub unsafe fn op_lt(a: Builtin, b: Builtin) -> bool { a < b }

#[inline(always)]
pub unsafe fn op_inc(builtin: *mut Builtin) -> Builtin {
    *builtin = (*builtin).wrapping_add(1);
    *builtin
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtins {
    pub isolate_: *mut Isolate,
    pub initialized_: bool,
    /// Stores the offset of exception handler entry point (the handler_entry
    /// label) in JSEntry and its variants. It's used to generate the handler table
    /// during codegen (mksnapshot-only).
    pub js_entry_handler_offset_: i32,
    /// Do the same for the JSPI prompt, which catches uncaught exceptions and
    /// rejects the corresponding promise.
    pub jspi_prompt_handler_offset_: i32,
}

impl Builtins {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { isolate_: isolate, initialized_: false, js_entry_handler_offset_: 0, jspi_prompt_handler_offset_: 0 }
    }

    pub const kCodeObjectsAreInROSpace: bool = true;

    pub const kFirst: Builtin = 0;

    pub const kLast: Builtin = crate::builtin_definitions::COUNT - 1;

    pub const kLastTier0: Builtin = crate::builtin_definitions::TIER0_COUNT - 1;

    #[inline]
    pub unsafe fn IsBuiltinId_Builtin(builtin: Builtin) -> bool { builtin != builtin::NoBuiltinId }

    #[inline]
    pub unsafe fn IsBuiltinId(maybe_id: i32) -> bool { (maybe_id as u32) < crate::builtin_definitions::COUNT as u32 }

    #[inline]
    pub unsafe fn IsTier0(builtin: Builtin) -> bool {
        builtin <= Self::kLastTier0 && Self::IsBuiltinId_Builtin(builtin)
    }

    #[inline]
    pub unsafe fn FromInt(id: i32) -> Builtin { id }

    #[inline]
    pub unsafe fn ToInt(id: Builtin) -> i32 { id }
}

/// The different builtin kinds are documented in builtins-definitions.h.
pub type Builtins_Kind = u32;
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

    /// True, iff the given builtin contains no isolate-specific code and can be
    /// embedded into the binary.
    pub const kAllBuiltinsAreIsolateIndependent: bool = true;

    #[inline]
    pub unsafe fn IsIsolateIndependent(builtin: Builtin) -> bool { Self::kAllBuiltinsAreIsolateIndependent }

    /// Used by SetupIsolateDelegate and Deserializer.
    #[inline]
    pub unsafe fn MarkInitialized(this: *mut Self) { (*this).initialized_ = true; }

    #[inline]
    pub unsafe fn js_entry_handler_offset(this: *const Self) -> i32 { (*this).js_entry_handler_offset_ }

    #[inline]
    pub unsafe fn jspi_prompt_handler_offset(this: *const Self) -> i32 { (*this).jspi_prompt_handler_offset_ }

    #[inline]
    pub unsafe fn SetJSEntryHandlerOffset(this: *mut Self, offset: i32) {
        // Check the stored offset is either uninitialized or unchanged (we
        // generate multiple variants of this builtin but they should all have the
        // same handler offset).
        rt::check!(
            (*this).js_entry_handler_offset_ == 0 || (*this).js_entry_handler_offset_ == offset,
            V8_Fatal,
            c"js_entry_handler_offset_ == 0 || js_entry_handler_offset_ == offset"
        );
        (*this).js_entry_handler_offset_ = offset;
    }

    #[inline]
    pub unsafe fn SetJSPIPromptHandlerOffset(this: *mut Self, offset: i32) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf((*this).jspi_prompt_handler_offset_, 0);
        rt::check!(_cmp, V8_Fatal, c"jspi_prompt_handler_offset_ == 0");
        (*this).jspi_prompt_handler_offset_ = offset;
    }
}

/// Public for ia32-specific helper.
pub type Builtins_ForwardWhichFrame = i32;
pub mod builtins_forward_which_frame {
    pub const kCurrentFrame: i32 = 0;
    pub const kParentFrame: i32 = 1;
}

/// Flags describing properties of a builtin with JS calling convention.
/// Builtins with non-JS linkage have kDisabledNonJSBuiltin flags.
///
/// This machinery is used by V8 Sandbox to ensure that builtins that belong
/// to disabled features can't be made callable (i.e. can't be installed
/// into a JSFunction).
pub type Builtins_JSBuiltinStateFlag = i32;
pub mod builtins_js_builtin_state_flag {
    pub const kNone: i32 = 0;
    /// Builtin is allowed to be installed as Code object into a JSFunction:
    ///  - it has a JS calling convention,
    ///  - it's an entry point builtin and not an arbitrary helper builtin that
    ///    has JS calling convention for convenience.
    pub const kEnabled: i32 = 1 << 0;
    /// Builtin represents some JS trampoline builtin that can be set as a
    /// JSFunction's code (for example, CompileLazy). It might or might not
    /// be currently used.
    pub const kCoreV8JSTrampoline: i32 = 1 << 1;
    /// The builtin belongs to a JS language feature that's always available,
    /// i.e. the builtin must be installed in some JSFunction by default.
    /// For example, ArrayPrototypePush or StringPrototypeConcat.
    pub const kCoreJS: i32 = 1 << 2;
    /// The builtin belongs to a feature that's enabled by a runtime flag,
    /// unlike core JS language builtins which are always available.
    pub const kFlagDependent: i32 = 1 << 3;
    /// The builtin might belong either to core JS language feature or to
    /// to a feature behind runtime flag but in either case it's is installed
    /// to JSFunctions lazily. This means that there might be no JSFunction
    /// instances with this builtin in the heap even though the corresponding
    /// JS feature is enabled.
    /// For example, V8 lazily creates JSFunctions with
    /// AsyncGeneratorAwaitResolveClosure and AsyncGeneratorAwaitRejectClosure
    /// builtins as a part of AsyncGeneratorAwait logic, see
    /// AsyncGeneratorBuiltinsAssembler::AsyncGeneratorAwait().
    pub const kLazy: i32 = 1 << 4;
    /// Builtin has non-JS linkage. State of this flag must be equivalent to
    /// (!HasJSLinkage(..)) predicate.
    pub const kNonJSLinkage: i32 = 1 << 5;
    /// Common combinations.
    pub const kJSTrampoline: i32 = kEnabled | kCoreV8JSTrampoline;
    pub const kCoreJSMandatory: i32 = kEnabled | kCoreJS;
    pub const kCoreJSLazy: i32 = kEnabled | kCoreJS | kLazy;
    pub const kDisabledJSBuiltin: i32 = kNone;
    pub const kDisabledNonJSBuiltin: i32 = kNonJSLinkage;
    pub const kEnabledFlagDependent: i32 = kEnabled | kFlagDependent;
    pub const kDisabledFlagDependent: i32 = kFlagDependent;
    pub const kEnabledFlagDependentLazy: i32 = kEnabled | kFlagDependent | kLazy;
    pub const kDisabledFlagDependentLazy: i32 = kFlagDependent | kLazy;
}

pub type Builtins_CallOrConstructMode = i32;
pub mod builtins_call_or_construct_mode {
    pub const kCall: i32 = 0;
    pub const kConstruct: i32 = 1;
}

pub type Builtins_InterpreterEntryTrampolineMode = i32;
pub mod builtins_interpreter_entry_trampoline_mode {
    /// The version of InterpreterEntryTrampoline used by default.
    pub const kDefault: i32 = 0;
    /// The position independent version of InterpreterEntryTrampoline used as
    /// a template to create copies of the builtin at runtime. The copies are
    /// used to create better profiling information for ticks in bytecode
    /// execution. See v8_flags.interpreted_frames_native_stack for details.
    pub const kForProfiling: i32 = 1;
}

#[inline(always)]
pub unsafe fn IsInterpreterTrampolineBuiltin(builtin_id: Builtin) -> bool {
    // Check for kNoBuiltinId first to abort early when the current
    // InstructionStream object is not a builtin.
    builtin_id != builtin::NoBuiltinId
        && (builtin_id == builtin::InterpreterEntryTrampoline
            || builtin_id == builtin::InterpreterEnterAtBytecode
            || builtin_id == builtin::InterpreterEnterAtNextBytecode)
}

#[inline(always)]
pub unsafe fn IsBaselineTrampolineBuiltin(builtin_id: Builtin) -> bool {
    // Check for kNoBuiltinId first to abort early when the current
    // InstructionStream object is not a builtin.
    builtin_id != builtin::NoBuiltinId
        && (builtin_id == builtin::BaselineOutOfLinePrologue || builtin_id == builtin::BaselineOutOfLinePrologueDeopt)
}

/// The Lower/Upper bound macro arguments should match the definition order in
/// builtins-definitions.h.
#[inline(always)]
pub unsafe fn IsTypedEqualBuiltin(builtin_id: Builtin) -> bool {
    // The Lower/Upper bound macro arguments should match the definition order in
    // builtins-definitions.h.
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::Equal_Any_Baseline, builtin::Equal_None_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedStrictEqualBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::StrictEqual_Any_Baseline, builtin::StrictEqual_None_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedLessThanBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::LessThan_Number_Baseline, builtin::LessThan_None_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedGreaterThanBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::GreaterThan_Number_Baseline, builtin::GreaterThan_None_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedLessThanOrEqualBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(
        builtin_id,
        builtin::LessThanOrEqual_Number_Baseline,
        builtin::LessThanOrEqual_None_Baseline,
    )
}

#[inline(always)]
pub unsafe fn IsTypedGreaterThanOrEqualBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(
        builtin_id,
        builtin::GreaterThanOrEqual_Number_Baseline,
        builtin::GreaterThanOrEqual_None_Baseline,
    )
}

/// Binary op typed-stub families.
#[inline(always)]
pub unsafe fn IsTypedAddBuiltin(builtin_id: Builtin) -> bool {
    // Binary op typed-stub families.
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::Add_None_Baseline, builtin::Add_String_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedSubtractBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::Subtract_None_Baseline, builtin::Subtract_Number_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedMultiplyBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::Multiply_None_Baseline, builtin::Multiply_Number_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedDivideBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::Divide_None_Baseline, builtin::Divide_Number_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedModulusBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::Modulus_None_Baseline, builtin::Modulus_Number_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedExponentiateBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(
        builtin_id,
        builtin::Exponentiate_None_Baseline,
        builtin::Exponentiate_Number_Baseline,
    )
}

#[inline(always)]
pub unsafe fn IsTypedBitwiseOrBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::BitwiseOr_None_Baseline, builtin::BitwiseOr_SignedSmall_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedBitwiseXorBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(
        builtin_id,
        builtin::BitwiseXor_None_Baseline,
        builtin::BitwiseXor_SignedSmall_Baseline,
    )
}

#[inline(always)]
pub unsafe fn IsTypedBitwiseAndBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(
        builtin_id,
        builtin::BitwiseAnd_None_Baseline,
        builtin::BitwiseAnd_SignedSmall_Baseline,
    )
}

#[inline(always)]
pub unsafe fn IsTypedShiftLeftBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::ShiftLeft_None_Baseline, builtin::ShiftLeft_SignedSmall_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedShiftRightBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(
        builtin_id,
        builtin::ShiftRight_None_Baseline,
        builtin::ShiftRight_SignedSmall_Baseline,
    )
}

#[inline(always)]
pub unsafe fn IsTypedShiftRightLogicalBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(
        builtin_id,
        builtin::ShiftRightLogical_None_Baseline,
        builtin::ShiftRightLogical_SignedSmall_Baseline,
    )
}

/// Unary op typed-stub families.
#[inline(always)]
pub unsafe fn IsTypedIncrementBuiltin(builtin_id: Builtin) -> bool {
    // Unary op typed-stub families.
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::Increment_None_Baseline, builtin::Increment_SignedSmall_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedDecrementBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::Decrement_None_Baseline, builtin::Decrement_SignedSmall_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedNegateBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(builtin_id, builtin::Negate_None_Baseline, builtin::Negate_Number_Baseline)
}

#[inline(always)]
pub unsafe fn IsTypedBitwiseNotBuiltin(builtin_id: Builtin) -> bool {
    base_IsInRange_T_T_T_20_45e13(
        builtin_id,
        builtin::BitwiseNot_None_Baseline,
        builtin::BitwiseNot_SignedSmall_Baseline,
    )
}
