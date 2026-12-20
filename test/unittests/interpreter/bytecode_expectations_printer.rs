// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-expectations-printer.cc, test/unittests/interpreter/bytecode-expectations-printer.h

use crate::copies::lib::istream::{basic_istream, getline};
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, Module, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource,
};
use crate::include::v8_value::Value;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::{basic_ios, dec, hex, ios_base};
use crate::lib::ostream::{basic_ostream, print_i8, print_str, print_string};
use crate::lib::sstream::{basic_ostringstream, basic_stringstream};
use crate::lib::string::basic_string;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::bailout_reason::{get_abort_reason, is_valid_abort_reason};
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::copies::lib::ostream::endl;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_operands::{OperandSize, OperandType};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::{module, objects, string};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, try_cast_object_handle};
use crate::src::objects::fixed_array::{TaggedArrayBaseTrustedFixedArray, TrustedFixedArray};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_heap_number, is_string};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::print_instance_type;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::runtime::runtime::Runtime;
use crate::src::utils::ostreams::{AsEscapedUC16ForJSON, print_as_escaped_uc16_for_json};
use crate::test_::unittests::interpreter::bytecode_expectations_parser::BytecodeExpectationsHeaderOptions;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeExpectationsPrinter {
    pub isolate: *mut Isolate,
    pub options: BytecodeExpectationsHeaderOptions,
}

impl BytecodeExpectationsPrinter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeExpectationsHeaderOptions::destroy(&raw mut (*this).options); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, i: *mut Isolate) {
        (*this).isolate = i;
        BytecodeExpectationsHeaderOptions::construct(&raw mut (*this).options);
    }

    #[inline]
    pub unsafe fn set_options(this: *mut Self, options: *const BytecodeExpectationsHeaderOptions) {
        BytecodeExpectationsHeaderOptions::assign(&raw mut (*this).options, options);
    }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut isolate::Isolate { (*this).isolate as *mut isolate::Isolate }
}

impl rt::Destroy for BytecodeExpectationsPrinter {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeExpectationsPrinter) { BytecodeExpectationsPrinter::destroy(this) }
}

pub unsafe fn name_for_native_context_intrinsic_index(idx: u32) -> *const i8 {
    match idx {
        8 /* REFLECT_APPLY_INDEX */ => c"reflect_apply".as_ptr(),
        9 /* REFLECT_CONSTRUCT_INDEX */ => c"reflect_construct".as_ptr(),
        _ => c"UnknownIntrinsicIndex".as_ptr(),
    }
}

pub static BYTECODE_EXPECTATIONS_PRINTER_INDENT: rt::Const<*const i8> = rt::Const::new(c"  ".as_ptr());

