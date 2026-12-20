// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-expectations-printer.cc, test/unittests/interpreter/bytecode-expectations-printer.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::{
    Module, Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask,
    ScriptCompiler_Source,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::lib::ios::{dec, hex, ios, ios_base};
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8, istream};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::basic_string;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::bailout_reason::{GetAbortReason, IsValidAbortReason};
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::source_position_table::SourcePositionTableIterator;
use crate::src::common::globals::kSystemPointerSize;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_Object, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_operands::{operand_size, operand_type};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{TaggedArrayBase_bb52, TrustedFixedArray};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsHeapNumber, IsString};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::op_shl_InstanceType;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::runtime::runtime::Runtime;
use crate::src::utils::ostreams::{AsEscapedUC16ForJSON, op_shl_AsEscapedUC16ForJSON_ref};
use crate::test_::common::copies::src::objects::casting::TryCast_String__Object_Handle;
use crate::test_::unittests::interpreter::bytecode_expectations_parser::BytecodeExpectationsHeaderOptions;

pub unsafe fn NameForNativeContextIntrinsicIndex(idx: u32) -> *const i8 {
    match idx {
        Context::REFLECT_APPLY_INDEX => c"reflect_apply".as_ptr(),
        Context::REFLECT_CONSTRUCT_INDEX => c"reflect_construct".as_ptr(),
        _ => c"UnknownIntrinsicIndex".as_ptr(),
    }
}

pub static BytecodeExpectationsPrinter_kIndent: rt::Const<*const i8> = rt::Const::new(c"  ".as_ptr());

