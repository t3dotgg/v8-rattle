// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/experimental/experimental.cc, src/regexp/experimental/experimental.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_CheckOnFailure_usize;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::Vector_Instruction;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::allocation_type;
use crate::src::copies::base::flags::Flags;
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::copies::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b286a,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d17ec,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_ef8c4, endl_i8_char_traits_i8,
    op_shl_StdoutStream_Tagged_String__0, op_shl_StdoutStream_b0bc,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_IrRegExpData, DirectHandle_JSRegExp, DirectHandle_RegExpData, DirectHandle_String_,
    DirectHandle_TrustedByteArray,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_TrustedByteArray;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_String__Object_Tagged, SbxCast_IrRegExpData_298e, TrustedCast_TrustedObject_Object_Tagged,
};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_TrustedByteArray_4388;
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, RegExpData};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_IrRegExpData, Tagged_Object, Tagged_String_, Tagged_TrustedByteArray};
use crate::src::regexp::experimental::experimental_bytecode::Instruction;
use crate::src::regexp::experimental::experimental_compiler::ExperimentalCompiler;
use crate::src::regexp::experimental::experimental_interpreter::ExperimentalRegExpInterpreter;
use crate::src::regexp::regexp::{CompileData, RegExp, RegExp_CallOrigin};
use crate::src::regexp::regexp_ast::Tree;
use crate::src::regexp::regexp_parser::Parser;
use crate::src::sandbox::hardware_support::ExitSandboxScope;
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_Capture_ptr;
use crate::src::zone::zone_list::ZoneList_Instruction;

impl ExperimentalRegExp {
    pub unsafe fn CanBeHandled(
        tree: *mut Tree,
        original_source: DirectHandle_String_,
        flags: Flags,
        capture_count: i32,
    ) -> bool {
        let can_be_handled = ExperimentalCompiler::CanBeHandled(tree, flags, capture_count);
        if !can_be_handled && (*v8_flags.p()).trace_experimental_regexp_engine.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_b0bc(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3ed70(
                            t_1.live(),
                            c"Pattern not supported by experimental engine: ".as_ptr() as *const [i8; 47],
                        ),
                        original_source,
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        can_be_handled
    }

    pub unsafe fn Initialize(
        isolate: *mut Isolate,
        re: DirectHandle_JSRegExp,
        original_source: DirectHandle_String_,
        escaped_source: DirectHandle_String_,
        flags: Flags,
        capture_count: i32,
        named_captures: *mut ZoneVector_Capture_ptr,
    ) {
        if (*v8_flags.p()).trace_experimental_regexp_engine.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_Tagged_String__0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d17ec(
                            t_1.live(),
                            c"Initializing experimental regexp ".as_ptr() as *const [i8; 34],
                        ),
                        original_source.op_deref(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        let capture_name_map = RegExp::CreateCaptureNameMap(isolate, named_captures);
        Factory::SetRegExpExperimentalData(
            Isolate::factory(isolate),
            re,
            original_source,
            escaped_source,
            JSRegExp::AsJSRegExpFlags(flags),
            capture_count,
            capture_name_map,
        );
    }

    pub unsafe fn IsCompiled(re_data: DirectHandle_IrRegExpData, isolate: *mut Isolate) -> bool {
        IrRegExpData::has_bytecode(re_data.op_arrow().op_arrow().op_arrow(), ExperimentalRegExp_IsCompiled_kIsLatin1)
    }
}

pub const ExperimentalRegExp_IsCompiled_kIsLatin1: bool = true;

pub unsafe fn VectorToByteArray_Instruction(
    isolate: *mut Isolate,
    data: Vector_Instruction,
) -> DirectHandle_TrustedByteArray {
    let byte_length = checked_cast_u32_CheckOnFailure_usize(size_of::<Instruction>().wrapping_mul(data.size()));
    let byte_array = DirectHandle_TrustedByteArray::new_TrustedByteArray(FactoryBase_Factory::NewTrustedByteArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        byte_length,
        allocation_type::kTrusted,
    ));
    MemCopy(
        PrimitiveArrayBase_TrustedByteArray_4388::begin(
            byte_array.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        ) as *mut rt::c_void,
        data.begin() as *const rt::c_void,
        byte_length as usize,
    );
    byte_array
}

// Compiles source pattern, but doesn't change the regexp object.
pub unsafe fn CompileImpl(
    isolate: *mut Isolate,
    re_data: DirectHandle_IrRegExpData,
) -> MaybeDirectHandle_TrustedByteArray {
    let mut zone = rt::room!(Zone);
    Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CompileImpl".as_ptr());
    let _zone = rt::guard(&raw mut zone);
    let original_source = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        RegExpData::original_source(re_data.op_arrow().op_arrow().op_arrow() as *const RegExpData),
        isolate,
    );
    // Parse and compile the regexp source.
    let mut parse_result = CompileData::new();
    let flags =
        JSRegExp::AsRegExpFlags(RegExpData::flags(re_data.op_arrow().op_arrow().op_arrow() as *const RegExpData));
    let parse_success =
        Parser::ParseRegExpFromHeapString(isolate, &raw mut zone, original_source, flags, &raw mut parse_result);
    if !parse_success {
        RegExp::ThrowRegExpException(isolate, DirectHandle_RegExpData::new_IrRegExpData(re_data), parse_result.error);
        return MaybeDirectHandle_TrustedByteArray::new();
    }
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let _cmp = CmpEQImpl_i32_i32(
        parse_result.capture_count,
        IrRegExpData::capture_count(re_data.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"parse_result.capture_count == re_data->capture_count()");
    let mut bytecode = rt::room!(ZoneList_Instruction);
    ExperimentalCompiler::Compile(
        &raw mut bytecode,
        parse_result.tree,
        JSRegExp::AsRegExpFlags(RegExpData::flags(re_data.op_arrow().op_arrow().op_arrow() as *const RegExpData)),
        &raw mut zone,
    );
    MaybeDirectHandle_TrustedByteArray::new_TrustedByteArray_DirectHandle_TrustedByteArray(
        VectorToByteArray_Instruction(isolate, ZoneList_Instruction::ToVector(&raw const bytecode)),
    )
}

impl ExperimentalRegExp {
    pub unsafe fn Compile(isolate: *mut Isolate, re_data: DirectHandle_IrRegExpData) -> bool {
        let original_source = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            RegExpData::original_source(re_data.op_arrow().op_arrow().op_arrow() as *const RegExpData),
            isolate,
        );
        if (*v8_flags.p()).trace_experimental_regexp_engine.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_Tagged_String__0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b286a(
                            t_1.live(),
                            c"Compiling experimental regexp ".as_ptr() as *const [i8; 31],
                        ),
                        original_source.op_deref(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        let mut bytecode = DirectHandle_TrustedByteArray::new();
        if !CompileImpl(isolate, re_data).ToHandle_TrustedByteArray(&raw mut bytecode) {
            return false;
        }
        IrRegExpData::SetBytecodeForExperimental(
            re_data.op_arrow().op_arrow().op_arrow(),
            isolate,
            bytecode.op_deref(),
        );
        true
    }
}

pub unsafe fn AsInstructionSequence(raw_bytes: Tagged_TrustedByteArray) -> Vector_Instruction {
    let inst_begin = PrimitiveArrayBase_TrustedByteArray_4388::begin(
        raw_bytes.op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
    ) as *mut Instruction;
    let raw_bytes_len = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
        &raw const (*raw_bytes.op_arrow()).base.base,
    ));
    let inst_num = (raw_bytes_len as usize / size_of::<Instruction>()) as u32;
    Vector_Instruction::new(inst_begin, inst_num as usize)
}