impl BytecodeExpectationsPrinter {
    pub unsafe fn v8_string_from_utf8(this: *const Self, data: *const i8) -> Local<String> {
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            (*this).isolate,
            data,
            NewStringType::Normal,
            -1,
        ))
    }

    pub unsafe fn wrap_code_in_function(
        ret: *mut basic_string<i8>,
        this: *const Self,
        function_name: *const i8,
        function_body: *const basic_string<i8>,
    ) {
        rt::object!(program_stream = basic_ostringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_string(
                        print_str(
                            print_str(
                                print_str(program_stream as *mut basic_ostream, c"function ".as_ptr()),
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
        basic_ostringstream::str(ret, program_stream);
    }

    pub unsafe fn compile_script(this: *const Self, program: *const i8) -> Local<Script> {
        let source = Self::v8_string_from_utf8(this, program);
        MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            Isolate::get_current_context((*this).isolate),
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ))
    }

    pub unsafe fn compile_module(this: *const Self, program: *const i8) -> Local<Module> {
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::new(),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                true,
                Local::<Data>::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                Self::v8_string_from_utf8(this, program),
                origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            (*this).isolate,
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
    }

    pub unsafe fn run(this: *const Self, script: Local<Script>) {
        Script::run(Local::<Script>::arrow(&raw const script), Isolate::get_current_context((*this).isolate));
    }

    pub unsafe fn get_bytecode_array_for_global(this: *const Self, global_name: *const i8) -> Handle<BytecodeArray> {
        let context = Isolate::get_current_context((*this).isolate);
        let v8_global_name = Self::v8_string_from_utf8(this, global_name);
        let function = Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_global_name),
        )));
        let js_function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_direct_handle_function(Local::<Function>::deref(&raw const function)),
        );
        let bytecodes = handle::<Tagged<BytecodeArray>, BytecodeArray>(
            SharedFunctionInfo::get_bytecode_array_isolate(
                JSFunction::shared(js_function.arrow().arrow().arrow()).arrow(),
                Self::i_isolate(this),
            ),
            Self::i_isolate(this),
        );
        bytecodes
    }

    pub unsafe fn get_bytecode_array_for_module(this: *const Self, module: Local<Module>) -> Handle<BytecodeArray> {
        let i_module = Utils::open_direct_handle_module(Local::<Module>::deref(&raw const module));
        handle::<Tagged<BytecodeArray>, BytecodeArray>(
            SharedFunctionInfo::get_bytecode_array_isolate(
                SourceTextModule::get_shared_function_info(
                    cast::<
                        DirectHandle<module::Module>,
                        DirectHandle<SourceTextModule>,
                        SourceTextModule,
                        module::Module,
                    >(i_module)
                    .arrow()
                    .arrow()
                    .arrow(),
                )
                .arrow(),
                Self::i_isolate(this),
            ),
            Self::i_isolate(this),
        )
    }

    pub unsafe fn get_bytecode_array_for_script(this: *const Self, script: Local<Script>) -> Handle<BytecodeArray> {
        let js_function = Utils::open_direct_handle_script(Local::<Script>::deref(&raw const script));
        handle::<Tagged<BytecodeArray>, BytecodeArray>(
            SharedFunctionInfo::get_bytecode_array_isolate(
                JSFunction::shared(js_function.arrow().arrow().arrow()).arrow(),
                Self::i_isolate(this),
            ),
            Self::i_isolate(this),
        )
    }

    pub unsafe fn get_bytecode_array_of_callee(this: *const Self, source_code: *const i8) -> Handle<BytecodeArray> {
        let context = Isolate::get_current_context((*this).isolate);
        let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            context,
            MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                (*this).isolate,
                source_code,
                NewStringType::Normal,
                -1,
            )),
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        let i_object = Utils::open_direct_handle_data(Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(
            &mut Script::run(Local::<Script>::arrow(&raw const script), context),
        )) as *const Data);
        let js_function =
            cast::<DirectHandle<objects::Object>, DirectHandle<JSFunction>, JSFunction, objects::Object>(i_object);
        check!(
            SharedFunctionInfo::has_bytecode_array(JSFunction::shared(js_function.arrow().arrow().arrow()).arrow()),
            c"js_function->shared()->HasBytecodeArray()"
        );
        handle::<Tagged<BytecodeArray>, BytecodeArray>(
            SharedFunctionInfo::get_bytecode_array_isolate(
                JSFunction::shared(js_function.arrow().arrow().arrow()).arrow(),
                Self::i_isolate(this),
            ),
            Self::i_isolate(this),
        )
    }

    pub unsafe fn print_escaped_string(this: *const Self, stream: *mut basic_ostream, string: *const basic_string<i8>) {
        for c in rt::values(<basic_string<i8>>::begin_const(string).__i, <basic_string<i8>>::end_const(string).__i) {
            match c as u8 {
                b'"' => {
                    print_str(stream, c"\\\"".as_ptr());
                }
                b'\\' => {
                    print_str(stream, c"\\\\".as_ptr());
                }
                _ => {
                    print_i8(stream, c);
                }
            }
        }
    }

    pub unsafe fn print_bytecode_operand(
        this: *const Self,
        stream: *mut basic_ostream,
        bytecode_iterator: *const BytecodeArrayIterator,
        bytecode: *const Bytecode,
        op_index: i32,
        parameter_count: i32,
    ) {
        let op_type = Bytecodes::get_operand_type(*bytecode, op_index);
        let op_size = Bytecodes::get_operand_size(
            *bytecode,
            op_index,
            BytecodeArrayIterator::current_operand_scale(bytecode_iterator),
        );
        let size_tag: *const i8 = match op_size {
            OperandSize::Byte => c"8".as_ptr(),
            OperandSize::Short => c"16".as_ptr(),
            OperandSize::Quad => c"32".as_ptr(),
            _ => unreachable!(),
        };
        if Bytecodes::is_register_operand_type(op_type) {
            let register_value = BytecodeArrayIterator::get_register_operand(bytecode_iterator, op_index);
            print_i8(stream, b'R' as i8);
            if !matches!(op_size, OperandSize::Byte) {
                print_str(stream, size_tag);
            }
            if register_value.is_current_context() {
                print_str(stream, c"(context)".as_ptr());
            } else if register_value.is_function_closure() {
                print_str(stream, c"(closure)".as_ptr());
            } else if register_value.is_parameter() {
                let parameter_index = register_value.to_parameter_index();
                if parameter_index == 0 {
                    print_str(stream, c"(this)".as_ptr());
                } else {
                    print_i8(
                        basic_ostream::shl_i32(print_str(stream, c"(arg".as_ptr()), parameter_index.wrapping_sub(1)),
                        b')' as i8,
                    );
                }
            } else {
                print_i8(basic_ostream::shl_i32(print_i8(stream, b'(' as i8), register_value.index()), b')' as i8);
            }
        } else {
            match op_type {
                OperandType::Flag8 => {
                    print_i8(print_str(print_str(stream, c"Flag".as_ptr()), size_tag), b'(' as i8);
                    basic_ostream::shl_2(
                        basic_ostream::shl_u32(
                            basic_ostream::shl_2(print_str(stream, c"0x".as_ptr()), Some(hex)),
                            BytecodeArrayIterator::get_flag8_operand(bytecode_iterator, op_index),
                        ),
                        Some(dec),
                    );
                }
                OperandType::Flag16 => {
                    print_i8(print_str(print_str(stream, c"Flag".as_ptr()), size_tag), b'(' as i8);
                    basic_ostream::shl_2(
                        basic_ostream::shl_u32(
                            basic_ostream::shl_2(print_str(stream, c"0x".as_ptr()), Some(hex)),
                            BytecodeArrayIterator::get_flag16_operand(bytecode_iterator, op_index),
                        ),
                        Some(dec),
                    );
                }
                OperandType::EmbeddedFeedback => {
                    // Ignore embedded feedback bytes in bytecode expectation test.
                    print_str(stream, c"EmbeddedFeedback(".as_ptr());
                }
                OperandType::ConstantPoolIndex => {
                    print_i8(print_str(print_i8(stream, b'U' as i8), size_tag), b'(' as i8);
                    basic_ostream::shl_u32(
                        stream,
                        BytecodeArrayIterator::get_constant_pool_index_operand(bytecode_iterator, op_index),
                    );
                    let constant = BytecodeArrayIterator::get_constant_for_operand(
                        bytecode_iterator,
                        op_index,
                        Self::i_isolate(this),
                    );
                    print_str(stream, c":".as_ptr());
                    // For strings, just print the value, since the instance type isn't that
                    // interesting (and is in the constant pool if we need it).
                    let mut string = Handle::<string::String>::new();
                    if try_cast_object_handle::<string::String>(constant, &raw mut string) {
                        Self::print_v8_string(this, stream, string.deref());
                    } else {
                        // Otherwise print the full constant with instance type, same as in
                        // the constant pool. This is a bit redundant with the constant pool
                        // printing and the index, but it can help align diffs a bit better if
                        // the constant pool changes.
                        Self::print_constant(this, stream, DirectHandle::<objects::Object>::from_handle(constant));
                    }
                }
                OperandType::FeedbackSlot => {
                    print_str(stream, c"FBV".as_ptr());
                    if !matches!(op_size, OperandSize::Byte) {
                        print_str(stream, size_tag);
                    }
                    print_i8(stream, b'(' as i8);
                    basic_ostream::shl_u32(
                        stream,
                        BytecodeArrayIterator::get_feedback_slot_operand(bytecode_iterator, op_index),
                    );
                }
                OperandType::ContextSlot => {
                    print_i8(print_str(print_i8(stream, b'C' as i8), size_tag), b'(' as i8);
                    basic_ostream::shl_u32(
                        stream,
                        BytecodeArrayIterator::get_context_slot_operand(bytecode_iterator, op_index),
                    );
                }
                OperandType::CoverageSlot => {
                    print_i8(print_str(print_i8(stream, b'c' as i8), size_tag), b'(' as i8);
                    basic_ostream::shl_u32(
                        stream,
                        BytecodeArrayIterator::get_coverage_slot_operand(bytecode_iterator, op_index),
                    );
                }
                OperandType::UImm => {
                    print_i8(print_str(print_i8(stream, b'U' as i8), size_tag), b'(' as i8);
                    basic_ostream::shl_u32(
                        stream,
                        BytecodeArrayIterator::get_unsigned_immediate_operand(bytecode_iterator, op_index),
                    );
                }
                OperandType::Imm => {
                    print_i8(print_str(print_i8(stream, b'I' as i8), size_tag), b'(' as i8);
                    basic_ostream::shl_i32(
                        stream,
                        BytecodeArrayIterator::get_immediate_operand(bytecode_iterator, op_index),
                    );
                }
                OperandType::RegCount => {
                    print_i8(print_str(print_str(stream, c"RegCount".as_ptr()), size_tag), b'(' as i8);
                    basic_ostream::shl_u32(
                        stream,
                        BytecodeArrayIterator::get_register_count_operand(bytecode_iterator, op_index),
                    );
                }
                OperandType::RuntimeId => {
                    print_i8(print_str(print_i8(stream, b'U' as i8), size_tag), b'(' as i8);
                    let id = BytecodeArrayIterator::get_runtime_id_operand(bytecode_iterator, op_index);
                    print_str(print_str(stream, c"Runtime::k".as_ptr()), (*Runtime::function_for_id(id)).name);
                }
                OperandType::IntrinsicId => {
                    print_i8(print_str(print_i8(stream, b'U' as i8), size_tag), b'(' as i8);
                    let id = BytecodeArrayIterator::get_intrinsic_id_operand(bytecode_iterator, op_index);
                    print_str(print_str(stream, c"Runtime::k".as_ptr()), (*Runtime::function_for_id(id)).name);
                }
                OperandType::NativeContextIndex => {
                    print_i8(print_str(print_i8(stream, b'U' as i8), size_tag), b'(' as i8);
                    let idx = BytecodeArrayIterator::get_native_context_index_operand(bytecode_iterator, op_index);
                    print_str(print_str(stream, c"%".as_ptr()), name_for_native_context_intrinsic_index(idx));
                }
                OperandType::AbortReason => {
                    print_i8(print_str(print_i8(stream, b'U' as i8), size_tag), b'(' as i8);
                    let reason = BytecodeArrayIterator::get_abort_reason_operand(bytecode_iterator, op_index);
                    if is_valid_abort_reason(reason as i32) {
                        print_str(print_str(stream, c"AbortReason::".as_ptr()), get_abort_reason(reason));
                    } else {
                        basic_ostream::shl_i32(print_str(stream, c"Invalid abort reason: ".as_ptr()), reason as i32);
                    }
                }
                _ => {
                    unreachable!();
                }
            }
            print_i8(stream, b')' as i8);
        }
    }

    pub unsafe fn print_bytecode(
        this: *const Self,
        stream: *mut basic_ostream,
        bytecode_iterator: *const BytecodeArrayIterator,
        parameter_count: i32,
    ) {
        let bytecode = BytecodeArrayIterator::current_bytecode(bytecode_iterator);
        let operand_scale = BytecodeArrayIterator::current_operand_scale(bytecode_iterator);
        if Bytecodes::operand_scale_requires_prefix_bytecode(operand_scale) {
            let prefix = Bytecodes::operand_scale_to_prefix_bytecode(operand_scale);
            print_str(print_str(print_str(stream, c"B(".as_ptr()), Bytecodes::to_string(prefix)), c"), ".as_ptr());
        }
        print_i8(print_str(print_str(stream, c"B(".as_ptr()), Bytecodes::to_string(bytecode)), b')' as i8);
        let operands_count = Bytecodes::number_of_operands(bytecode);
        for op_index in 0..operands_count {
            print_str(stream, c", ".as_ptr());
            Self::print_bytecode_operand(
                this,
                stream,
                bytecode_iterator,
                &raw const bytecode,
                op_index,
                parameter_count,
            );
        }
    }

    pub unsafe fn print_source_position(
        this: *const Self,
        stream: *mut basic_ostream,
        source_iterator: *mut SourcePositionTableIterator,
        bytecode_offset: i32,
    ) {
        if !SourcePositionTableIterator::done(source_iterator)
            && SourcePositionTableIterator::code_offset(source_iterator) == bytecode_offset
        {
            basic_ostream::shl_i32(
                print___iom_t6(print_str(stream, c"/* ".as_ptr()), setw(POSITION_WIDTH as i32)),
                SourcePositionTableIterator::source_position(source_iterator).script_offset(),
            );
            if SourcePositionTableIterator::is_statement(source_iterator) {
                print_str(
                    stream,
                    if SourcePositionTableIterator::is_breakable(source_iterator) {
                        rt::literal(b" S> */ \0")
                    } else {
                        rt::literal(b" s> */ \0")
                    } as *const i8,
                );
            } else {
                print_str(
                    stream,
                    if SourcePositionTableIterator::is_breakable(source_iterator) {
                        rt::literal(b" E> */ \0")
                    } else {
                        rt::literal(b" e> */ \0")
                    } as *const i8,
                );
            }
            SourcePositionTableIterator::advance(source_iterator);
        } else {
            print_str(
                print_i8(print___iom_t6(print_str(stream, c"   ".as_ptr()), setw(POSITION_WIDTH as i32)), b' ' as i8),
                c"       ".as_ptr(),
            );
        }
    }
}

