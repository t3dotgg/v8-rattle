// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/experimental/experimental.cc, src/regexp/experimental/experimental.h

use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, shl, shl_4};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check_3, cmp_eq_impl_i32, v8_fatal};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::AllocationType;
use crate::src::copies::lib::ostream::{endl, shl_string};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{cast, sbx_cast, trusted_cast};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, RegExpData};
use crate::src::objects::objects::{CastTraitsIrRegExpData, Object};
use crate::src::objects::string::{ConsString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::regexp::experimental::experimental_bytecode::Instruction;
use crate::src::regexp::experimental::experimental_compiler::ExperimentalCompiler;
use crate::src::regexp::experimental::experimental_interpreter::ExperimentalRegExpInterpreter;
use crate::src::regexp::regexp::{CompileData, RegExp, RegExpCallOrigin};
use crate::src::regexp::regexp_ast::{Capture, Tree};
use crate::src::regexp::regexp_parser::Parser;
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::src::zone::zone_list::ZoneList;
#[cfg(feature = "dchecks")]
use crate::{src::regexp::regexp_error::Error};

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
        Self::match_for_call_from_js(p0, p1, p2, p3, p4, p5, RegExpCallOrigin::from_raw(p6), p7, p8)
    }

    /// Initialization & Compilation
    /// -------------------------------------------------------------------------
    /// Check whether a parsed regexp pattern can be compiled and executed by the
    /// EXPERIMENTAL engine.
    /// TODO(mbid, v8:10765): This walks the Tree, but it could also be
    /// checked on the fly in the parser.  Not done currently because walking the
    /// AST again is more flexible and less error prone (but less performant).
    pub unsafe fn can_be_handled(
        tree: *mut Tree,
        original_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
        capture_count: i32,
    ) -> bool {
        // DCHECK(v8_flags.enable_experimental_regexp_engine ||
        //     v8_flags.enable_experimental_regexp_engine_on_excessive_backtracks);
        let can_be_handled = ExperimentalCompiler::can_be_handled(tree, flags, capture_count);
        if !can_be_handled && V8_FLAGS.trace_experimental_regexp_engine.to_value() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_4(
                        shl::<StdoutStream, _>(
                            t.live(),
                            rt::literal(b"Pattern not supported by experimental engine: \0"),
                        ),
                        original_source,
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        can_be_handled
    }

    pub unsafe fn initialize(
        isolate: *mut Isolate,
        re: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
        capture_count: i32,
        named_captures: *mut ZoneVector<*mut Capture>,
    ) {
        // DCHECK(v8_flags.enable_experimental_regexp_engine);
        if V8_FLAGS.trace_experimental_regexp_engine.to_value() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_string(
                        shl::<StdoutStream, _>(t.live(), rt::literal(b"Initializing experimental regexp \0")),
                        original_source.deref(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        let capture_name_map = RegExp::create_capture_name_map(isolate, named_captures);
        Factory::set_regexp_experimental_data(
            Isolate::factory(isolate),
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
    pub unsafe fn is_compiled(re_data: DirectHandle<IrRegExpData>, isolate: *mut Isolate) -> bool {
        IrRegExpData::has_bytecode(re_data.arrow().arrow().arrow(), IS_LATIN1)
    }
}

pub const IS_LATIN1: bool = true;

pub unsafe fn vector_to_byte_array(isolate: *mut Isolate, data: Vector<Instruction>) -> DirectHandle<TrustedByteArray> {
    let byte_length = checked_cast_u32_usize(size_of::<Instruction>().wrapping_mul(data.size()));
    let byte_array = DirectHandle::from_handle(FactoryBase::<Factory>::new_trusted_byte_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        byte_length,
        AllocationType::Trusted,
    ));
    mem_copy(
        PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
            byte_array.arrow().arrow().arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
        ) as *mut rt::c_void,
        data.begin() as *const rt::c_void,
        byte_length as usize,
    );
    byte_array
}

/// Compiles source pattern, but doesn't change the regexp object.
pub unsafe fn compile_impl(
    isolate: *mut Isolate,
    re_data: DirectHandle<IrRegExpData>,
) -> MaybeDirectHandle<TrustedByteArray> {
    rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"CompileImpl".as_ptr()));
    let original_source = DirectHandle::with_object(
        RegExpData::original_source(re_data.arrow().arrow().arrow() as *const RegExpData),
        isolate,
    );
    // Parse and compile the regexp source.
    let mut parse_result = CompileData::new();
    rt::dcheck!(!Isolate::has_exception(isolate));
    let flags = JSRegExp::as_regexp_flags(RegExpData::flags(re_data.arrow().arrow().arrow() as *const RegExpData));
    let parse_success =
        Parser::parse_regexp_from_heap_string(isolate, zone, original_source, flags, &raw mut parse_result);
    if !parse_success {
        // The pattern was already parsed successfully during initialization, so
        // the only way parsing can fail now is because of stack overflow.
        rt::dcheck!(matches!(parse_result.error, Error::StackOverflow));
        RegExp::throw_regexp_exception(
            isolate,
            DirectHandle::<RegExpData>::from_direct_handle_ir_regexp_data(re_data),
            parse_result.error,
        );
        return MaybeDirectHandle::new();
    }
    let _cmp =
        cmp_eq_impl_i32(parse_result.capture_count, IrRegExpData::capture_count(re_data.arrow().arrow().arrow()));
    rt::check!(_cmp, v8_fatal, c"parse_result.capture_count == re_data->capture_count()");
    rt::local!(
        ZoneList<Instruction>,
        bytecode = ExperimentalCompiler::compile(
            parse_result.tree,
            JSRegExp::as_regexp_flags(RegExpData::flags(re_data.arrow().arrow().arrow() as *const RegExpData)),
            zone
        )
    );
    MaybeDirectHandle::from_direct_handle(vector_to_byte_array(isolate, ZoneList::to_vector(bytecode)))
}

