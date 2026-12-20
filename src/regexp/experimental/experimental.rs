// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/experimental/experimental.cc, src/regexp/experimental/experimental.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_ref_T_570_f4cff, endl_i8_char_traits_i8, op_shl_StdoutStream_Tagged_String__0,
    op_shl_i8_array_ref,
};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_CheckOnFailure_usize;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_02473;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::allocation_type;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    SbxCast, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, RegExpData};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::regexp::experimental::experimental_bytecode::Instruction;
use crate::src::regexp::experimental::experimental_compiler::ExperimentalCompiler;
use crate::src::regexp::experimental::experimental_interpreter::ExperimentalRegExpInterpreter;
use crate::src::regexp::regexp::{CompileData, RegExp, RegExp_CallOrigin};
use crate::src::regexp::regexp_ast::{Capture, Tree};
use crate::src::regexp::regexp_parser::Parser;
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::src::zone::zone_list::ZoneList;

impl ExperimentalRegExp {
    /// Initialization & Compilation
    /// -------------------------------------------------------------------------
    /// Check whether a parsed regexp pattern can be compiled and executed by the
    /// EXPERIMENTAL engine.
    /// TODO(mbid, v8:10765): This walks the Tree, but it could also be
    /// checked on the fly in the parser.  Not done currently because walking the
    /// AST again is more flexible and less error prone (but less performant).
    pub unsafe fn CanBeHandled(
        tree: *mut Tree,
        original_source: DirectHandle<String_>,
        flags: Flags<i32, i32>,
        capture_count: i32,
    ) -> bool {
        let can_be_handled = ExperimentalCompiler::CanBeHandled(tree, flags, capture_count);
        if !can_be_handled && (*v8_flags.p()).trace_experimental_regexp_engine.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    __Cr_op_shl_StdoutStream_ref_T_570_f4cff::<String_>(
                        op_shl_i8_array_ref::<StdoutStream, 47>(
                            t_1.live(),
                            c"Pattern not supported by experimental engine: ".as_ptr() as *const [i8; 47],
                        ),
                        original_source,
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        can_be_handled
    }

    pub unsafe fn Initialize(
        isolate: *mut Isolate,
        re: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String_>,
        escaped_source: DirectHandle<String_>,
        flags: Flags<i32, i32>,
        capture_count: i32,
        named_captures: *mut ZoneVector<*mut Capture>,
    ) {
        if (*v8_flags.p()).trace_experimental_regexp_engine.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_Tagged_String__0(
                        op_shl_i8_array_ref::<StdoutStream, 34>(
                            t_1.live(),
                            c"Initializing experimental regexp ".as_ptr() as *const [i8; 34],
                        ),
                        original_source.internal_op_deref_const_6bcd5(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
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

    pub unsafe fn IsCompiled(re_data: DirectHandle<IrRegExpData>, isolate: *mut Isolate) -> bool {
        IrRegExpData::has_bytecode(
            re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ExperimentalRegExp_IsCompiled_kIsLatin1,
        )
    }
}

pub const ExperimentalRegExp_IsCompiled_kIsLatin1: bool = true;

pub unsafe fn VectorToByteArray_Instruction(
    isolate: *mut Isolate,
    data: base_Vector_02473<Instruction>,
) -> DirectHandle<TrustedByteArray> {
    let byte_length = checked_cast_u32_CheckOnFailure_usize(size_of::<Instruction>().wrapping_mul(data.size()));
    let byte_array = DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            byte_length,
            allocation_type::kTrusted,
        ),
    );
    MemCopy(
        PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            byte_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        ) as *mut rt::c_void,
        data.begin() as *const rt::c_void,
        byte_length as usize,
    );
    byte_array
}

/// Compiles source pattern, but doesn't change the regexp object.
pub unsafe fn CompileImpl(
    isolate: *mut Isolate,
    re_data: DirectHandle<IrRegExpData>,
) -> MaybeDirectHandle<TrustedByteArray> {
    rt::local!(zone, Zone);
    Zone::ctor(zone, Isolate::allocator(isolate), c"CompileImpl".as_ptr());
    let _zone = rt::guard(zone);
    let original_source = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
        RegExpData::original_source(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const RegExpData),
        isolate,
    );
    // Parse and compile the regexp source.
    let mut parse_result = CompileData::new();
    let flags = JSRegExp::AsRegExpFlags(RegExpData::flags(
        re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const RegExpData,
    ));
    let parse_success = Parser::ParseRegExpFromHeapString(isolate, zone, original_source, flags, &raw mut parse_result);
    if !parse_success {
        // The pattern was already parsed successfully during initialization, so
        // the only way parsing can fail now is because of stack overflow.
        RegExp::ThrowRegExpException(
            isolate,
            DirectHandle::<RegExpData>::new_T_669::<IrRegExpData>(re_data),
            parse_result.error,
        );
        return MaybeDirectHandle::<TrustedByteArray>::new();
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        parse_result.capture_count,
        IrRegExpData::capture_count(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"parse_result.capture_count == re_data->capture_count()");
    rt::local!(bytecode, ZoneList<Instruction>);
    ExperimentalCompiler::Compile(
        bytecode,
        parse_result.tree,
        JSRegExp::AsRegExpFlags(RegExpData::flags(
            re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const RegExpData
        )),
        zone,
    );
    MaybeDirectHandle::<TrustedByteArray>::new_T_259::<TrustedByteArray>(VectorToByteArray_Instruction(
        isolate,
        ZoneList::<Instruction>::ToVector(bytecode),
    ))
}

impl ExperimentalRegExp {
    pub unsafe fn Compile(isolate: *mut Isolate, re_data: DirectHandle<IrRegExpData>) -> bool {
        let original_source = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            RegExpData::original_source(
                re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const RegExpData
            ),
            isolate,
        );
        if (*v8_flags.p()).trace_experimental_regexp_engine.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_Tagged_String__0(
                        op_shl_i8_array_ref::<StdoutStream, 31>(
                            t_1.live(),
                            c"Compiling experimental regexp ".as_ptr() as *const [i8; 31],
                        ),
                        original_source.internal_op_deref_const_6bcd5(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        let mut bytecode = DirectHandle::<TrustedByteArray>::new();
        if !CompileImpl(isolate, re_data).internal_ToHandle_T_const_282_87837(&raw mut bytecode) {
            return false;
        }
        IrRegExpData::SetBytecodeForExperimental(
            re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            bytecode.internal_op_deref_const_6bcd5(),
        );
        true
    }
}

pub unsafe fn AsInstructionSequence(
    raw_bytes: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
) -> base_Vector_02473<Instruction> {
    let inst_begin = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
        raw_bytes.op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
    ) as *mut Instruction;
    let raw_bytes_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
        raw_bytes.op_arrow() as *const TrustedFixedArrayBase,
    ));
    let inst_num = (raw_bytes_len as usize / size_of::<Instruction>()) as u32;
    base_Vector_02473::<Instruction>::new_T_usize(inst_begin, inst_num as usize)
}