pub const POSITION_WIDTH: usize = 4;

impl BytecodeExpectationsPrinter {
    pub unsafe fn print_v8_string(this: *const Self, stream: *mut basic_ostream, string: Tagged<string::String>) {
        print_i8(stream, b'"' as i8);
        let mut i: i32 = 0;
        let length = string::String::length(string.arrow()) as i32;
        while i < length {
            print_as_escaped_uc16_for_json(
                stream,
                &AsEscapedUC16ForJSON::new(string::String::get(string.arrow(), i as u32)),
            );
            i += 1;
        }
        print_i8(stream, b'"' as i8);
    }

    pub unsafe fn print_constant(
        this: *const Self,
        stream: *mut basic_ostream,
        constant: DirectHandle<objects::Object>,
    ) {
        if is_smi_object(constant.deref_object()) {
            print_str(stream, c"Smi [".as_ptr());
            Smi::smi_print(cast::<TaggedObject, TaggedSmi, Smi, objects::Object>(constant.deref_object()), stream);
            print_str(stream, c"]".as_ptr());
        } else {
            print_instance_type(
                stream,
                Map::instance_type(
                    HeapObject::map(
                        cast::<TaggedObject, TaggedHeapObject, HeapObject, objects::Object>(constant.deref_object())
                            .arrow(),
                    )
                    .arrow(),
                ),
            );
            if is_heap_number(constant.deref_object()) {
                print_str(stream, c" [".as_ptr());
                HeapNumber::heap_number_short_print(
                    cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, objects::Object>(constant.deref_object())
                        .arrow(),
                    stream,
                );
                print_str(stream, c"]".as_ptr());
            } else if is_string(constant.deref_object()) {
                print_str(stream, c" [".as_ptr());
                Self::print_v8_string(
                    this,
                    stream,
                    cast::<TaggedObject, Tagged<string::String>, string::String, objects::Object>(
                        constant.deref_object(),
                    ),
                );
                print_str(stream, c"]".as_ptr());
            }
        }
    }