impl ExperimentalRegExp {
    pub unsafe fn compile(isolate: *mut Isolate, re_data: DirectHandle<IrRegExpData>) -> bool {
        // DCHECK(v8_flags.enable_experimental_regexp_engine);
        // DCHECK_EQ(re_data->type_tag(), RegExpData::Type::EXPERIMENTAL);
        let original_source = DirectHandle::with_object(
            RegExpData::original_source(re_data.arrow().arrow().arrow() as *const RegExpData),
            isolate,
        );
        if V8_FLAGS.trace_experimental_regexp_engine.to_value() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_string(
                        shl::<StdoutStream, _>(t.live(), rt::literal(b"Compiling experimental regexp \0")),
                        original_source.deref(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        let mut bytecode = DirectHandle::<TrustedByteArray>::new();
        if !compile_impl(isolate, re_data).to_handle(&raw mut bytecode) {
            rt::dcheck!(Isolate::has_exception(isolate));
            return false;
        }
        IrRegExpData::set_bytecode_for_experimental(re_data.arrow().arrow().arrow(), isolate, bytecode.deref());
        true
    }
}

pub unsafe fn as_instruction_sequence(raw_bytes: Tagged<TrustedByteArray>) -> Vector<Instruction> {
    let inst_begin = PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
        raw_bytes.arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
    ) as *mut Instruction;
    let raw_bytes_len = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
        raw_bytes.arrow() as *const TrustedFixedArrayBase
    ));
    let inst_num = (raw_bytes_len as usize / size_of::<Instruction>()) as u32;
    rt::dcheck!(size_of::<Instruction>() * inst_num as usize == raw_bytes_len as usize);
    Vector::with_data(inst_begin, inst_num as usize)
}

