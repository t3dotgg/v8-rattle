// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/experimental/experimental.cc, src/regexp/experimental/experimental.h

use crate::lib::optional::optional_2;
use crate::lib::ostream::{ostream, shl, shl_4};
use crate::src::base::flags::Flags;
use crate::src::base::logging::check_3;
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::AllocationType;
use crate::src::copies::lib::ostream::{endl_plain, shl_string};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::{cast, sbx_cast, trusted_cast};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, RegExpData};
use crate::src::objects::objects::{CastTraitsIrRegExpData, Object};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::regexp::experimental::experimental_bytecode::Instruction;
use crate::src::regexp::experimental::experimental_compiler::ExperimentalCompiler;
use crate::src::regexp::experimental::experimental_interpreter::ExperimentalRegExpInterpreter;
use crate::src::regexp::regexp::{CompileData, RegExp, RegExpCallOrigin};
use crate::src::regexp::regexp_ast::{Capture, Tree};
use crate::src::regexp::regexp_parser::Parser;
use crate::src::sandbox::check::sbxcheck_eq;
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::js_regexp::RegExpDataType, src::regexp::regexp_error::Error};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalRegExp {
    pub _empty: u8,
}

impl ExperimentalRegExp {
    pub unsafe fn match_for_call_from_js_plain(
        p0: usize,
        p1: i32,
        p2: usize,
        p3: usize,
        p4: *mut i32,
        p5: i32,
        p6: i32,
        p7: *mut Isolate,
        p8: usize,
    ) -> i32 {
        Self::match_for_call_from_js(p0, p1, p2, p3, Ptr::new(p4), p5, RegExpCallOrigin::from_raw(p6), Ptr::new(p7), p8)
    }