    pub unsafe fn print_frame_size(
        this: *const Self,
        stream: *mut basic_ostream,
        bytecode_array: DirectHandle<BytecodeArray>,
    ) {
        let frame_size = BytecodeArray::frame_size(bytecode_array.arrow().arrow().arrow());
        print_i8(
            basic_ostream::shl_u16(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(stream, c"frame size: ".as_ptr()),
                        frame_size / SYSTEM_POINTER_SIZE,
                    ),
                    c"\nparameter count: ".as_ptr(),
                ),
                BytecodeArray::parameter_count(bytecode_array.arrow().arrow().arrow()),
            ),
            b'\n' as i8,
        );
    }

    pub unsafe fn print_bytecode_sequence(
        this: *const Self,
        stream: *mut basic_ostream,
        bytecode_array: Handle<BytecodeArray>,
    ) {
        print_str(
            basic_ostream::shl_i32(
                print_str(stream, c"bytecode array length: ".as_ptr()),
                BytecodeArray::length(bytecode_array.arrow().arrow()),
            ),
            c"\nbytecodes: [\n".as_ptr(),
        );
        rt::local!(
            source_iterator = SourcePositionTableIterator::construct(
                BytecodeArray::source_position_table(bytecode_array.arrow().arrow()),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        rt::object!(bytecode_iterator = BytecodeArrayIterator::construct(bytecode_array, 0));
        while !BytecodeArrayIterator::done(bytecode_iterator) {
            print_str(stream, *BYTECODE_EXPECTATIONS_PRINTER_INDENT.p());
            Self::print_source_position(
                this,
                stream,
                source_iterator,
                BytecodeArrayIterator::current_offset(bytecode_iterator),
            );
            Self::print_bytecode(
                this,
                stream,
                bytecode_iterator,
                BytecodeArray::parameter_count(bytecode_array.arrow().arrow()) as i32,
            );
            print_str(stream, c",\n".as_ptr());
            BytecodeArrayIterator::advance(bytecode_iterator);
        }
        print_str(stream, c"]\n".as_ptr());
    }

    pub unsafe fn print_constant_pool(
        this: *const Self,
        stream: *mut basic_ostream,
        constant_pool: Tagged<TrustedFixedArray>,
    ) {
        print_str(stream, c"constant pool: [\n".as_ptr());
        let num_constants = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            constant_pool.arrow() as *const TrustedFixedArrayBase,
        ));
        if num_constants > 0 {
            for i in 0..num_constants {
                print_str(stream, *BYTECODE_EXPECTATIONS_PRINTER_INDENT.p());
                Self::print_constant(
                    this,
                    stream,
                    direct_handle_tagged::<TaggedObject, objects::Object>(
                        TaggedArrayBaseTrustedFixedArray::get(
                            constant_pool.arrow() as *const TaggedArrayBaseTrustedFixedArray,
                            i,
                        ),
                        Self::i_isolate(this),
                    ),
                );
                print_str(stream, c",\n".as_ptr());
            }
        }
        print_str(stream, c"]\n".as_ptr());
    }

    pub unsafe fn print_code_snippet(this: *const Self, stream: *mut basic_ostream, body: *const basic_string<i8>) {
        print_str(stream, c"snippet: \"\n".as_ptr());
        rt::object!(body_stream = basic_stringstream::construct_with_s(body, ios_base::IN | ios_base::OUT));
        rt::object!(basic_string<i8>, body_line = <basic_string<i8>>::construct());
        while basic_ios::to_bool(rt::virtual_base_const::<basic_istream, basic_ios>(
            getline(body_stream as *mut basic_istream, body_line),
            -3,
        )) {
            print_str(stream, *BYTECODE_EXPECTATIONS_PRINTER_INDENT.p());
            Self::print_escaped_string(this, stream, body_line);
            print_i8(stream, b'\n' as i8);
        }
        print_str(stream, c"\"\n".as_ptr());
    }

    pub unsafe fn print_handlers(
        this: *const Self,
        stream: *mut basic_ostream,
        bytecode_array: DirectHandle<BytecodeArray>,
    ) {
        print_str(stream, c"handlers: [\n".as_ptr());
        rt::local!(table = HandlerTable::construct_from_bytecode_array(bytecode_array.deref()));
        let mut i: u32 = 0;
        let num_entries = HandlerTable::number_of_range_entries(table);
        while i < num_entries {
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(
                                basic_ostream::shl_i32(
                                    print_str(stream, c"  [".as_ptr()),
                                    HandlerTable::get_range_start(table, i),
                                ),
                                c", ".as_ptr(),
                            ),
                            HandlerTable::get_range_end(table, i),
                        ),
                        c", ".as_ptr(),
                    ),
                    HandlerTable::get_range_handler(table, i),
                ),
                c"],\n".as_ptr(),
            );
            i += 1;
        }
        print_str(stream, c"]\n".as_ptr());
    }

    pub unsafe fn print_bytecode_array(
        this: *const Self,
        stream: *mut basic_ostream,
        bytecode_array: Handle<BytecodeArray>,
    ) {
        Self::print_frame_size(this, stream, DirectHandle::<BytecodeArray>::from_handle(bytecode_array));
        Self::print_bytecode_sequence(this, stream, bytecode_array);
        Self::print_constant_pool(this, stream, BytecodeArray::constant_pool(bytecode_array.arrow().arrow()));
        Self::print_handlers(this, stream, DirectHandle::<BytecodeArray>::from_handle(bytecode_array));
    }
}