pub unsafe fn ExecRawImpl(
    isolate: *mut Isolate,
    call_origin: RegExp_CallOrigin,
    bytecode: Tagged_TrustedByteArray,
    subject: Tagged_String_,
    capture_count: i32,
    output_registers: *mut i32,
    output_register_count: i32,
    subject_index: i32,
) -> i32 {
    // TODO(cbruni): remove once gcmole is fixed.
    let register_count_per_match = JSRegExp::RegistersForCaptureCount(capture_count);
    let mut zone = rt::room!(Zone);
    Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"ExecRawImpl".as_ptr());
    let _zone = rt::guard(&raw mut zone);
    let result: i32 = ExperimentalRegExpInterpreter::FindMatches(
        isolate,
        call_origin,
        bytecode,
        register_count_per_match,
        subject,
        subject_index,
        output_registers,
        output_register_count,
        &raw mut zone,
    );
    result
}

impl ExperimentalRegExp {
    // Returns the number of matches.
    pub unsafe fn ExecRaw(
        isolate: *mut Isolate,
        call_origin: RegExp_CallOrigin,
        regexp_data: Tagged_IrRegExpData,
        subject: Tagged_String_,
        output_registers: *mut i32,
        output_register_count: i32,
        subject_index: i32,
    ) -> i32 {
        rt::check!(
            (*v8_flags.p()).enable_experimental_regexp_engine.to_bool(),
            V8_Fatal,
            c"v8_flags.enable_experimental_regexp_engine"
        );
        if (*v8_flags.p()).trace_experimental_regexp_engine.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_Tagged_String__0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b286a(
                            t_1.live(),
                            c"Executing experimental regexp ".as_ptr() as *const [i8; 31],
                        ),
                        RegExpData::original_source(regexp_data.op_arrow() as *const RegExpData),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        let bytecode = IrRegExpData::bytecode(regexp_data.op_arrow(), ExperimentalRegExp_ExecRaw_kIsLatin1);
        ExecRawImpl(
            isolate,
            call_origin,
            bytecode,
            subject,
            IrRegExpData::capture_count(regexp_data.op_arrow()),
            output_registers,
            output_register_count,
            subject_index,
        )
    }
}

