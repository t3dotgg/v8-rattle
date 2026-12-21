// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-expectations-printer.cc, test/unittests/interpreter/bytecode-expectations-printer.h

use crate::copies::lib::istream::{getline, istream};
use crate::include::v8_function::Function;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::{Module, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource};
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::{dec_plain, hex_plain, ios, ios_base};
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, unreachable};
use crate::src::codegen::bailout_reason::{get_abort_reason, is_valid_abort_reason};
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged, handle};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_operands::{OperandSize, OperandType};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::module;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImpl, cast, try_cast_object};
use crate::src::objects::contexts::ContextField;
use crate::src::objects::fixed_array::TrustedFixedArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{CastTraitsString, HeapObject, is_heap_number, is_string};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, print_instance_type};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::runtime::runtime::Runtime;
use crate::src::utils::ostreams::{AsEscapedUC16ForJSON, print_as_escaped_uc16_for_json};
use crate::test_::unittests::interpreter::bytecode_expectations_parser::BytecodeExpectationsHeaderOptions;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::EMBEDDED_FEEDBACK_OPERAND_INDEX, src::common::globals::UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
    src::copies::base::macros::is_aligned_i32_i32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeExpectationsPrinter {
    pub isolate: Ptr<Isolate>,
    pub options: BytecodeExpectationsHeaderOptions,
}

impl BytecodeExpectationsPrinter {
    #[inline]
    pub unsafe fn destroy(&self) { self.options.destroy(); }

    #[inline]
    pub unsafe fn new(i: Ptr<Isolate>) -> Self {
        Self { isolate: i, options: BytecodeExpectationsHeaderOptions::new() }
    }

    #[inline]
    pub unsafe fn set_options(&self, options: Ptr<BytecodeExpectationsHeaderOptions>) { self.options.assign(options); }

    #[inline]
    pub unsafe fn i_isolate(&self) -> Ptr<isolate::Isolate> { self.isolate.cast() }
}

impl rt::Destroy for BytecodeExpectationsPrinter {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeExpectationsPrinter) { BytecodeExpectationsPrinter::destroy(&*this) }
}

pub unsafe fn name_for_native_context_intrinsic_index(idx: u32) -> Ptr<i8> {
    match ContextField::try_from_raw(idx) {
        Some(ContextField::REFLECT_APPLY_INDEX) => c"reflect_apply".p(),
        Some(ContextField::REFLECT_CONSTRUCT_INDEX) => c"reflect_construct".p(),
        _ => c"UnknownIntrinsicIndex".p(),
    }
}

pub static BYTECODE_EXPECTATIONS_PRINTER_INDENT: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"  ".as_ptr()));

impl BytecodeExpectationsPrinter {
    pub unsafe fn v8_string_from_utf8(&self, data: Ptr<i8>) -> Local<String> {
        Ptr::to(&mut String::new_from_utf8(self.isolate, data, NewStringType::Normal, -1)).to_local_checked()
    }