pub unsafe fn exec_raw_impl(
    isolate: *mut Isolate,
    call_origin: RegExpCallOrigin,
    bytecode: Tagged<TrustedByteArray>,
    subject: Tagged<String>,
    capture_count: i32,
    output_registers: *mut i32,
    output_register_count: i32,
    subject_index: i32,
) -> i32 {
    // TODO(cbruni): remove once gcmole is fixed.
    let register_count_per_match = JSRegExp::registers_for_capture_count(capture_count);
    // DCHECK(subject->is_flat());
    rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"ExecRawImpl".as_ptr()));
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
        isolate: *mut Isolate,
        call_origin: RegExpCallOrigin,
        regexp_data: Tagged<IrRegExpData>,
        subject: Tagged<String>,
        output_registers: *mut i32,
        output_register_count: i32,
        subject_index: i32,
    ) -> i32 {
        check_3!(V8_FLAGS.enable_experimental_regexp_engine, c"v8_flags.enable_experimental_regexp_engine");
        if V8_FLAGS.trace_experimental_regexp_engine.to_value() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_string(
                        shl::<StdoutStream, _>(t.live(), rt::literal(b"Executing experimental regexp \0")),
                        RegExpData::original_source(regexp_data.arrow() as *const RegExpData),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        let bytecode = IrRegExpData::bytecode(regexp_data.arrow(), EXEC_RAW_IS_LATIN1);
        exec_raw_impl(
            isolate,
            call_origin,
            bytecode,
            subject,
            IrRegExpData::capture_count(regexp_data.arrow()),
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
        output_registers: *mut i32,
        output_register_count: i32,
        call_origin: RegExpCallOrigin,
        isolate: *mut Isolate,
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
        isolate: *mut Isolate,
        regexp_data: DirectHandle<IrRegExpData>,
        mut subject: DirectHandle<String>,
        index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: u32,
    ) -> optional<i32> {
        // DCHECK(v8_flags.enable_experimental_regexp_engine);
        // DCHECK_EQ(regexp_data->type_tag(), RegExpData::Type::EXPERIMENTAL);
        if !Self::is_compiled(regexp_data, isolate) && !Self::compile(isolate, regexp_data) {
            rt::dcheck!(Isolate::has_exception(isolate));
            return optional::<i32>::new_2();
        }
        rt::dcheck!(Self::is_compiled(regexp_data, isolate));
        subject = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, subject, AllocationType::Young);
        // DCHECK_GE(result_offsets_vector_length, JSRegExp::registers_for_capture_count(regexp_data->capture_count()));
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
                    // DCHECK_LE(num_matches * JSRegExp::registers_for_capture_count(regexp_data->capture_count()),
                    //     result_offsets_vector_length);
                    return optional::from_value(num_matches);
                } else if num_matches == 0 {
                    return optional::from_value(num_matches);
                } else {
                    rt::dcheck!(num_matches < 0);
                    if num_matches == RegExp::INTERNAL_REGEXP_RETRY {
                        // Re-run execution.
                        break 'next;
                    }
                    rt::dcheck!(Isolate::has_exception(isolate));
                    return optional::<i32>::new_2();
                }
            }
        }
    }

    pub unsafe fn oneshot_exec_raw(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String>,
        output_registers: *mut i32,
        output_register_count: i32,
        subject_index: i32,
    ) -> i32 {
        check_3!(
            V8_FLAGS.enable_experimental_regexp_engine_on_excessive_backtracks,
            c"v8_flags.enable_experimental_regexp_engine_on_excessive_backtracks"
        );
        if V8_FLAGS.trace_experimental_regexp_engine.to_value() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_string(
                        shl::<StdoutStream, _>(t.live(), rt::literal(b"Experimental execution (oneshot) of regexp \0")),
                        RegExpData::original_source(regexp_data.arrow().arrow().arrow() as *const RegExpData),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        let mut bytecode = DirectHandle::<TrustedByteArray>::new();
        if !compile_impl(isolate, regexp_data).to_handle(&raw mut bytecode) {
            return RegExp::INTERNAL_REGEXP_EXCEPTION;
        }
        exec_raw_impl(
            isolate,
            RegExpCallOrigin::FromRuntime,
            bytecode.deref(),
            subject.deref(),
            IrRegExpData::capture_count(regexp_data.arrow().arrow().arrow()),
            output_registers,
            output_register_count,
            subject_index,
        )
    }

    /// Compile and execute a regexp with the experimental engine, regardless of
    /// its type tag.  The regexp itself is not changed (apart from lastIndex).
    pub unsafe fn oneshot_exec(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String>,
        subject_index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: u32,
    ) -> optional<i32> {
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
                    // DCHECK_LE(num_matches * JSRegExp::registers_for_capture_count(regexp_data->capture_count()),
                    //     result_offsets_vector_length);
                    return optional::from_value(num_matches);
                } else if num_matches == 0 {
                    return optional::from_value(num_matches);
                } else {
                    rt::dcheck!(num_matches < 0);
                    if num_matches == RegExp::INTERNAL_REGEXP_RETRY {
                        // Re-run execution.
                        break 'next;
                    }
                    rt::dcheck!(Isolate::has_exception(isolate));
                    return optional::<i32>::new_2();
                }
            }
        }
    }
}