pub unsafe fn ExecRawImpl(
    isolate: *mut Isolate,
    call_origin: RegExp_CallOrigin,
    bytecode: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
    subject: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    capture_count: i32,
    output_registers: *mut i32,
    output_register_count: i32,
    subject_index: i32,
) -> i32 {
    // TODO(cbruni): remove once gcmole is fixed.
    let register_count_per_match = JSRegExp::RegistersForCaptureCount(capture_count);
    rt::local!(zone, Zone);
    Zone::ctor(zone, Isolate::allocator(isolate), c"ExecRawImpl".as_ptr());
    let _zone = rt::guard(zone);
    let result = ExperimentalRegExpInterpreter::FindMatches(
        isolate,
        call_origin,
        bytecode,
        register_count_per_match,
        subject,
        subject_index,
        output_registers,
        output_register_count,
        zone,
    );
    result
}

impl ExperimentalRegExp {
    /// Returns the number of matches.
    pub unsafe fn ExecRaw(
        isolate: *mut Isolate,
        call_origin: RegExp_CallOrigin,
        regexp_data: internal_Tagged_c3d49<IrRegExpData, Tagged_HeapObject>,
        subject: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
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
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_Tagged_String__0(
                        op_shl_i8_array_ref::<StdoutStream, 31>(
                            t_1.live(),
                            c"Executing experimental regexp ".as_ptr() as *const [i8; 31],
                        ),
                        RegExpData::original_source(regexp_data.op_arrow() as *const RegExpData),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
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
    /// Execution:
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
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, isolate);
        let _no_js = rt::guard(no_js);
        let subject_string = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            Tagged_Object::new_usize(subject),
            SourceLocation::CurrentIfDebug(),
        );
        let regexp_data_obj = SbxCast::<TrustedObject>(
            internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<TrustedObject>(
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

    pub unsafe fn Exec(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<IrRegExpData>,
        mut subject: DirectHandle<String_>,
        index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: u32,
    ) -> __Cr_optional_15d95<i32> {
        if !Self::IsCompiled(regexp_data, isolate) && !Self::Compile(isolate, regexp_data) {
            return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        }
        subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
        loop {
            'next: {
                let num_matches = Self::ExecRaw(
                    isolate,
                    RegExp::kFromRuntime,
                    regexp_data.internal_op_deref_const_6bcd5(),
                    subject.internal_op_deref_const_6bcd5(),
                    result_offsets_vector,
                    result_offsets_vector_length as i32,
                    index,
                );
                if num_matches > 0 {
                    return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(num_matches);
                } else if num_matches == 0 {
                    return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(num_matches);
                } else {
                    if num_matches == RegExp::kInternalRegExpRetry {
                        // Re-run execution.
                        break 'next;
                    }
                    return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
                }
            }
        }
    }

    pub unsafe fn OneshotExecRaw(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String_>,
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
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_Tagged_String__0(
                        op_shl_i8_array_ref::<StdoutStream, 44>(
                            t_1.live(),
                            c"Experimental execution (oneshot) of regexp ".as_ptr() as *const [i8; 44],
                        ),
                        RegExpData::original_source(
                            regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const RegExpData
                        ),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        let mut bytecode = DirectHandle::<TrustedByteArray>::new();
        if !CompileImpl(isolate, regexp_data).internal_ToHandle_T_const_282_87837(&raw mut bytecode) {
            return RegExp::kInternalRegExpException;
        }
        ExecRawImpl(
            isolate,
            RegExp::kFromRuntime,
            bytecode.internal_op_deref_const_6bcd5(),
            subject.internal_op_deref_const_6bcd5(),
            IrRegExpData::capture_count(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            output_registers,
            output_register_count,
            subject_index,
        )
    }

    /// Compile and execute a regexp with the experimental engine, regardless of
    /// its type tag.  The regexp itself is not changed (apart from lastIndex).
    pub unsafe fn OneshotExec(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String_>,
        subject_index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: u32,
    ) -> __Cr_optional_15d95<i32> {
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
                    return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(num_matches);
                } else if num_matches == 0 {
                    return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(num_matches);
                } else {
                    if num_matches == RegExp::kInternalRegExpRetry {
                        // Re-run execution.
                        break 'next;
                    }
                    return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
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