pub const ExperimentalRegExp_ExecRaw_kIsLatin1: bool = true;

impl ExperimentalRegExp {
    pub unsafe fn MatchForCallFromJs(
        subject: usize,
        start_position: i32,
        input_start: usize,
        input_end: usize,
        output_registers: *mut i32,
        output_register_count: i32,
        call_origin: RegExp_CallOrigin,
        isolate: *mut Isolate,
        regexp_data: usize,
    ) -> i32 {
        // TODO(422992937): investigate running the interpreter in sandboxed mode.
        let unsandboxed = ExitSandboxScope::new();
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
        let _no_js = rt::guard(&raw mut no_js);
        let subject_string =
            Cast_String__Object_Tagged(Tagged_Object::new_usize(subject), SourceLocation::CurrentIfDebug());
        let regexp_data_obj = SbxCast_IrRegExpData_298e(
            TrustedCast_TrustedObject_Object_Tagged(
                Tagged_Object::new_usize(regexp_data),
                SourceLocation::CurrentIfDebug(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::ExecRaw(
            isolate,
            RegExp::kFromJs,
            regexp_data_obj,
            subject_string,
            output_registers,
            output_register_count,
            start_position,
        )
    }

    // static
    pub unsafe fn Exec(
        isolate: *mut Isolate,
        regexp_data: DirectHandle_IrRegExpData,
        mut subject: DirectHandle_String_,
        index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: u32,
    ) -> optional_i32 {
        if !Self::IsCompiled(regexp_data, isolate) && !Self::Compile(isolate, regexp_data) {
            return optional_i32::__Cr_new_c1160();
        }
        subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
        loop {
            'next: {
                let num_matches = Self::ExecRaw(
                    isolate,
                    RegExp::kFromRuntime,
                    regexp_data.op_deref(),
                    subject.op_deref(),
                    result_offsets_vector,
                    result_offsets_vector_length as i32,
                    index,
                );
                if num_matches > 0 {
                    return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(num_matches);
                } else if num_matches == 0 {
                    return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(num_matches);
                } else {
                    if num_matches == RegExp::kInternalRegExpRetry {
                        // Re-run execution.
                        break 'next;
                    }
                    return optional_i32::__Cr_new_c1160();
                }
            }
        }
    }

    pub unsafe fn OneshotExecRaw(
        isolate: *mut Isolate,
        regexp_data: DirectHandle_IrRegExpData,
        subject: DirectHandle_String_,
        output_registers: *mut i32,
        output_register_count: i32,
        subject_index: i32,
    ) -> i32 {
        rt::check!(
            (*v8_flags.p()).enable_experimental_regexp_engine_on_excessive_backtracks.to_bool(),
            V8_Fatal,
            c"v8_flags.enable_experimental_regexp_engine_on_excessive_backtracks"
        );
        if (*v8_flags.p()).trace_experimental_regexp_engine.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_Tagged_String__0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_ef8c4(
                            t_1.live(),
                            c"Experimental execution (oneshot) of regexp ".as_ptr() as *const [i8; 44],
                        ),
                        RegExpData::original_source(regexp_data.op_arrow().op_arrow().op_arrow() as *const RegExpData),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        let mut bytecode = DirectHandle_TrustedByteArray::new();
        if !CompileImpl(isolate, regexp_data).ToHandle_TrustedByteArray(&raw mut bytecode) {
            return RegExp::kInternalRegExpException;
        }
        ExecRawImpl(
            isolate,
            RegExp::kFromRuntime,
            bytecode.op_deref(),
            subject.op_deref(),
            IrRegExpData::capture_count(regexp_data.op_arrow().op_arrow().op_arrow()),
            output_registers,
            output_register_count,
            subject_index,
        )
    }

    pub unsafe fn OneshotExec(
        isolate: *mut Isolate,
        regexp_data: DirectHandle_IrRegExpData,
        subject: DirectHandle_String_,
        subject_index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: u32,
    ) -> optional_i32 {
        loop {
            'next: {
                let num_matches = Self::OneshotExecRaw(
                    isolate,
                    regexp_data,
                    subject,
                    result_offsets_vector,
                    result_offsets_vector_length as i32,
                    subject_index,
                );
                if num_matches > 0 {
                    return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(num_matches);
                } else if num_matches == 0 {
                    return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(num_matches);
                } else {
                    if num_matches == RegExp::kInternalRegExpRetry {
                        // Re-run execution.
                        break 'next;
                    }
                    return optional_i32::__Cr_new_c1160();
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalRegExp {
    pub _empty: u8,
}