pub static DEFAULT_TOP_FUNCTION_NAME: rt::Const<*const i8> = rt::Const::new(c"__genbckexp_wrapper__".as_ptr());

impl BytecodeExpectationsPrinter {
    pub unsafe fn print_expectation(this: *const Self, stream: *mut basic_ostream, snippet: *const basic_string<i8>) {
        let test_function_name: *const i8 = if <basic_string<i8>>::empty(&raw const (*this).options.test_function_name)
        {
            *DEFAULT_TOP_FUNCTION_NAME.p()
        } else {
            <basic_string<i8>>::c_str(&raw const (*this).options.test_function_name)
        };
        let mut source_code = rt::room!(basic_string<i8>);
        if (*this).options.wrap {
            Self::wrap_code_in_function(&raw mut source_code, this, test_function_name, snippet);
        } else {
            <basic_string<i8>>::construct_copy(&raw mut source_code, snippet);
        }
        let _source_code = rt::guard(&raw mut source_code);
        rt::object!(save_flags = SaveFlags::construct());
        if !<basic_string<i8>>::empty(&raw const (*this).options.extra_flags) {
            V8::set_flags_from_string(<basic_string<i8>>::c_str(&raw const (*this).options.extra_flags));
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).compilation_cache, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).lazy, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).flush_bytecode, false);
        let bytecode_array: Handle<BytecodeArray> = if (*this).options.module {
            check!((*this).options.top_level && !(*this).options.wrap, c"options_.top_level && !options_.wrap");
            let module = Self::compile_module(this, <basic_string<i8>>::c_str(&raw const source_code));
            Self::get_bytecode_array_for_module(this, module)
        } else if (*this).options.print_callee {
            Self::get_bytecode_array_of_callee(this, <basic_string<i8>>::c_str(&raw const source_code))
        } else {
            let script = Self::compile_script(this, <basic_string<i8>>::c_str(&raw const source_code));
            if (*this).options.top_level {
                Self::get_bytecode_array_for_script(this, script)
            } else {
                Self::run(this, script);
                Self::get_bytecode_array_for_global(this, test_function_name)
            }
        };
        Self::print_code_snippet(this, stream, snippet);
        Self::print_bytecode_array(this, stream, bytecode_array);
        basic_ostream::shl(stream, Some(endl));
    }
}