    pub unsafe fn wrap_code_in_function(&self, ret: Ptr<string>, function_name: Ptr<i8>, function_body: Ptr<string>) {
        rt::object!(program_stream = ostringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_string(
                        print_str(
                            print_str(print_str(program_stream.cast(), c"function ".p()), function_name),
                            c"() {".p(),
                        ),
                        function_body,
                    ),
                    c"}\n".p(),
                ),
                function_name,
            ),
            c"();".p(),
        );
        program_stream.str(ret);
    }

    pub unsafe fn compile_script(&self, program: Ptr<i8>) -> Local<Script> {
        let source = self.v8_string_from_utf8(program);
        Ptr::to(&mut Script::compile(self.isolate.get_current_context(), source, Ptr::null())).to_local_checked()
    }

    pub unsafe fn compile_module(&self, program: Ptr<i8>) -> Local<Module> {
        rt::local!(
            origin =
                ScriptOrigin::construct(Local::new(), 0, 0, false, -1, Local::new(), false, false, true, Local::new())
        );
        rt::scoped!(
            ScriptCompilerSource,
            source =
                ScriptCompilerSource::with_origin(self.v8_string_from_utf8(program), origin, Ptr::null(), Ptr::null())
        );
        Ptr::to(&mut ScriptCompiler::compile_module(
            self.isolate,
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked()
    }

    pub unsafe fn run(&self, script: Local<Script>) { script.run(self.isolate.get_current_context()); }

    pub unsafe fn get_bytecode_array_for_global(&self, global_name: Ptr<i8>) -> Handle_2<BytecodeArray> {
        let context = self.isolate.get_current_context();
        let v8_global_name = self.v8_string_from_utf8(global_name);
        let function = Local::<Function>::cast(
            Ptr::to(&mut context.global().get(context, Local::from_local(v8_global_name))).to_local_checked(),
        );
        let js_function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(
            Utils::open_direct_handle_function(function.deref()),
        );
        let bytecodes = handle::<_, Handle_2<BytecodeArray>>(
            js_function.shared().get_bytecode_array_isolate(self.i_isolate()),
            self.i_isolate(),
        );
        bytecodes
    }

    pub unsafe fn get_bytecode_array_for_module(&self, module: Local<Module>) -> Handle_2<BytecodeArray> {
        let i_module = Utils::open_direct_handle_module(module.deref());
        handle(
            cast::<SourceTextModule, module::Module, _, DirectHandle<SourceTextModule>>(i_module)
                .get_shared_function_info()
                .get_bytecode_array_isolate(self.i_isolate()),
            self.i_isolate(),
        )
    }

    pub unsafe fn get_bytecode_array_for_script(&self, script: Local<Script>) -> Handle_2<BytecodeArray> {
        let js_function = Utils::open_direct_handle_script(script.deref());
        handle(js_function.shared().get_bytecode_array_isolate(self.i_isolate()), self.i_isolate())
    }

    pub unsafe fn get_bytecode_array_of_callee(&self, source_code: Ptr<i8>) -> Handle_2<BytecodeArray> {
        let context = self.isolate.get_current_context();
        let script = Ptr::to(&mut Script::compile(
            context,
            Ptr::to(&mut String::new_from_utf8(self.isolate, source_code, NewStringType::Normal, -1))
                .to_local_checked(),
            Ptr::null(),
        ))
        .to_local_checked();
        let i_object =
            Utils::open_direct_handle_data(Ptr::to(&mut script.run(context)).to_local_checked().deref().cast());
        let js_function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(i_object);
        check!(js_function.shared().has_bytecode_array(), c"js_function->shared()->HasBytecodeArray()");
        handle(js_function.shared().get_bytecode_array_isolate(self.i_isolate()), self.i_isolate())
    }

    pub unsafe fn print_escaped_string(&self, stream: Ptr<ostream>, string: Ptr<string>) {
        for c in rt::values(string.begin().__i, string.end().__i) {
            match c as u8 {
                b'"' => {
                    print_str(stream, c"\\\"".p());
                }
                b'\\' => {
                    print_str(stream, c"\\\\".p());
                }
                _ => {
                    print_i8(stream, c);
                }
            }
        }
    }

    pub unsafe fn print_bytecode_operand(
        &self,
        stream: Ptr<ostream>,
        bytecode_iterator: Ptr<BytecodeArrayIterator>,
        bytecode: Ptr<Bytecode>,
        op_index: i32,
        parameter_count: i32,
    ) {
        let op_type = Bytecodes::get_operand_type(*bytecode, op_index);
        let op_size = Bytecodes::get_operand_size(*bytecode, op_index, bytecode_iterator.current_operand_scale());
        let size_tag: Ptr<i8> = match op_size {
            OperandSize::Byte => c"8".p(),
            OperandSize::Short => c"16".p(),
            OperandSize::Quad => c"32".p(),
            _ => unreachable!(),
        };
        if Bytecodes::is_register_operand_type(op_type) {
            let register_value = bytecode_iterator.get_register_operand(op_index);
            print_i8(stream, b'R' as i8);
            if !matches!(op_size, OperandSize::Byte) {
                print_str(stream, size_tag);
            }
            if register_value.is_current_context() {
                print_str(stream, c"(context)".p());
            } else if register_value.is_function_closure() {
                print_str(stream, c"(closure)".p());
            } else if register_value.is_parameter() {
                let parameter_index = register_value.to_parameter_index();
                if parameter_index == 0 {
                    print_str(stream, c"(this)".p());
                } else {
                    print_i8(print_str(stream, c"(arg".p()).shl_i32(parameter_index.wrapping_sub(1)), b')' as i8);
                }
            } else {
                print_i8(print_i8(stream, b'(' as i8).shl_i32(register_value.index()), b')' as i8);
            }
        } else {
            match op_type {
                OperandType::Flag8 => {
                    print_i8(print_str(print_str(stream, c"Flag".p()), size_tag), b'(' as i8);
                    print_str(stream, c"0x".p())
                        .shl_2(Some(hex_plain))
                        .shl_u32(bytecode_iterator.get_flag8_operand(op_index))
                        .shl_2(Some(dec_plain));
                }
                OperandType::Flag16 => {
                    print_i8(print_str(print_str(stream, c"Flag".p()), size_tag), b'(' as i8);
                    print_str(stream, c"0x".p())
                        .shl_2(Some(hex_plain))
                        .shl_u32(bytecode_iterator.get_flag16_operand(op_index))
                        .shl_2(Some(dec_plain));
                }
                OperandType::EmbeddedFeedback => {
                    // Ignore embedded feedback bytes in bytecode expectation test.
                    rt::dcheck!(Bytecodes::is_embedded_feedback_bytecode(*bytecode));
                    rt::dcheck!(
                        op_index
                            == if Bytecodes::is_unary_op_with_embedded_feedback(*bytecode) {
                                UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX
                            } else {
                                EMBEDDED_FEEDBACK_OPERAND_INDEX
                            }
                    );
                    print_str(stream, c"EmbeddedFeedback(".p());
                }
                OperandType::ConstantPoolIndex => {
                    print_i8(print_str(print_i8(stream, b'U' as i8), size_tag), b'(' as i8);
                    stream.shl_u32(bytecode_iterator.get_constant_pool_index_operand(op_index));
                    let constant = bytecode_iterator.get_constant_for_operand(op_index, self.i_isolate());
                    print_str(stream, c":".p());
                    // For strings, just print the value, since the instance type isn't that
                    // interesting (and is in the constant pool if we need it).
                    let mut string = Handle_2::<crate::src::objects::string::String>::new();
                    if try_cast_object::<_, CastTraitsImpl<crate::src::objects::string::String>, CastTraitsString>(
                        constant,
                        string.p(),
                    ) {
                        self.print_v8_string(stream, string.deref());
                    } else {
                        // Otherwise print the full constant with instance type, same as in
                        // the constant pool. This is a bit redundant with the constant pool
                        // printing and the index, but it can help align diffs a bit better if
                        // the constant pool changes.
                        self.print_constant(stream, DirectHandle::from_handle(constant));
                    }
                }
                OperandType::FeedbackSlot => {
                    print_str(stream, c"FBV".p());
                    if !matches!(op_size, OperandSize::Byte) {
                        print_str(stream, size_tag);
                    }
                    print_i8(stream, b'(' as i8);
                    stream.shl_u32(bytecode_iterator.get_feedback_slot_operand(op_index));
                }
                OperandType::ContextSlot => {
                    print_i8(print_str(print_i8(stream, b'C' as i8), size_tag), b'(' as i8);
                    stream.shl_u32(bytecode_iterator.get_context_slot_operand(op_index));
                }
                OperandType::CoverageSlot => {
                    print_i8(print_str(print_i8(stream, b'c' as i8), size_tag), b'(' as i8);
                    stream.shl_u32(bytecode_iterator.get_coverage_slot_operand(op_index));
                }
                OperandType::UImm => {
                    print_i8(print_str(print_i8(stream, b'U' as i8), size_tag), b'(' as i8);
                    stream.shl_u32(bytecode_iterator.get_unsigned_immediate_operand(op_index));
                }
                OperandType::Imm => {
                    print_i8(print_str(print_i8(stream, b'I' as i8), size_tag), b'(' as i8);
                    stream.shl_i32(bytecode_iterator.get_immediate_operand(op_index));
                }
                OperandType::RegCount => {
                    print_i8(print_str(print_str(stream, c"RegCount".p()), size_tag), b'(' as i8);
                    stream.shl_u32(bytecode_iterator.get_register_count_operand(op_index));
                }
                OperandType::RuntimeId => {
                    print_i8(print_str(print_i8(stream, b'U' as i8), size_tag), b'(' as i8);
                    let id = bytecode_iterator.get_runtime_id_operand(op_index);
                    print_str(print_str(stream, c"Runtime::k".p()), Runtime::function_for_id(id).name);
                }
                OperandType::IntrinsicId => {
                    print_i8(print_str(print_i8(stream, b'U' as i8), size_tag), b'(' as i8);
                    let id = bytecode_iterator.get_intrinsic_id_operand(op_index);
                    print_str(print_str(stream, c"Runtime::k".p()), Runtime::function_for_id(id).name);
                }
                OperandType::NativeContextIndex => {
                    print_i8(print_str(print_i8(stream, b'U' as i8), size_tag), b'(' as i8);
                    let idx = bytecode_iterator.get_native_context_index_operand(op_index);
                    print_str(print_str(stream, c"%".p()), name_for_native_context_intrinsic_index(idx));
                }
                OperandType::AbortReason => {
                    print_i8(print_str(print_i8(stream, b'U' as i8), size_tag), b'(' as i8);
                    let reason = bytecode_iterator.get_abort_reason_operand(op_index);
                    if is_valid_abort_reason(reason as i32) {
                        print_str(print_str(stream, c"AbortReason::".p()), get_abort_reason(reason));
                    } else {
                        print_str(stream, c"Invalid abort reason: ".p()).shl_i32(reason as i32);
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
        &self,
        stream: Ptr<ostream>,
        bytecode_iterator: Ptr<BytecodeArrayIterator>,
        parameter_count: i32,
    ) {
        let bytecode = bytecode_iterator.current_bytecode();
        let operand_scale = bytecode_iterator.current_operand_scale();
        if Bytecodes::operand_scale_requires_prefix_bytecode(operand_scale) {
            let prefix = Bytecodes::operand_scale_to_prefix_bytecode(operand_scale);
            print_str(print_str(print_str(stream, c"B(".p()), Bytecodes::to_string(prefix)), c"), ".p());
        }
        print_i8(print_str(print_str(stream, c"B(".p()), Bytecodes::to_string(bytecode)), b')' as i8);
        let operands_count = Bytecodes::number_of_operands(bytecode);
        for op_index in 0..operands_count {
            print_str(stream, c", ".p());
            self.print_bytecode_operand(stream, bytecode_iterator, bytecode.p(), op_index, parameter_count);
        }
    }

    pub unsafe fn print_source_position(
        &self,
        stream: Ptr<ostream>,
        source_iterator: Ptr<SourcePositionTableIterator>,
        bytecode_offset: i32,
    ) {
        if !source_iterator.done() && source_iterator.code_offset() == bytecode_offset {
            print___iom_t6(print_str(stream, c"/* ".p()), setw(POSITION_WIDTH as i32))
                .shl_i32(source_iterator.source_position().script_offset());
            if source_iterator.is_statement() {
                print_str(
                    stream,
                    (if source_iterator.is_breakable() {
                        Ptr::new(rt::literal(b" S> */ \0"))
                    } else {
                        Ptr::new(rt::literal(b" s> */ \0"))
                    })
                    .cast(),
                );
            } else {
                print_str(
                    stream,
                    (if source_iterator.is_breakable() {
                        Ptr::new(rt::literal(b" E> */ \0"))
                    } else {
                        Ptr::new(rt::literal(b" e> */ \0"))
                    })
                    .cast(),
                );
            }
            source_iterator.advance();
        } else {
            print_str(
                print_i8(print___iom_t6(print_str(stream, c"   ".p()), setw(POSITION_WIDTH as i32)), b' ' as i8),
                c"       ".p(),
            );
        }
    }
}

pub const POSITION_WIDTH: usize = 4;

impl BytecodeExpectationsPrinter {
    pub unsafe fn print_v8_string(&self, stream: Ptr<ostream>, string: Tagged<crate::src::objects::string::String>) {
        print_i8(stream, b'"' as i8);
        let mut i: i32 = 0;
        let length = string.length() as i32;
        while i < length {
            print_as_escaped_uc16_for_json(stream, Ptr::to(&mut AsEscapedUC16ForJSON::new(string.get(i as u32))));
            i += 1;
        }
        print_i8(stream, b'"' as i8);
    }

    pub unsafe fn print_constant(&self, stream: Ptr<ostream>, constant: DirectHandle<Object, Handle<Object>>) {
        if is_smi_object(constant.deref_object()) {
            print_str(stream, c"Smi [".p());
            Smi::smi_print(cast::<Smi, Object, _, _>(constant.deref_object()), stream);
            print_str(stream, c"]".p());
        } else {
            print_instance_type(
                stream,
                cast::<HeapObject, Object, _, TaggedHeapObject>(constant.deref_object()).map().instance_type(),
            );
            if is_heap_number(constant.deref_object()) {
                print_str(stream, c" [".p());
                cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(constant.deref_object())
                    .heap_number_short_print(stream);
                print_str(stream, c"]".p());
            } else if is_string(constant.deref_object()) {
                print_str(stream, c" [".p());
                self.print_v8_string(
                    stream,
                    cast::<crate::src::objects::string::String, Object, _, _>(constant.deref_object()),
                );
                print_str(stream, c"]".p());
            }
        }
    }

    pub unsafe fn print_frame_size(&self, stream: Ptr<ostream>, bytecode_array: DirectHandle<BytecodeArray>) {
        let frame_size = bytecode_array.frame_size();
        rt::dcheck!(is_aligned_i32_i32(frame_size, SYSTEM_POINTER_SIZE));
        print_i8(
            print_str(
                print_str(stream, c"frame size: ".p()).shl_i32(frame_size / SYSTEM_POINTER_SIZE),
                c"\nparameter count: ".p(),
            )
            .shl_u16(bytecode_array.parameter_count()),
            b'\n' as i8,
        );
    }

    pub unsafe fn print_bytecode_sequence(&self, stream: Ptr<ostream>, bytecode_array: Handle_2<BytecodeArray>) {
        print_str(
            print_str(stream, c"bytecode array length: ".p()).shl_i32(bytecode_array.length()),
            c"\nbytecodes: [\n".p(),
        );
        rt::local!(
            source_iterator = SourcePositionTableIterator::construct(
                bytecode_array.source_position_table(),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        rt::object!(bytecode_iterator = BytecodeArrayIterator::construct(bytecode_array, 0));
        while !bytecode_iterator.done() {
            print_str(stream, *BYTECODE_EXPECTATIONS_PRINTER_INDENT.p());
            self.print_source_position(stream, source_iterator, bytecode_iterator.current_offset());
            self.print_bytecode(stream, bytecode_iterator, bytecode_array.parameter_count() as i32);
            print_str(stream, c",\n".p());
            bytecode_iterator.advance();
        }
        print_str(stream, c"]\n".p());
    }

    pub unsafe fn print_constant_pool(&self, stream: Ptr<ostream>, constant_pool: Tagged<TrustedFixedArray>) {
        print_str(stream, c"constant pool: [\n".p());
        let num_constants = *Ptr::to(&mut constant_pool.length()).value_move();
        if num_constants > 0 {
            for i in 0..num_constants {
                print_str(stream, *BYTECODE_EXPECTATIONS_PRINTER_INDENT.p());
                self.print_constant(stream, direct_handle_tagged(constant_pool.get(i), self.i_isolate()));
                print_str(stream, c",\n".p());
            }
        }
        print_str(stream, c"]\n".p());
    }

    pub unsafe fn print_code_snippet(&self, stream: Ptr<ostream>, body: Ptr<string>) {
        print_str(stream, c"snippet: \"\n".p());
        rt::object!(body_stream = stringstream::construct_with_string_copy(body, ios_base::IN | ios_base::OUT));
        rt::scoped!(string, body_line = string::new());
        while rt::virtual_base::<istream, ios>(getline(body_stream.cast(), body_line.p()), -3).to_bool() {
            print_str(stream, *BYTECODE_EXPECTATIONS_PRINTER_INDENT.p());
            self.print_escaped_string(stream, body_line.p());
            print_i8(stream, b'\n' as i8);
        }
        print_str(stream, c"\"\n".p());
    }

    pub unsafe fn print_handlers(&self, stream: Ptr<ostream>, bytecode_array: DirectHandle<BytecodeArray>) {
        print_str(stream, c"handlers: [\n".p());
        rt::local!(table = HandlerTable::construct_from_bytecode_array(bytecode_array.deref()));
        let mut i: u32 = 0;
        let num_entries = table.number_of_range_entries();
        while i < num_entries {
            print_str(
                print_str(
                    print_str(print_str(stream, c"  [".p()).shl_i32(table.get_range_start(i)), c", ".p())
                        .shl_i32(table.get_range_end(i)),
                    c", ".p(),
                )
                .shl_i32(table.get_range_handler(i)),
                c"],\n".p(),
            );
            i += 1;
        }
        print_str(stream, c"]\n".p());
    }

    pub unsafe fn print_bytecode_array(&self, stream: Ptr<ostream>, bytecode_array: Handle_2<BytecodeArray>) {
        self.print_frame_size(stream, DirectHandle::from_handle(bytecode_array));
        self.print_bytecode_sequence(stream, bytecode_array);
        self.print_constant_pool(stream, bytecode_array.constant_pool());
        self.print_handlers(stream, DirectHandle::from_handle(bytecode_array));
    }
}

pub static DEFAULT_TOP_FUNCTION_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"__genbckexp_wrapper__".as_ptr()));

impl BytecodeExpectationsPrinter {
    pub unsafe fn print_expectation(&self, stream: Ptr<ostream>, snippet: Ptr<string>) {
        let test_function_name: Ptr<i8> = if self.options.test_function_name.empty() {
            *DEFAULT_TOP_FUNCTION_NAME.p()
        } else {
            self.options.test_function_name.c_str()
        };
        let mut source_code = rt::room!(string);
        if self.options.wrap {
            self.wrap_code_in_function(source_code.p(), test_function_name, snippet);
        } else {
            source_code = string::new_copy(snippet);
        }
        let _source_code = rt::guard(source_code.p());
        rt::object!(save_flags = SaveFlags::construct());
        if !self.options.extra_flags.empty() {
            V8::set_flags_from_string(self.options.extra_flags.c_str());
        }
        V8_FLAGS.compilation_cache.set(false);
        V8_FLAGS.lazy.set(false);
        V8_FLAGS.flush_bytecode.set(false);
        let bytecode_array: Handle_2<BytecodeArray> = if self.options.module {
            check!(self.options.top_level && !self.options.wrap, c"options_.top_level && !options_.wrap");
            let module = self.compile_module(source_code.c_str());
            self.get_bytecode_array_for_module(module)
        } else if self.options.print_callee {
            self.get_bytecode_array_of_callee(source_code.c_str())
        } else {
            let script = self.compile_script(source_code.c_str());
            if self.options.top_level {
                self.get_bytecode_array_for_script(script)
            } else {
                self.run(script);
                self.get_bytecode_array_for_global(test_function_name)
            }
        };
        self.print_code_snippet(stream, snippet);
        self.print_bytecode_array(stream, bytecode_array);
        stream.shl(Some(endl_plain));
    }
}