impl BytecodeExpectationsPrinter {
    pub unsafe fn V8StringFromUTF8(this: *const Self, data: *const i8) -> Local<String_> {
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            (*this).isolate_,
            data,
            new_string_type::kNormal,
            -1,
        ))
    }

    pub unsafe fn WrapCodeInFunction(
        ret: *mut basic_string<i8>,
        this: *const Self,
        function_name: *const i8,
        function_body: *const basic_string<i8>,
    ) {
        rt::local!(program_stream, ostringstream);
        ostringstream::ctor(program_stream);
        let _program_stream = rt::guard(program_stream);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(program_stream as *mut ostream, c"function ".as_ptr()),
                                function_name,
                            ),
                            c"() {".as_ptr(),
                        ),
                        function_body,
                    ),
                    c"}\n".as_ptr(),
                ),
                function_name,
            ),
            c"();".as_ptr(),
        );
        ostringstream::str__const(ret, program_stream);
    }

    pub unsafe fn CompileScript(this: *const Self, program: *const i8) -> Local<Script> {
        let source = Self::V8StringFromUTF8(this, program);
        MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            Isolate::GetCurrentContext((*this).isolate_),
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ))
    }

    pub unsafe fn CompileModule(this: *const Self, program: *const i8) -> Local<Module> {
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new(),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            true,
            Local::<Data>::new(),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            Self::V8StringFromUTF8(this, program),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            (*this).isolate_,
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ))
    }

    pub unsafe fn Run(this: *const Self, script: Local<Script>) {
        Script::Run(Local::<Script>::op_arrow(&raw const script), Isolate::GetCurrentContext((*this).isolate_));
    }

    pub unsafe fn GetBytecodeArrayForGlobal(this: *const Self, global_name: *const i8) -> Handle<BytecodeArray> {
        let context = Isolate::GetCurrentContext((*this).isolate_);
        let v8_global_name = Self::V8StringFromUTF8(this, global_name);
        let function = Local::<Function>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&crate::include::v8_context::Context::Global(Local::<
                    crate::include::v8_context::Context,
                >::op_arrow(
                    &raw const context
                ))),
                context,
                Local::<Value>::new_T_373::<String_>(v8_global_name),
            ),
        ));
        let js_function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
            Utils::OpenDirectHandle_Function_ptr(Local::<Function>::op_deref(&raw const function), false),
            SourceLocation::CurrentIfDebug(),
        );
        let bytecodes = internal_handle_T_Isolate_ptr_72_3c72b::<BytecodeArray>(
            SharedFunctionInfo::GetBytecodeArray_Isolate(
                JSFunction::shared(js_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                Self::i_isolate(this),
            ),
            Self::i_isolate(this),
        );
        bytecodes
    }

    pub unsafe fn GetBytecodeArrayForModule(this: *const Self, module: Local<Module>) -> Handle<BytecodeArray> {
        let i_module = Utils::OpenDirectHandle_Module_ptr(Local::<Module>::op_deref(&raw const module), false);
        internal_handle_T_Isolate_ptr_72_3c72b::<BytecodeArray>(
            SharedFunctionInfo::GetBytecodeArray_Isolate(
                SourceTextModule::GetSharedFunctionInfo(
                    internal_Cast_T_SourceLocation_520_cef79::<crate::src::objects::module::Module, SourceTextModule>(
                        i_module,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                )
                .op_arrow(),
                Self::i_isolate(this),
            ),
            Self::i_isolate(this),
        )
    }

    pub unsafe fn GetBytecodeArrayForScript(this: *const Self, script: Local<Script>) -> Handle<BytecodeArray> {
        let js_function =
            Utils::v8_OpenDirectHandle_Script_ptr_bool_c5fad(Local::<Script>::op_deref(&raw const script), false);
        internal_handle_T_Isolate_ptr_72_3c72b::<BytecodeArray>(
            SharedFunctionInfo::GetBytecodeArray_Isolate(
                JSFunction::shared(js_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                Self::i_isolate(this),
            ),
            Self::i_isolate(this),
        )
    }

    pub unsafe fn GetBytecodeArrayOfCallee(this: *const Self, source_code: *const i8) -> Handle<BytecodeArray> {
        let context = Isolate::GetCurrentContext((*this).isolate_);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            context,
            MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                (*this).isolate_,
                source_code,
                new_string_type::kNormal,
                -1,
            )),
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        let i_object = Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                context,
            ))) as *const Data,
            false,
        );
        let js_function = internal_Cast_T_SourceLocation_520_cef79::<crate::src::objects::objects::Object, JSFunction>(
            i_object,
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            SharedFunctionInfo::HasBytecodeArray(
                JSFunction::shared(js_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
            ),
            V8_Fatal,
            c"js_function->shared()->HasBytecodeArray()"
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<BytecodeArray>(
            SharedFunctionInfo::GetBytecodeArray_Isolate(
                JSFunction::shared(js_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                Self::i_isolate(this),
            ),
            Self::i_isolate(this),
        )
    }

    pub unsafe fn PrintEscapedString(this: *const Self, stream: *mut ostream, string: *const basic_string<i8>) {
        for c in rt::values(
            <basic_string<i8>>::__Cr_begin_const_a7072(string).__i_,
            <basic_string<i8>>::__Cr_end_const_83253(string).__i_,
        ) {
            match c as u8 {
                b'"' => {
                    op_shl_char_traits_i8_i8_ptr(stream, c"\\\"".as_ptr());
                }
                b'\\' => {
                    op_shl_char_traits_i8_i8_ptr(stream, c"\\\\".as_ptr());
                }
                _ => {
                    op_shl_char_traits_i8(stream, c);
                }
            }
        }
    }

    pub unsafe fn PrintBytecodeOperand(
        this: *const Self,
        stream: *mut ostream,
        bytecode_iterator: *const BytecodeArrayIterator,
        bytecode: *const Bytecode,
        op_index: i32,
        parameter_count: i32,
    ) {
        let op_type = Bytecodes::GetOperandType(*bytecode, op_index);
        let op_size = Bytecodes::GetOperandSize(
            *bytecode,
            op_index,
            BytecodeArrayIterator::current_operand_scale(bytecode_iterator),
        );
        let size_tag: *const i8 = match op_size {
            operand_size::kByte => c"8".as_ptr(),
            operand_size::kShort => c"16".as_ptr(),
            operand_size::kQuad => c"32".as_ptr(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        if Bytecodes::IsRegisterOperandType(op_type) {
            let register_value = BytecodeArrayIterator::GetRegisterOperand(bytecode_iterator, op_index);
            op_shl_char_traits_i8(stream, b'R' as i8);
            if op_size != operand_size::kByte {
                op_shl_char_traits_i8_i8_ptr(stream, size_tag);
            }
            if register_value.is_current_context() {
                op_shl_char_traits_i8_i8_ptr(stream, c"(context)".as_ptr());
            } else if register_value.is_function_closure() {
                op_shl_char_traits_i8_i8_ptr(stream, c"(closure)".as_ptr());
            } else if register_value.is_parameter() {
                let parameter_index = register_value.ToParameterIndex();
                if parameter_index == 0 {
                    op_shl_char_traits_i8_i8_ptr(stream, c"(this)".as_ptr());
                } else {
                    op_shl_char_traits_i8(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(stream, c"(arg".as_ptr()),
                            parameter_index.wrapping_sub(1),
                        ),
                        b')' as i8,
                    );
                }
            } else {
                op_shl_char_traits_i8(
                    ostream::op_shl_i32(op_shl_char_traits_i8(stream, b'(' as i8), register_value.index()),
                    b')' as i8,
                );
            }
        } else {
            match op_type {
                operand_type::kFlag8 => {
                    op_shl_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(stream, c"Flag".as_ptr()), size_tag),
                        b'(' as i8,
                    );
                    ostream::__Cr_op_shl_fn_912af(
                        ostream::op_shl_u32(
                            ostream::__Cr_op_shl_fn_912af(
                                op_shl_char_traits_i8_i8_ptr(stream, c"0x".as_ptr()),
                                Some(hex),
                            ),
                            BytecodeArrayIterator::GetFlag8Operand(bytecode_iterator, op_index),
                        ),
                        Some(dec),
                    );
                }
                operand_type::kFlag16 => {
                    op_shl_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(stream, c"Flag".as_ptr()), size_tag),
                        b'(' as i8,
                    );
                    ostream::__Cr_op_shl_fn_912af(
                        ostream::op_shl_u32(
                            ostream::__Cr_op_shl_fn_912af(
                                op_shl_char_traits_i8_i8_ptr(stream, c"0x".as_ptr()),
                                Some(hex),
                            ),
                            BytecodeArrayIterator::GetFlag16Operand(bytecode_iterator, op_index),
                        ),
                        Some(dec),
                    );
                }
                operand_type::kEmbeddedFeedback => {
                    // Ignore embedded feedback bytes in bytecode expectation test.
                    op_shl_char_traits_i8_i8_ptr(stream, c"EmbeddedFeedback(".as_ptr());
                }
                operand_type::kConstantPoolIndex => {
                    op_shl_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8(stream, b'U' as i8), size_tag),
                        b'(' as i8,
                    );
                    ostream::op_shl_u32(
                        stream,
                        BytecodeArrayIterator::GetConstantPoolIndexOperand(bytecode_iterator, op_index),
                    );
                    let constant = BytecodeArrayIterator::GetConstantForOperand(
                        bytecode_iterator,
                        op_index,
                        Self::i_isolate(this),
                    );
                    op_shl_char_traits_i8_i8_ptr(stream, c":".as_ptr());
                    // For strings, just print the value, since the instance type isn't that
                    // interesting (and is in the constant pool if we need it).
                    let mut string = Handle::<crate::src::objects::string::String_>::new();
                    if TryCast_String__Object_Handle(constant, &raw mut string) {
                        Self::PrintV8String(this, stream, string.internal_op_deref_const_a21ff());
                    } else {
                        // Otherwise print the full constant with instance type, same as in
                        // the constant pool. This is a bit redundant with the constant pool
                        // printing and the index, but it can help align diffs a bit better if
                        // the constant pool changes.
                        Self::PrintConstant(
                            this,
                            stream,
                            DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_f08ef(constant),
                        );
                    }
                }
                operand_type::kFeedbackSlot => {
                    op_shl_char_traits_i8_i8_ptr(stream, c"FBV".as_ptr());
                    if op_size != operand_size::kByte {
                        op_shl_char_traits_i8_i8_ptr(stream, size_tag);
                    }
                    op_shl_char_traits_i8(stream, b'(' as i8);
                    ostream::op_shl_u32(
                        stream,
                        BytecodeArrayIterator::GetFeedbackSlotOperand(bytecode_iterator, op_index),
                    );
                }
                operand_type::kContextSlot => {
                    op_shl_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8(stream, b'C' as i8), size_tag),
                        b'(' as i8,
                    );
                    ostream::op_shl_u32(
                        stream,
                        BytecodeArrayIterator::GetContextSlotOperand(bytecode_iterator, op_index),
                    );
                }
                operand_type::kCoverageSlot => {
                    op_shl_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8(stream, b'c' as i8), size_tag),
                        b'(' as i8,
                    );
                    ostream::op_shl_u32(
                        stream,
                        BytecodeArrayIterator::GetCoverageSlotOperand(bytecode_iterator, op_index),
                    );
                }
                operand_type::kUImm => {
                    op_shl_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8(stream, b'U' as i8), size_tag),
                        b'(' as i8,
                    );
                    ostream::op_shl_u32(
                        stream,
                        BytecodeArrayIterator::GetUnsignedImmediateOperand(bytecode_iterator, op_index),
                    );
                }
                operand_type::kImm => {
                    op_shl_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8(stream, b'I' as i8), size_tag),
                        b'(' as i8,
                    );
                    ostream::op_shl_i32(
                        stream,
                        BytecodeArrayIterator::GetImmediateOperand(bytecode_iterator, op_index),
                    );
                }
                operand_type::kRegCount => {
                    op_shl_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(stream, c"RegCount".as_ptr()),
                            size_tag,
                        ),
                        b'(' as i8,
                    );
                    ostream::op_shl_u32(
                        stream,
                        BytecodeArrayIterator::GetRegisterCountOperand(bytecode_iterator, op_index),
                    );
                }
                operand_type::kRuntimeId => {
                    op_shl_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8(stream, b'U' as i8), size_tag),
                        b'(' as i8,
                    );
                    let id = BytecodeArrayIterator::GetRuntimeIdOperand(bytecode_iterator, op_index);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(stream, c"Runtime::k".as_ptr()),
                        (*Runtime::FunctionForId(id)).name,
                    );
                }
                operand_type::kIntrinsicId => {
                    op_shl_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8(stream, b'U' as i8), size_tag),
                        b'(' as i8,
                    );
                    let id = BytecodeArrayIterator::GetIntrinsicIdOperand(bytecode_iterator, op_index);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(stream, c"Runtime::k".as_ptr()),
                        (*Runtime::FunctionForId(id)).name,
                    );
                }
                operand_type::kNativeContextIndex => {
                    op_shl_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8(stream, b'U' as i8), size_tag),
                        b'(' as i8,
                    );
                    let idx = BytecodeArrayIterator::GetNativeContextIndexOperand(bytecode_iterator, op_index);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(stream, c"%".as_ptr()),
                        NameForNativeContextIntrinsicIndex(idx),
                    );
                }
                operand_type::kAbortReason => {
                    op_shl_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8(stream, b'U' as i8), size_tag),
                        b'(' as i8,
                    );
                    let reason = BytecodeArrayIterator::GetAbortReasonOperand(bytecode_iterator, op_index);
                    if IsValidAbortReason(reason as i32) {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(stream, c"AbortReason::".as_ptr()),
                            GetAbortReason(reason),
                        );
                    } else {
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(stream, c"Invalid abort reason: ".as_ptr()),
                            reason as i32,
                        );
                    }
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            op_shl_char_traits_i8(stream, b')' as i8);
        }
    }

    pub unsafe fn PrintBytecode(
        this: *const Self,
        stream: *mut ostream,
        bytecode_iterator: *const BytecodeArrayIterator,
        parameter_count: i32,
    ) {
        let bytecode = BytecodeArrayIterator::current_bytecode(bytecode_iterator);
        let operand_scale = BytecodeArrayIterator::current_operand_scale(bytecode_iterator);
        if Bytecodes::OperandScaleRequiresPrefixBytecode(operand_scale) {
            let prefix = Bytecodes::OperandScaleToPrefixBytecode(operand_scale);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(stream, c"B(".as_ptr()),
                    Bytecodes::ToString(prefix),
                ),
                c"), ".as_ptr(),
            );
        }
        op_shl_char_traits_i8(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(stream, c"B(".as_ptr()),
                Bytecodes::ToString(bytecode),
            ),
            b')' as i8,
        );
        let operands_count = Bytecodes::NumberOfOperands(bytecode);
        for op_index in 0..operands_count {
            op_shl_char_traits_i8_i8_ptr(stream, c", ".as_ptr());
            Self::PrintBytecodeOperand(this, stream, bytecode_iterator, &raw const bytecode, op_index, parameter_count);
        }
    }

    pub unsafe fn PrintSourcePosition(
        this: *const Self,
        stream: *mut ostream,
        source_iterator: *mut SourcePositionTableIterator,
        bytecode_offset: i32,
    ) {
        if !SourcePositionTableIterator::done(source_iterator)
            && SourcePositionTableIterator::code_offset(source_iterator) == bytecode_offset
        {
            ostream::op_shl_i32(
                op_shl_i8_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(stream, c"/* ".as_ptr()),
                    setw(BytecodeExpectationsPrinter_PrintSourcePosition_kPositionWidth as i32),
                ),
                SourcePositionTableIterator::source_position(source_iterator).ScriptOffset(),
            );
            if SourcePositionTableIterator::is_statement(source_iterator) {
                op_shl_char_traits_i8_i8_ptr(
                    stream,
                    if SourcePositionTableIterator::is_breakable(source_iterator) {
                        c" S> */ ".as_ptr() as *const [i8; 8]
                    } else {
                        c" s> */ ".as_ptr() as *const [i8; 8]
                    } as *const i8,
                );
            } else {
                op_shl_char_traits_i8_i8_ptr(
                    stream,
                    if SourcePositionTableIterator::is_breakable(source_iterator) {
                        c" E> */ ".as_ptr() as *const [i8; 8]
                    } else {
                        c" e> */ ".as_ptr() as *const [i8; 8]
                    } as *const i8,
                );
            }
            SourcePositionTableIterator::Advance(source_iterator);
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8(
                    op_shl_i8_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(stream, c"   ".as_ptr()),
                        setw(BytecodeExpectationsPrinter_PrintSourcePosition_kPositionWidth as i32),
                    ),
                    b' ' as i8,
                ),
                c"       ".as_ptr(),
            );
        }
    }
}