    /// Initialization & Compilation
    /// -------------------------------------------------------------------------
    /// Check whether a parsed regexp pattern can be compiled and executed by the
    /// EXPERIMENTAL engine.
    /// TODO(mbid, v8:10765): This walks the Tree, but it could also be
    /// checked on the fly in the parser.  Not done currently because walking the
    /// AST again is more flexible and less error prone (but less performant).
    pub unsafe fn can_be_handled(
        tree: Ptr<Tree>,
        original_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
        capture_count: i32,
    ) -> bool {
        // DCHECK(v8_flags.enable_experimental_regexp_engine ||
        //     v8_flags.enable_experimental_regexp_engine_on_excessive_backtracks);
        let can_be_handled = ExperimentalCompiler::can_be_handled(tree, flags, capture_count);
        if !can_be_handled && V8_FLAGS.trace_experimental_regexp_engine.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_4::<_, _, String>(
                shl::<_, 47>(t, Ptr::new(rt::literal(b"Pattern not supported by experimental engine: \0"))),
                original_source,
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        can_be_handled
    }

    pub unsafe fn initialize(
        isolate: Ptr<Isolate>,
        re: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
        capture_count: i32,
        named_captures: Ptr<ZoneVector<Ptr<Capture>>>,
    ) {
        // DCHECK(v8_flags.enable_experimental_regexp_engine);
        if V8_FLAGS.trace_experimental_regexp_engine.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_string(
                shl::<_, 34>(t, Ptr::new(rt::literal(b"Initializing experimental regexp \0"))),
                original_source.deref(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        let capture_name_map = RegExp::create_capture_name_map(isolate, named_captures);
        isolate.factory().set_regexp_experimental_data(
            re,
            original_source,
            escaped_source,
            JSRegExp::as_js_regexp_flags(flags),
            capture_count,
            capture_name_map,
        );
    }

    // DCHECK(v8_flags.enable_experimental_regexp_engine);
    // DCHECK_EQ(re_data->type_tag(), RegExpData::Type::EXPERIMENTAL);
    pub unsafe fn is_compiled(re_data: DirectHandle<IrRegExpData>, isolate: Ptr<Isolate>) -> bool {
        re_data.has_bytecode(IS_LATIN1)
    }
}

pub const IS_LATIN1: bool = true;

pub unsafe fn vector_to_byte_array(isolate: Ptr<Isolate>, data: Vector<Instruction>) -> DirectHandle<TrustedByteArray> {
    let byte_length = checked_cast_u32_usize(size_of::<Instruction>().wrapping_mul(data.size()));
    let byte_array = <DirectHandle<TrustedByteArray>>::from_handle(
        isolate.factory().new_trusted_byte_array(byte_length, AllocationType::Trusted),
    );
    mem_copy(byte_array.begin().cast(), data.begin().cast(), byte_length as usize);
    byte_array
}

/// Compiles source pattern, but doesn't change the regexp object.
pub unsafe fn compile_impl(
    isolate: Ptr<Isolate>,
    re_data: DirectHandle<IrRegExpData>,
) -> MaybeDirectHandle<TrustedByteArray> {
    rt::object!(zone = Zone::construct(isolate.allocator(), c"CompileImpl".p()));
    let original_source = <DirectHandle<String>>::with_object(re_data.original_source(), isolate);
    // Parse and compile the regexp source.
    let mut parse_result = CompileData::new();
    rt::dcheck!(!isolate.has_exception());
    let flags = JSRegExp::as_regexp_flags(re_data.flags());
    let parse_success = Parser::parse_regexp_from_heap_string(isolate, zone, original_source, flags, parse_result.p());
    if !parse_success {
        // The pattern was already parsed successfully during initialization, so
        // the only way parsing can fail now is because of stack overflow.
        rt::dcheck!(matches!(parse_result.error, Error::StackOverflow));
        RegExp::throw_regexp_exception(
            isolate,
            <DirectHandle<RegExpData>>::from_direct_handle_ir_regexp_data(re_data),
            parse_result.error,
        );
        return MaybeDirectHandle::new();
    }
    sbxcheck_eq!(
        parse_result.capture_count,
        re_data.capture_count(),
        c"parse_result.capture_count == re_data->capture_count()"
    );
    rt::local!(
        ZoneList<Instruction>,
        bytecode = ExperimentalCompiler::compile(parse_result.tree, JSRegExp::as_regexp_flags(re_data.flags()), zone)
    );
    MaybeDirectHandle::from_direct_handle(vector_to_byte_array(isolate, bytecode.to_vector()))
}

impl ExperimentalRegExp {
    pub unsafe fn compile(isolate: Ptr<Isolate>, re_data: DirectHandle<IrRegExpData>) -> bool {
        // DCHECK(v8_flags.enable_experimental_regexp_engine);
        rt::dcheck!(matches!(RegExpData::type_tag(&re_data), RegExpDataType::EXPERIMENTAL));
        let original_source = <DirectHandle<String>>::with_object(re_data.original_source(), isolate);
        if V8_FLAGS.trace_experimental_regexp_engine.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_string(
                shl::<_, 31>(t, Ptr::new(rt::literal(b"Compiling experimental regexp \0"))),
                original_source.deref(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        let mut bytecode = <DirectHandle<TrustedByteArray>>::new();
        if !compile_impl(isolate, re_data).to_handle(bytecode.p()) {
            rt::dcheck!(isolate.has_exception());
            return false;
        }
        re_data.set_bytecode_for_experimental(isolate, bytecode.deref());
        true
    }
}

pub unsafe fn as_instruction_sequence(raw_bytes: Tagged<TrustedByteArray>) -> Vector<Instruction> {
    let inst_begin = raw_bytes.begin().cast::<Instruction>();
    let raw_bytes_len = *Ptr::to(&mut raw_bytes.ulength()).value_move();
    let inst_num = (raw_bytes_len as usize / size_of::<Instruction>()) as u32;
    rt::dcheck!(size_of::<Instruction>() * inst_num as usize == raw_bytes_len as usize);
    Vector::with_data(inst_begin, inst_num as usize)
}

pub unsafe fn exec_raw_impl(
    isolate: Ptr<Isolate>,
    call_origin: RegExpCallOrigin,
    bytecode: Tagged<TrustedByteArray>,
    subject: Tagged<String>,
    capture_count: i32,
    output_registers: Ptr<i32>,
    output_register_count: i32,
    subject_index: i32,
) -> i32 {
    // TODO(cbruni): remove once gcmole is fixed.
    let register_count_per_match = JSRegExp::registers_for_capture_count(capture_count);
    // DCHECK(subject->is_flat());
    rt::object!(zone = Zone::construct(isolate.allocator(), c"ExecRawImpl".p()));
    let result = ExperimentalRegExpInterpreter::find_matches(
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
    pub unsafe fn exec_raw(
        isolate: Ptr<Isolate>,
        call_origin: RegExpCallOrigin,
        regexp_data: Tagged<IrRegExpData>,
        subject: Tagged<String>,
        output_registers: Ptr<i32>,
        output_register_count: i32,
        subject_index: i32,
    ) -> i32 {
        check_3!(V8_FLAGS.enable_experimental_regexp_engine, c"v8_flags.enable_experimental_regexp_engine");
        if V8_FLAGS.trace_experimental_regexp_engine.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_string(
                shl::<_, 31>(t, Ptr::new(rt::literal(b"Executing experimental regexp \0"))),
                regexp_data.original_source(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        let bytecode = regexp_data.bytecode(EXEC_RAW_IS_LATIN1);
        exec_raw_impl(
            isolate,
            call_origin,
            bytecode,
            subject,
            regexp_data.capture_count(),
            output_registers,
            output_register_count,
            subject_index,
        )
    }
}

pub const EXEC_RAW_IS_LATIN1: bool = true;

impl ExperimentalRegExp {
    /// Execution:
    pub unsafe fn match_for_call_from_js(
        subject: usize,
        start_position: i32,
        input_start: usize,
        input_end: usize,
        output_registers: Ptr<i32>,
        output_register_count: i32,
        call_origin: RegExpCallOrigin,
        isolate: Ptr<Isolate>,
        regexp_data: usize,
    ) -> i32 {
        // TODO(422992937): investigate running the interpreter in sandboxed mode.
        // DCHECK(v8_flags.enable_experimental_regexp_engine);
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!output_registers.is_null());
        rt::dcheck!(matches!(call_origin, RegExpCallOrigin::FromJs));
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        let subject_string = cast::<String, Object, _, Tagged<String>>(TaggedObject::with_usize(subject));
        let regexp_data_obj =
            sbx_cast::<IrRegExpData, _, CastTraitsIrRegExpData>(trusted_cast::<
                TrustedObject,
                Object,
                _,
                Tagged<TrustedObject>,
            >(TaggedObject::with_usize(regexp_data)));
        Self::exec_raw(
            isolate,
            RegExpCallOrigin::FromJs,
            regexp_data_obj,
            subject_string,
            output_registers,
            output_register_count,
            start_position,
        )
    }

    pub unsafe fn exec_(
        isolate: Ptr<Isolate>,
        regexp_data: DirectHandle<IrRegExpData>,
        mut subject: DirectHandle<String>,
        index: i32,
        result_offsets_vector: Ptr<i32>,
        result_offsets_vector_length: u32,
    ) -> optional_2<i32> {
        // DCHECK(v8_flags.enable_experimental_regexp_engine);
        rt::dcheck!(matches!(RegExpData::type_tag(&regexp_data), RegExpDataType::EXPERIMENTAL));
        if !Self::is_compiled(regexp_data, isolate) && !Self::compile(isolate, regexp_data) {
            rt::dcheck!(isolate.has_exception());
            return optional_2::new();
        }
        rt::dcheck!(Self::is_compiled(regexp_data, isolate));
        subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
        rt::dcheck!(
            result_offsets_vector_length as i128
                >= JSRegExp::registers_for_capture_count(RegExpData::capture_count(&regexp_data)) as i128
        );
        loop {
            'next: {
                let num_matches = Self::exec_raw(
                    isolate,
                    RegExpCallOrigin::FromRuntime,
                    regexp_data.deref(),
                    subject.deref(),
                    result_offsets_vector,
                    result_offsets_vector_length as i32,
                    index,
                );
                if num_matches > 0 {
                    rt::dcheck!(
                        num_matches.wrapping_mul(JSRegExp::registers_for_capture_count(RegExpData::capture_count(
                            &regexp_data
                        ))) as i128
                            <= result_offsets_vector_length as i128
                    );
                    return optional_2::from_value(num_matches);
                } else if num_matches == 0 {
                    return optional_2::from_value(num_matches);
                } else {
                    rt::dcheck!(num_matches < 0);
                    if num_matches == RegExp::INTERNAL_REGEXP_RETRY {
                        // Re-run execution.
                        break 'next;
                    }
                    rt::dcheck!(isolate.has_exception());
                    return optional_2::new();
                }
            }
        }
    }

    pub unsafe fn oneshot_exec_raw(
        isolate: Ptr<Isolate>,
        regexp_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String>,
        output_registers: Ptr<i32>,
        output_register_count: i32,
        subject_index: i32,
    ) -> i32 {
        check_3!(
            V8_FLAGS.enable_experimental_regexp_engine_on_excessive_backtracks,
            c"v8_flags.enable_experimental_regexp_engine_on_excessive_backtracks"
        );
        if V8_FLAGS.trace_experimental_regexp_engine.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_string(
                shl::<_, 44>(t, Ptr::new(rt::literal(b"Experimental execution (oneshot) of regexp \0"))),
                regexp_data.original_source(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        let mut bytecode = <DirectHandle<TrustedByteArray>>::new();
        if !compile_impl(isolate, regexp_data).to_handle(bytecode.p()) {
            return RegExp::INTERNAL_REGEXP_EXCEPTION;
        }
        exec_raw_impl(
            isolate,
            RegExpCallOrigin::FromRuntime,
            bytecode.deref(),
            subject.deref(),
            regexp_data.capture_count(),
            output_registers,
            output_register_count,
            subject_index,
        )
    }

    /// Compile and execute a regexp with the experimental engine, regardless of
    /// its type tag.  The regexp itself is not changed (apart from lastIndex).
    pub unsafe fn oneshot_exec(
        isolate: Ptr<Isolate>,
        regexp_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String>,
        subject_index: i32,
        result_offsets_vector: Ptr<i32>,
        result_offsets_vector_length: u32,
    ) -> optional_2<i32> {
        // DCHECK(v8_flags.enable_experimental_regexp_engine_on_excessive_backtracks);
        loop {
            'next: {
                let num_matches = Self::oneshot_exec_raw(
                    isolate,
                    regexp_data,
                    subject,
                    result_offsets_vector,
                    result_offsets_vector_length as i32,
                    subject_index,
                );
                if num_matches > 0 {
                    rt::dcheck!(
                        num_matches.wrapping_mul(JSRegExp::registers_for_capture_count(RegExpData::capture_count(
                            &regexp_data
                        ))) as i128
                            <= result_offsets_vector_length as i128
                    );
                    return optional_2::from_value(num_matches);
                } else if num_matches == 0 {
                    return optional_2::from_value(num_matches);
                } else {
                    rt::dcheck!(num_matches < 0);
                    if num_matches == RegExp::INTERNAL_REGEXP_RETRY {
                        // Re-run execution.
                        break 'next;
                    }
                    rt::dcheck!(isolate.has_exception());
                    return optional_2::new();
                }
            }
        }
    }
}