pub const BytecodeExpectationsPrinter_PrintSourcePosition_kPositionWidth: usize = 4;

impl BytecodeExpectationsPrinter {
    pub unsafe fn PrintV8String(
        this: *const Self,
        stream: *mut ostream,
        string: internal_Tagged_c3d49<crate::src::objects::string::String_>,
    ) {
        op_shl_char_traits_i8(stream, b'"' as i8);
        let mut i: i32 = 0;
        let length = crate::src::objects::string::String_::length(string.op_arrow()) as i32;
        while i < length {
            op_shl_AsEscapedUC16ForJSON_ref(
                stream,
                &AsEscapedUC16ForJSON::new(crate::src::objects::string::String_::Get(string.op_arrow(), i as u32)),
            );
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8(stream, b'"' as i8);
    }

    pub unsafe fn PrintConstant(
        this: *const Self,
        stream: *mut ostream,
        constant: DirectHandle<crate::src::objects::objects::Object>,
    ) {
        if IsSmi_Tagged_Object(constant.internal_op_deref_const_1a7e3()) {
            op_shl_char_traits_i8_i8_ptr(stream, c"Smi [".as_ptr());
            Smi::SmiPrint(
                Cast_Smi_Object_Tagged(constant.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()),
                stream,
            );
            op_shl_char_traits_i8_i8_ptr(stream, c"]".as_ptr());
        } else {
            op_shl_InstanceType(
                stream,
                Map::instance_type(
                    HeapObject::map(
                        Cast_HeapObject_Object_Tagged(
                            constant.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    )
                    .op_arrow(),
                ),
            );
            if IsHeapNumber(constant.internal_op_deref_const_1a7e3()) {
                op_shl_char_traits_i8_i8_ptr(stream, c" [".as_ptr());
                HeapNumber::HeapNumberShortPrint(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                        constant.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    stream,
                );
                op_shl_char_traits_i8_i8_ptr(stream, c"]".as_ptr());
            } else if IsString(constant.internal_op_deref_const_1a7e3()) {
                op_shl_char_traits_i8_i8_ptr(stream, c" [".as_ptr());
                Self::PrintV8String(
                    this,
                    stream,
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<crate::src::objects::string::String_>(
                        constant.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                op_shl_char_traits_i8_i8_ptr(stream, c"]".as_ptr());
            }
        }
    }

    pub unsafe fn PrintFrameSize(this: *const Self, stream: *mut ostream, bytecode_array: DirectHandle<BytecodeArray>) {
        let frame_size =
            BytecodeArray::frame_size(bytecode_array.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        op_shl_char_traits_i8(
            ostream::op_shl_u16(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(stream, c"frame size: ".as_ptr()),
                        frame_size / kSystemPointerSize,
                    ),
                    c"\nparameter count: ".as_ptr(),
                ),
                BytecodeArray::parameter_count(bytecode_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            ),
            b'\n' as i8,
        );
    }

    pub unsafe fn PrintBytecodeSequence(
        this: *const Self,
        stream: *mut ostream,
        bytecode_array: Handle<BytecodeArray>,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(stream, c"bytecode array length: ".as_ptr()),
                BytecodeArray::length(bytecode_array.internal_op_arrow_const_e867b().op_arrow()),
            ),
            c"\nbytecodes: [\n".as_ptr(),
        );
        rt::local!(source_iterator, SourcePositionTableIterator);
        SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
            source_iterator,
            BytecodeArray::SourcePositionTable(bytecode_array.internal_op_arrow_const_e867b().op_arrow()),
            SourcePositionTableIterator::kJavaScriptOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        rt::local!(bytecode_iterator, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(bytecode_iterator, bytecode_array, 0);
        let _bytecode_iterator = rt::guard(bytecode_iterator);
        while !BytecodeArrayIterator::done(bytecode_iterator) {
            op_shl_char_traits_i8_i8_ptr(stream, *BytecodeExpectationsPrinter_kIndent.p());
            Self::PrintSourcePosition(
                this,
                stream,
                source_iterator,
                BytecodeArrayIterator::current_offset(bytecode_iterator),
            );
            Self::PrintBytecode(
                this,
                stream,
                bytecode_iterator,
                BytecodeArray::parameter_count(bytecode_array.internal_op_arrow_const_e867b().op_arrow()) as i32,
            );
            op_shl_char_traits_i8_i8_ptr(stream, c",\n".as_ptr());
            BytecodeArrayIterator::Advance(bytecode_iterator);
        }
        op_shl_char_traits_i8_i8_ptr(stream, c"]\n".as_ptr());
    }

    pub unsafe fn PrintConstantPool(
        this: *const Self,
        stream: *mut ostream,
        constant_pool: internal_Tagged_c3d49<TrustedFixedArray>,
    ) {
        op_shl_char_traits_i8_i8_ptr(stream, c"constant pool: [\n".as_ptr());
        let num_constants = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut TrustedFixedArrayBase::length(constant_pool.op_arrow() as *const TrustedFixedArrayBase),
        );
        if num_constants > 0 {
            for i in 0..num_constants {
                op_shl_char_traits_i8_i8_ptr(stream, *BytecodeExpectationsPrinter_kIndent.p());
                Self::PrintConstant(
                    this,
                    stream,
                    direct_handle_Object(
                        TaggedArrayBase_bb52::internal_get_u32_const_83419(
                            constant_pool.op_arrow() as *const TaggedArrayBase_bb52,
                            i,
                        ),
                        Self::i_isolate(this),
                    ),
                );
                op_shl_char_traits_i8_i8_ptr(stream, c",\n".as_ptr());
            }
        }
        op_shl_char_traits_i8_i8_ptr(stream, c"]\n".as_ptr());
    }

    pub unsafe fn PrintCodeSnippet(this: *const Self, stream: *mut ostream, body: *const basic_string<i8>) {
        op_shl_char_traits_i8_i8_ptr(stream, c"snippet: \"\n".as_ptr());
        rt::local!(body_stream, stringstream);
        stringstream::__Cr_ctor_string_ref_u32_e9045(body_stream, body, ios_base::in_ | ios_base::out);
        let _body_stream = rt::guard(body_stream);
        rt::local!(body_line, basic_string<i8>);
        <basic_string<i8>>::ctor(body_line);
        let _body_line = rt::guard(body_line);
        while ios::to_bool(rt::virtual_base_const::<istream, ios>(
            getline_i8_char_traits_i8_allocator_i8(body_stream as *mut istream, body_line),
            -3,
        )) {
            op_shl_char_traits_i8_i8_ptr(stream, *BytecodeExpectationsPrinter_kIndent.p());
            Self::PrintEscapedString(this, stream, body_line);
            op_shl_char_traits_i8(stream, b'\n' as i8);
        }
        op_shl_char_traits_i8_i8_ptr(stream, c"\"\n".as_ptr());
    }

    pub unsafe fn PrintHandlers(this: *const Self, stream: *mut ostream, bytecode_array: DirectHandle<BytecodeArray>) {
        op_shl_char_traits_i8_i8_ptr(stream, c"handlers: [\n".as_ptr());
        rt::local!(table, HandlerTable);
        HandlerTable::ctor_Tagged_BytecodeArray(table, bytecode_array.internal_op_deref_const_6bcd5());
        let mut i: u32 = 0;
        let num_entries = HandlerTable::NumberOfRangeEntries(table);
        while i < num_entries {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(stream, c"  [".as_ptr()),
                                    HandlerTable::GetRangeStart(table, i),
                                ),
                                c", ".as_ptr(),
                            ),
                            HandlerTable::GetRangeEnd(table, i),
                        ),
                        c", ".as_ptr(),
                    ),
                    HandlerTable::GetRangeHandler(table, i),
                ),
                c"],\n".as_ptr(),
            );
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(stream, c"]\n".as_ptr());
    }

    pub unsafe fn PrintBytecodeArray(this: *const Self, stream: *mut ostream, bytecode_array: Handle<BytecodeArray>) {
        Self::PrintFrameSize(this, stream, DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(bytecode_array));
        Self::PrintBytecodeSequence(this, stream, bytecode_array);
        Self::PrintConstantPool(
            this,
            stream,
            BytecodeArray::constant_pool(bytecode_array.internal_op_arrow_const_e867b().op_arrow()),
        );
        Self::PrintHandlers(this, stream, DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(bytecode_array));
    }
}

pub static kDefaultTopFunctionName: rt::Const<*const i8> = rt::Const::new(c"__genbckexp_wrapper__".as_ptr());

impl BytecodeExpectationsPrinter {
    pub unsafe fn PrintExpectation(this: *const Self, stream: *mut ostream, snippet: *const basic_string<i8>) {
        let test_function_name: *const i8 =
            if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).options_.test_function_name) {
                *kDefaultTopFunctionName.p()
            } else {
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).options_.test_function_name)
            };
        let mut source_code = rt::room!(basic_string<i8>);
        if (*this).options_.wrap {
            Self::WrapCodeInFunction(&raw mut source_code, this, test_function_name, snippet);
        } else {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut source_code, snippet);
        }
        let _source_code = rt::guard(&raw mut source_code);
        rt::local!(save_flags, SaveFlags);
        SaveFlags::ctor(save_flags);
        let _save_flags = rt::guard(save_flags);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).options_.extra_flags) {
            V8::SetFlagsFromString(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).options_.extra_flags));
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).compilation_cache, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).lazy, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).flush_bytecode, false);
        let bytecode_array: Handle<BytecodeArray> = if (*this).options_.module {
            rt::check!(
                (*this).options_.top_level && !(*this).options_.wrap,
                V8_Fatal,
                c"options_.top_level && !options_.wrap"
            );
            let module = Self::CompileModule(this, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const source_code));
            Self::GetBytecodeArrayForModule(this, module)
        } else if (*this).options_.print_callee {
            Self::GetBytecodeArrayOfCallee(this, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const source_code))
        } else {
            let script = Self::CompileScript(this, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const source_code));
            if (*this).options_.top_level {
                Self::GetBytecodeArrayForScript(this, script)
            } else {
                Self::Run(this, script);
                Self::GetBytecodeArrayForGlobal(this, test_function_name)
            }
        };
        Self::PrintCodeSnippet(this, stream, snippet);
        Self::PrintBytecodeArray(this, stream, bytecode_array);
        ostream::__Cr_op_shl_fn_54236(stream, Some(endl_i8_char_traits_i8));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeExpectationsPrinter {
    pub isolate_: *mut Isolate,
    pub options_: BytecodeExpectationsHeaderOptions,
}

impl rt::Destroy for BytecodeExpectationsPrinter {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeExpectationsPrinter) { BytecodeExpectationsPrinter::dtor(this) }
}

impl BytecodeExpectationsPrinter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeExpectationsHeaderOptions::dtor(&raw mut (*this).options_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, i: *mut Isolate) {
        (*this).isolate_ = i;
        BytecodeExpectationsHeaderOptions::ctor(&raw mut (*this).options_);
    }

    #[inline]
    pub unsafe fn set_options(this: *mut Self, options: *const BytecodeExpectationsHeaderOptions) {
        BytecodeExpectationsHeaderOptions::interpreter_op_assign_BytecodeExpectationsHeaderOptions_ref_25c52(
            &raw mut (*this).options_,
            options,
        );
    }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        (*this).isolate_ as *mut crate::src::execution::isolate::Isolate
    }
}
