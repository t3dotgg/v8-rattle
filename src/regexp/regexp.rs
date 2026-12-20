// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp.cc, src/regexp/regexp.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::KB;
use crate::lib::algorithm::{CallWithValue, sort_with_comp_ptr};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_i8};
use crate::lib::string_view::string_view;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::{
    check_eq, check_le_3, cmp_eq_impl_i32, cmp_le_impl_i32, fatal_no_security_impact, v8_fatal,
};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType, STACK_SPACE_REQUIRED_FOR_COMPILATION};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::MainCage;
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::isolate::{
    Isolate, StackLimitCheck, assign_return_on_exception, assign_return_on_exception_3, throw_new_error,
};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::{CastTraitsImpl, cast, is, sbx_cast, sbx_cast_direct_handle, trusted_cast};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, TrustedFixedArray};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::heap_object::{
    CastTraitsSlicedString, HeapObject, is_internalized_string, is_internalized_string_heap_object,
    is_sliced_string_heap_object,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, IrRegExpDataBits, JSRegExp, JSRegExpFlag, RegExpData, RegExpDataType,
    RegExpDataWrapper,
};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    CastTraitsAtomRegExpData, CastTraitsCode, CastTraitsIrRegExpData, CastTraitsTrustedByteArray, Object,
    WriteBarrierMode,
};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::slots::relaxed_memset_tagged_compressed_object_slot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, FlatContent, SeqOneByteString, SeqTwoByteString, SlicedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::regexp::experimental::experimental::ExperimentalRegExp;
use crate::src::regexp::regexp_ast::{Atom, Capture, Tree};
use crate::src::regexp::regexp_bytecode_generator::BytecodeGenerator;
use crate::src::regexp::regexp_code_generator::CodeGenerator;
use crate::src::regexp::regexp_compiler::{
    Compiler, CompilerCompilationResult, FrequencyCollator, MAX_LOOKAHEAD_FOR_BOYER_MOORE,
    PATTERN_TOO_SHORT_FOR_BOYER_MOORE, analyze_regexp,
};
use crate::src::regexp::regexp_error::{Error, error_is_stack_overflow, error_string};
use crate::src::regexp::regexp_flags::{
    flag, is_either_unicode, is_global, is_ignore_case, is_sticky, is_unicode, is_unicode_sets,
    should_optionally_step_back_to_lead_surrogate,
};
use crate::src::regexp::regexp_interpreter::{IrregexpInterpreter, IrregexpInterpreterResult};
use crate::src::regexp::regexp_macro_assembler::{
    NativeRegExpMacroAssembler, NativeRegExpMacroAssemblerResult, RegExpMacroAssembler, RegExpMacroAssemblerGlobalMode,
    RegExpMacroAssemblerMode,
};
use crate::src::regexp::regexp_nodes::Node;
use crate::src::regexp::regexp_parser::{ParseMode, Parser, ParserImpl, ReadNext, ReadNext_2};
use crate::src::regexp::regexp_result_vector::ResultVectorScope;
use crate::src::regexp::regexp_stack::StackScope;
use crate::src::regexp::regexp_utils::Utils;
use crate::src::regexp::x64::regexp_macro_assembler_x64::RegExpMacroAssemblerX64;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::unicode;
use crate::src::strings::string_search::StringSearch;
use crate::src::strings::unicode::Utf16;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_regexp_data_wrapper, src::objects::heap_object::is_string};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompilationTarget {
    Bytecode,
    Native,
}

/// TODO(jgruber): Do not expose in regexp.h.
/// TODO(jgruber): Consider splitting between ParseData and CompileData.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileData {
    /// The parsed AST as produced by the Parser.
    pub tree: *mut Tree,
    /// The compiled Node graph as produced by Tree::to_node methods.
    pub node: *mut Node,
    /// Either the generated code as produced by the compiler or a trampoline
    /// to the interpreter.
    pub code: DirectHandle<Object>,
    /// True, iff the pattern is a 'simple' atom with zero captures. In other
    /// words, the pattern consists of a string with no metacharacters and special
    /// regexp features, and can be implemented as a standard string search.
    pub simple: bool,
    /// True, iff the pattern is anchored at the start of the string with '^'.
    pub contains_anchor: bool,
    /// Only set if the pattern contains named captures.
    /// Note: the lifetime equals that of the parse/compile zone.
    pub named_captures: *mut ZoneVector<*mut Capture>,
    /// The error message. Only used if an error occurred during parsing or
    /// compilation.
    pub error: Error,
    /// The position at which the error was detected. Only used if an
    /// error occurred.
    pub error_pos: i32,
    /// The number of capture groups, without the global capture \0.
    pub capture_count: i32,
    /// The number of registers used by the generated code.
    pub register_count: i32,
    /// The compilation target (bytecode or native code).
    pub compilation_target: CompilationTarget,
}

impl CompileData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            tree: ptr::null_mut(),
            node: ptr::null_mut(),
            code: DirectHandle::new(),
            simple: true,
            contains_anchor: false,
            named_captures: ptr::null_mut(),
            error: Error::None,
            error_pos: 0,
            capture_count: 0,
            register_count: 0,
            compilation_target: CompilationTarget::Bytecode,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExp {
    pub _empty: u8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegExpCallOrigin {
    FromRuntime = 0,
    FromJs = 1,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IrregexpResult {
    RE_FAILURE,
    RE_SUCCESS,
    RE_EXCEPTION = -1,
    RE_RETRY = -2,
    RE_FALLBACK_TO_EXPERIMENTAL = -3,
}

impl RegExpCallOrigin {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::FromRuntime as i32 || number > Self::FromJs as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl RegExp {
    /// Integral return values used throughout regexp code layers.
    pub const INTERNAL_REGEXP_FAILURE: i32 = 0;

    pub const INTERNAL_REGEXP_SUCCESS: i32 = 1;

    pub const INTERNAL_REGEXP_EXCEPTION: i32 = -1;

    pub const INTERNAL_REGEXP_RETRY: i32 = -2;

    pub const INTERNAL_REGEXP_FALLBACK_TO_EXPERIMENTAL: i32 = -3;

    pub const INTERNAL_REGEXP_SMALLEST_RESULT: i32 = -3;

    pub const MAX_OPTIMIZED_PATTERN_LENGTH: i32 = 20 * KB;
}

/// Uses a special global mode of irregexp-generated code to perform a global
/// search and return multiple results at once. As such, this is essentially an
/// iterator over multiple results (retrieved batch-wise in advance).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalExecRunner {
    pub result_vector_scope: ResultVectorScope,
    pub num_matches: i32,
    pub current_match_index: i32,
    pub registers_per_match: i32,
    /// Pointer to the last set of captures.
    pub register_array: *mut i32,
    pub register_array_size: i32,
    pub regexp_data: DirectHandle<RegExpData>,
    pub subject: DirectHandle<String>,
    pub isolate: *mut Isolate,
}

impl GlobalExecRunner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ResultVectorScope::destroy(&raw mut (*this).result_vector_scope); }

    #[inline]
    pub unsafe fn has_exception(this: *const Self) -> bool { (*this).num_matches < 0 }

    #[inline]
    // DCHECK_NE(register_array_size, 0);
    pub unsafe fn max_matches(this: *const Self) -> i32 {
        rt::div((*this).register_array_size, (*this).registers_per_match)
    }
}

impl rt::Destroy for GlobalExecRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalExecRunner) { GlobalExecRunner::destroy(this) }
}

/// Caches results for specific regexp queries on the isolate. At the time of
/// writing, this is used during global calls to RegExp.prototype.exec and
/// @@split.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResultsCache {
    pub _empty: u8,
}
// Sizes are used as masks.
const _: () = assert!(
    ResultsCache::REGEXP_RESULTS_CACHE_SIZE > 0
        && (ResultsCache::REGEXP_RESULTS_CACHE_SIZE & (ResultsCache::REGEXP_RESULTS_CACHE_SIZE - 1)) == 0
);
const _: () = assert!(
    ResultsCache::REGEXP_SPLIT_RESULTS_CACHE_SIZE > 0
        && (ResultsCache::REGEXP_SPLIT_RESULTS_CACHE_SIZE & (ResultsCache::REGEXP_SPLIT_RESULTS_CACHE_SIZE - 1)) == 0
);
const _: () = assert!(
    ResultsCache::ARRAY_ENTRIES_PER_CACHE_ENTRY > 0
        && (ResultsCache::ARRAY_ENTRIES_PER_CACHE_ENTRY & (ResultsCache::ARRAY_ENTRIES_PER_CACHE_ENTRY - 1)) == 0
);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResultsCacheType {
    REGEXP_MULTIPLE_INDICES,
    STRING_SPLIT_SUBSTRINGS,
    REGEXP_SPLIT_SUBSTRINGS,
}

impl ResultsCache {
    pub const REGEXP_RESULTS_CACHE_SIZE: i32 = 0x100;

    /// Splits reuse many more distinct (subject, pattern) pairs than the other
    /// cache types.
    pub const REGEXP_SPLIT_RESULTS_CACHE_SIZE: i32 = 0x400;

    pub const STRING_OFFSET: i32 = 0;

    pub const PATTERN_OFFSET: i32 = 1;

    pub const ARRAY_OFFSET: i32 = 2;

    pub const LAST_MATCH_OFFSET: i32 = 3;

    pub const ARRAY_ENTRIES_PER_CACHE_ENTRY: i32 = 4;

    #[inline]
    pub unsafe fn size_for_type(type_: ResultsCacheType) -> i32 {
        match type_ {
            ResultsCacheType::REGEXP_SPLIT_SUBSTRINGS => Self::REGEXP_SPLIT_RESULTS_CACHE_SIZE,
            ResultsCacheType::REGEXP_MULTIPLE_INDICES | ResultsCacheType::STRING_SPLIT_SUBSTRINGS => {
                Self::REGEXP_RESULTS_CACHE_SIZE
            }
        }
    }
}

/// Caches results of RegExpPrototypeMatch when:
/// - the subject is a SlicedString
/// - the pattern is an ATOM type regexp.
///
/// This is intended for usage patterns where we search ever-growing slices of
/// some large string. After a cache hit, RegExpMatchGlobalAtom only needs to
/// process the trailing part of the subject string that was *not* part of the
/// cached SlicedString.
///
/// For example:
///
/// long_string.substring(0, 100).match(pattern);
/// long_string.substring(0, 200).match(pattern);
///
/// The second call hits the cache for the slice [0, 100[ and only has to search
/// the slice [100, 200].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResultsCacheMatchGlobalAtom {
    pub _empty: u8,
}

impl ResultsCacheMatchGlobalAtom {
    /// SlicedString.
    pub const SUBJECT_INDEX: i32 = 0;

    /// String.
    pub const PATTERN_INDEX: i32 = 1;

    /// Smi.
    pub const NUMBER_OF_MATCHES_INDEX: i32 = 2;

    /// Smi.
    pub const LAST_MATCH_INDEX_INDEX: i32 = 3;

    pub const ENTRY_SIZE: i32 = 4;

    /// Single-entry cache.
    pub const SIZE: i32 = Self::ENTRY_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpImpl {
    pub _empty: u8,
}

impl RegExp {
    /// Whether the irregexp engine generates interpreter bytecode.
    pub unsafe fn can_generate_bytecode() -> bool {
        V8_FLAGS.regexp_interpret_all.to_value() || V8_FLAGS.regexp_tier_up.to_value()
    }

    pub unsafe fn verify_flags(flags: Flags<i32, i32, i32>) -> bool {
        if is_unicode(flags) && is_unicode_sets(flags) {
            return false;
        }
        true
    }

    /// Verify the given pattern, i.e. check that parsing succeeds. If
    /// verification fails, `regexp_error_out` is set.
    pub unsafe fn verify_syntax<CharT: Copy>(
        zone: *mut Zone,
        stack_limit: usize,
        input: *const CharT,
        input_length: i32,
        flags: Flags<i32, i32, i32>,
        regexp_error_out: *mut Error,
        no_gc: *const DisallowGarbageCollection,
    ) -> bool
    where
        ParserImpl<CharT, { ParseMode::VerifySyntax as i32 }>: ReadNext + ReadNext_2,
    {
        let mut data = CompileData::new();
        let pattern_is_valid =
            Parser::verify_regexp_syntax(zone, stack_limit, input, input_length, flags, &raw mut data, no_gc);
        *regexp_error_out = data.error;
        pattern_is_valid
    }

    pub unsafe fn throw_regexp_exception_flags(
        isolate: *mut Isolate,
        flags: Flags<i32, i32, i32>,
        original_source: DirectHandle<String>,
        error: Error,
    ) -> MaybeDirectHandle<Object> {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() && error_is_stack_overflow(error) {
            fatal_no_security_impact(c"Aborting on stack overflow".as_ptr(), rt::va!());
        }
        let error_text = DirectHandle::from_handle(FactoryBase::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            error_string(error),
            AllocationType::Young,
        ));
        let flag_string = JSRegExp::string_from_flags(isolate, JSRegExp::as_js_regexp_flags(flags));
        throw_new_error!(
            isolate,
            new_syntax_error_with_3_args(MessageTemplate::MalformedRegExp, original_source, flag_string, error_text)
        );
    }

    pub unsafe fn throw_regexp_exception(isolate: *mut Isolate, re_data: DirectHandle<RegExpData>, error_text: Error) {
        use_2!(Use::new(&mut Self::throw_regexp_exception_flags(
            isolate,
            JSRegExp::as_regexp_flags(RegExpData::flags(re_data.arrow().arrow().arrow())),
            direct_handle_tagged::<String, Tagged<String>>(
                RegExpData::original_source(re_data.arrow().arrow().arrow()),
                isolate
            ),
            error_text
        )));
    }

    pub unsafe fn is_unmodified_regexp(isolate: *mut Isolate, regexp: DirectHandle<JSRegExp>) -> bool {
        Utils::is_unmodified_regexp(isolate, DirectHandle::from_direct_handle_js_regexp(regexp))
    }
}

/// Identifies the sort of regexps where the regexp engine is faster
/// than the code used for atom matches.
pub unsafe fn has_few_different_characters(pattern: DirectHandle<String>) -> bool {
    let length = MAX_LOOKAHEAD_FOR_BOYER_MOORE.min(String::length(pattern.arrow().arrow().arrow()));
    if length <= PATTERN_TOO_SHORT_FOR_BOYER_MOORE {
        return false;
    }
    let mod_: i32 = 128;
    rt::local!(character_found, [bool; 128]);
    let mut different: u32 = 0;
    rt::memset_inline(&raw mut (*character_found)[0] as *mut rt::c_void, 0i32, rt::len(character_found));
    for i in 0..length {
        let ch = String::get(pattern.arrow().arrow().arrow(), i) as i32 & (mod_ - 1);
        if !*(character_found as *mut bool).offset(ch as isize) {
            *(character_found as *mut bool).offset(ch as isize) = true;
            different = different.wrapping_add(1);
            // We declare a regexp low-alphabet if it has at least 3 times as many
            // characters as it has different characters.
            if different.wrapping_mul(3) > length {
                return false;
            }
        }
    }
    true
}

// Helpers for escaping the RegExp source.

pub unsafe fn is_line_terminator(c: i32) -> bool {
    // Expected to return true for '\n', '\r', 0x2028, and 0x2029.
    unicode::is_line_terminator(c as u32)
}

/// TODO(jgruber): Consider merging count_additional_escape_chars and
/// write_escaped_regexp_source into a single function to deduplicate dispatch logic
/// and move related code closer to each other.
pub unsafe fn count_additional_escape_chars_u8(source: DirectHandle<String>, needs_escapes_out: *mut bool) -> u32 {
    let no_gc = DisallowGarbageCollection::new();
    let mut escapes: u32 = 0;
    // The maximum growth-factor is 5 (for \u2028 and \u2029). Make sure that we
    // won't overflow |escapes| given the current constraints on string length.
    let mut needs_escapes = false;
    let mut in_character_class = false;
    let src = String::get_char_vector(source.arrow().arrow().arrow(), &raw const no_gc);
    let mut i: i32 = 0;
    while i < src.length() {
        let c = *src.index(i as usize);
        if c == 92 {
            if i.wrapping_add(1) < src.length() && is_line_terminator(*src.index(i.wrapping_add(1) as usize) as i32) {
                // This '\' is ignored since the next character itself will be escaped.
                escapes = escapes.wrapping_sub(1);
            } else {
                // Escape. Skip next character, which will be copied verbatim;
                i += 1;
            }
        } else if c == b'/' && !in_character_class {
            // Not escaped forward-slash needs escape.
            needs_escapes = true;
            escapes = escapes.wrapping_add(1);
        } else if c == b'[' {
            in_character_class = true;
        } else if c == b']' {
            in_character_class = false;
        } else if c == b'\n' {
            needs_escapes = true;
            escapes = escapes.wrapping_add(1);
        } else if c == 13 {
            needs_escapes = true;
            escapes = escapes.wrapping_add(1);
        } else if c as i32 == 0x2028 {
            needs_escapes = true;
            escapes = (escapes as usize).wrapping_add(6usize.wrapping_sub(1)) as u32;
        } else if c as i32 == 0x2029 {
            needs_escapes = true;
            escapes = (escapes as usize).wrapping_add(6usize.wrapping_sub(1)) as u32;
            // DCHECK(!is_line_terminator(c));
        }
        i = i.wrapping_add(1);
    }
    // DCHECK(!in_character_class);
    // DCHECK_IMPLIES(escapes != 0, needs_escapes);
    *needs_escapes_out = needs_escapes;
    escapes
}

pub unsafe fn count_additional_escape_chars_u16(source: DirectHandle<String>, needs_escapes_out: *mut bool) -> u32 {
    let no_gc = DisallowGarbageCollection::new();
    let mut escapes: u32 = 0;
    // The maximum growth-factor is 5 (for \u2028 and \u2029). Make sure that we
    // won't overflow |escapes| given the current constraints on string length.
    let mut needs_escapes = false;
    let mut in_character_class = false;
    let src = String::get_char_vector_u16(source.arrow().arrow().arrow(), &raw const no_gc);
    let mut i: i32 = 0;
    while i < src.length() {
        let c = *src.index(i as usize);
        if c == 92 {
            if i.wrapping_add(1) < src.length() && is_line_terminator(*src.index(i.wrapping_add(1) as usize) as i32) {
                // This '\' is ignored since the next character itself will be escaped.
                escapes = escapes.wrapping_sub(1);
            } else {
                // Escape. Skip next character, which will be copied verbatim;
                i += 1;
            }
        } else if c == b'/' as u16 && !in_character_class {
            // Not escaped forward-slash needs escape.
            needs_escapes = true;
            escapes = escapes.wrapping_add(1);
        } else if c == b'[' as u16 {
            in_character_class = true;
        } else if c == b']' as u16 {
            in_character_class = false;
        } else if c == b'\n' as u16 {
            needs_escapes = true;
            escapes = escapes.wrapping_add(1);
        } else if c == 13 {
            needs_escapes = true;
            escapes = escapes.wrapping_add(1);
        } else if c == 0x2028 {
            needs_escapes = true;
            escapes = (escapes as usize).wrapping_add(6usize.wrapping_sub(1)) as u32;
        } else if c == 0x2029 {
            needs_escapes = true;
            escapes = (escapes as usize).wrapping_add(6usize.wrapping_sub(1)) as u32;
            // DCHECK(!is_line_terminator(c));
        }
        i = i.wrapping_add(1);
    }
    // DCHECK(!in_character_class);
    // DCHECK_IMPLIES(escapes != 0, needs_escapes);
    *needs_escapes_out = needs_escapes;
    escapes
}

pub unsafe fn write_string_to_char_vector_u8(v: Vector<u8>, d: *mut u32, string: *const i8) {
    let mut s: i32 = 0;
    while *string.offset(s as isize) != 0 {
        *v.index({
            let v_2 = *d;
            *d = v_2.wrapping_add(1);
            v_2
        } as usize) = *string.offset(s as isize) as u8;
        s = s.wrapping_add(1);
    }
}

pub unsafe fn write_string_to_char_vector_u16(v: Vector<u16>, d: *mut u32, string: *const i8) {
    let mut s: i32 = 0;
    while *string.offset(s as isize) != 0 {
        *v.index({
            let v_2 = *d;
            *d = v_2.wrapping_add(1);
            v_2
        } as usize) = *string.offset(s as isize) as u16;
        s = s.wrapping_add(1);
    }
}

pub unsafe fn write_escaped_regexp_source_u8(
    source: DirectHandle<String>,
    result: DirectHandle<SeqOneByteString>,
) -> DirectHandle<SeqOneByteString> {
    let no_gc = DisallowGarbageCollection::new();
    let src = String::get_char_vector(source.arrow().arrow().arrow(), &raw const no_gc);
    let dst = Vector::with_data(
        SeqOneByteString::get_chars(result.arrow().arrow().arrow(), no_gc),
        String::length(result.arrow().arrow().arrow() as *const String) as usize,
    );
    let mut s: u32 = 0;
    let mut d: u32 = 0;
    let mut in_character_class = false;
    while (s as usize) < src.size() {
        let c = *src.index(s as usize);
        if c == 92 {
            if (s.wrapping_add(1) as usize) < src.size()
                && is_line_terminator(*src.index(s.wrapping_add(1) as usize) as i32)
            {
                // This '\' is ignored since the next character itself will be escaped.
                s = s.wrapping_add(1);
                continue;
            } else {
                // Escape. Copy this and next character.
                *dst.index({
                    let v = d;
                    d = v.wrapping_add(1);
                    v
                } as usize) = *src.index(s as usize);
                s = s.wrapping_add(1);
            }
            if s as usize == src.size() {
                break;
            }
        } else if c == b'/' && !in_character_class {
            // Not escaped forward-slash needs escape.
            let v = d;
            d = v.wrapping_add(1);
            *dst.index(v as usize) = 92;
        } else if c == b'[' {
            in_character_class = true;
        } else if c == b']' {
            in_character_class = false;
        } else if c == b'\n' {
            write_string_to_char_vector_u8(dst, &raw mut d, c"\\n".as_ptr());
            s = s.wrapping_add(1);
            continue;
        } else if c == 13 {
            write_string_to_char_vector_u8(dst, &raw mut d, c"\\r".as_ptr());
            s = s.wrapping_add(1);
            continue;
        } else if c as i32 == 0x2028 {
            write_string_to_char_vector_u8(dst, &raw mut d, c"\\u2028".as_ptr());
            s = s.wrapping_add(1);
            continue;
        } else if c as i32 == 0x2029 {
            write_string_to_char_vector_u8(dst, &raw mut d, c"\\u2029".as_ptr());
            s = s.wrapping_add(1);
            continue;
            // DCHECK(!is_line_terminator(c));
        }
        *dst.index({
            let v = d;
            d = v.wrapping_add(1);
            v
        } as usize) = *src.index(s as usize);
        s = s.wrapping_add(1);
    }
    // DCHECK_EQ(result->length(), d);
    // DCHECK(!in_character_class);
    result
}

pub unsafe fn write_escaped_regexp_source_u16(
    source: DirectHandle<String>,
    result: DirectHandle<SeqTwoByteString>,
) -> DirectHandle<SeqTwoByteString> {
    let no_gc = DisallowGarbageCollection::new();
    let src = String::get_char_vector_u16(source.arrow().arrow().arrow(), &raw const no_gc);
    let dst = Vector::with_data(
        SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc),
        String::length(result.arrow().arrow().arrow() as *const String) as usize,
    );
    let mut s: u32 = 0;
    let mut d: u32 = 0;
    let mut in_character_class = false;
    while (s as usize) < src.size() {
        let c = *src.index(s as usize);
        if c == 92 {
            if (s.wrapping_add(1) as usize) < src.size()
                && is_line_terminator(*src.index(s.wrapping_add(1) as usize) as i32)
            {
                // This '\' is ignored since the next character itself will be escaped.
                s = s.wrapping_add(1);
                continue;
            } else {
                // Escape. Copy this and next character.
                *dst.index({
                    let v = d;
                    d = v.wrapping_add(1);
                    v
                } as usize) = *src.index(s as usize);
                s = s.wrapping_add(1);
            }
            if s as usize == src.size() {
                break;
            }
        } else if c == b'/' as u16 && !in_character_class {
            // Not escaped forward-slash needs escape.
            let v = d;
            d = v.wrapping_add(1);
            *dst.index(v as usize) = 92;
        } else if c == b'[' as u16 {
            in_character_class = true;
        } else if c == b']' as u16 {
            in_character_class = false;
        } else if c == b'\n' as u16 {
            write_string_to_char_vector_u16(dst, &raw mut d, c"\\n".as_ptr());
            s = s.wrapping_add(1);
            continue;
        } else if c == 13 {
            write_string_to_char_vector_u16(dst, &raw mut d, c"\\r".as_ptr());
            s = s.wrapping_add(1);
            continue;
        } else if c == 0x2028 {
            write_string_to_char_vector_u16(dst, &raw mut d, c"\\u2028".as_ptr());
            s = s.wrapping_add(1);
            continue;
        } else if c == 0x2029 {
            write_string_to_char_vector_u16(dst, &raw mut d, c"\\u2029".as_ptr());
            s = s.wrapping_add(1);
            continue;
            // DCHECK(!is_line_terminator(c));
        }
        *dst.index({
            let v = d;
            d = v.wrapping_add(1);
            v
        } as usize) = *src.index(s as usize);
        s = s.wrapping_add(1);
    }
    // DCHECK_EQ(result->length(), d);
    // DCHECK(!in_character_class);
    result
}

pub unsafe fn escape_regexp_source(isolate: *mut Isolate, source: DirectHandle<String>) -> MaybeDirectHandle<String> {
    // DCHECK(source->is_flat());
    if String::length(source.arrow().arrow().arrow()) == 0 {
        return MaybeDirectHandle::from_handle(FactoryBase::query_colon_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
    }
    let one_byte = String::is_one_byte_representation_underneath(source.deref());
    let mut needs_escapes = false;
    let additional_escape_chars: u32 = if one_byte {
        count_additional_escape_chars_u8(source, &raw mut needs_escapes)
    } else {
        count_additional_escape_chars_u16(source, &raw mut needs_escapes)
    };
    if !needs_escapes {
        return MaybeDirectHandle::from_direct_handle(source);
    }
    let original_length = String::length(source.arrow().arrow().arrow());
    let length = original_length.wrapping_add(additional_escape_chars);
    // The maximum |additional_escape_chars| is 5 * String::MAX_LENGTH, so the
    // maximum |length| is 6 * String::MAX_LENGTH.
    // It is guaranteed that 6 * String::MAX_LENGTH doesn't overflow an uint32_t,
    // therefore (signed) |length| will never be both: positive and less than
    // |original_length|.
    // Note that |length| as signed integer can be negative. This case is handled
    // in the factory method and we raise an exception.
    const { assert!(String::MAX_LENGTH as usize * 6 < u32::MAX as usize) };
    rt::dcheck!(additional_escape_chars <= 5 * String::MAX_LENGTH);
    rt::dcheck!(length <= 6 * String::MAX_LENGTH);
    rt::dcheck!(original_length as usize + additional_escape_chars as usize <= u32::MAX as usize);
    rt::dcheck!((length as i32) < 0 || length >= original_length);
    if one_byte {
        let mut result = DirectHandle::<SeqOneByteString>::new();
        assign_return_on_exception_3!(
            &raw mut result,
            FactoryBase::new_raw_one_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
                AllocationType::Young,
                AllocationHint::new()
            )
        );
        MaybeDirectHandle::<String>::from_direct_handle_seq_one_byte_string(write_escaped_regexp_source_u8(
            source, result,
        ))
    } else {
        let mut result = DirectHandle::<SeqTwoByteString>::new();
        assign_return_on_exception_3!(
            &raw mut result,
            FactoryBase::new_raw_two_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
                AllocationType::Young,
                AllocationHint::new()
            )
        );
        MaybeDirectHandle::<String>::from_direct_handle_seq_two_byte_string(write_escaped_regexp_source_u16(
            source, result,
        ))
    }
}

impl RegExp {
    // Generic RegExp methods. Dispatches to implementation specific methods.

    /// Parses the RegExp pattern and prepares the JSRegExp object with
    /// generic data and choice of implementation - as well as what
    /// the implementation wants to store in the data field.
    /// Returns false if compilation fails.
    pub unsafe fn compile(
        isolate: *mut Isolate,
        re: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
        backtrack_limit: u32,
    ) -> MaybeDirectHandle<Object> {
        // DCHECK(original_source->is_flat());
        // Caching is based only on the pattern and flags, but code also differs when
        // a backtrack limit is set. A present backtrack limit is very much *not* the
        // common case, so just skip the cache for these.
        let is_compilation_cache_enabled = backtrack_limit == JSRegExp::NO_BACKTRACK_LIMIT;
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"Compile".as_ptr()));
        let mut compilation_cache: *mut CompilationCache = ptr::null_mut();
        if is_compilation_cache_enabled {
            compilation_cache = Isolate::compilation_cache(isolate);
            let maybe_cached = CompilationCache::lookup_regexp(
                compilation_cache,
                original_source,
                JSRegExp::as_js_regexp_flags(flags),
            );
            let mut cached = DirectHandle::<RegExpData>::new();
            if maybe_cached.to_handle(&raw mut cached) {
                JSRegExp::set_data(re.arrow().arrow().arrow(), cached.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                return MaybeDirectHandle::<Object>::from_direct_handle_js_regexp(re);
            }
        }
        rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
        let mut parse_result = CompileData::new();
        rt::dcheck!(!Isolate::has_exception(isolate));
        if !Parser::parse_regexp_from_heap_string(isolate, zone, original_source, flags, &raw mut parse_result) {
            // Throw an exception if we fail to parse the pattern.
            return Self::throw_regexp_exception_flags(isolate, flags, original_source, parse_result.error);
        }
        let mut has_been_compiled = false;
        let mut is_linear_executable = false;
        if V8_FLAGS.enable_experimental_regexp_engine.to_value()
            || V8_FLAGS.enable_experimental_regexp_engine_on_excessive_backtracks.to_value()
        {
            is_linear_executable = ExperimentalRegExp::can_be_handled(
                parse_result.tree,
                original_source,
                flags,
                parse_result.capture_count,
            );
        }
        let mut escaped_source = DirectHandle::<String>::new();
        assign_return_on_exception!(&raw mut escaped_source, escape_regexp_source(isolate, original_source));
        if V8_FLAGS.default_to_experimental_regexp_engine.to_value() && is_linear_executable {
            // DCHECK(v8_flags.enable_experimental_regexp_engine);
            ExperimentalRegExp::initialize(
                isolate,
                re,
                original_source,
                escaped_source,
                flags,
                parse_result.capture_count,
                parse_result.named_captures,
            );
            has_been_compiled = true;
        } else if (flags.to_mask_type() & JSRegExpFlag::Linear as i32) as u32 != 0 {
            // DCHECK(v8_flags.enable_experimental_regexp_engine);
            if !is_linear_executable {
                // TODO(mbid): The error could provide a reason for why the regexp can't
                // be executed in linear time (e.g. due to back references).
                return Self::throw_regexp_exception_flags(isolate, flags, original_source, Error::NotLinear);
            }
            ExperimentalRegExp::initialize(
                isolate,
                re,
                original_source,
                escaped_source,
                flags,
                parse_result.capture_count,
                parse_result.named_captures,
            );
            has_been_compiled = true;
        } else if parse_result.simple
            && !is_ignore_case(flags)
            && !is_sticky(flags)
            && !has_few_different_characters(original_source)
        {
            // Parse-tree is a single atom that is equal to the pattern.
            RegExpImpl::atom_compile(isolate, re, original_source, escaped_source, flags, original_source);
            has_been_compiled = true;
        } else if Tree::dyn_is_atom(parse_result.tree) && !is_sticky(flags) && parse_result.capture_count == 0 {
            let atom = Tree::dyn_as_atom(parse_result.tree);
            // The pattern source might (?) contain escape sequences, but they're
            // resolved in atom_string.
            let atom_pattern = Atom::data(atom);
            let mut atom_string = DirectHandle::<String>::new();
            assign_return_on_exception_3!(
                &raw mut atom_string,
                Factory::new_string_from_two_byte(Isolate::factory(isolate), atom_pattern, AllocationType::Young)
            );
            if !is_ignore_case(flags) && !has_few_different_characters(atom_string) {
                RegExpImpl::atom_compile(isolate, re, original_source, escaped_source, flags, atom_string);
                has_been_compiled = true;
            }
        }
        if !has_been_compiled {
            let can_be_zero_length = Tree::min_match(parse_result.tree) == 0;
            let bit_field = IrRegExpDataBits::new()
                .with_can_be_zero_length(can_be_zero_length)
                .with_is_linear_executable(is_linear_executable);
            RegExpImpl::irregexp_initialize(
                isolate,
                re,
                original_source,
                escaped_source,
                flags,
                parse_result.capture_count,
                backtrack_limit,
                bit_field.base.to_value(),
                parse_result.named_captures,
            );
        }
        // Compilation succeeded so the data is set on the regexp
        // and we can store it in the cache.
        let data = DirectHandle::with_object(
            JSRegExp::data(re.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)),
            isolate,
        );
        if is_compilation_cache_enabled {
            CompilationCache::put_regexp(compilation_cache, original_source, JSRegExp::as_js_regexp_flags(flags), data);
        }
        MaybeDirectHandle::<Object>::from_direct_handle_js_regexp(re)
    }

    /// Ensures that a regexp is fully compiled and ready to be executed on a
    /// subject string.  Returns true on success. Throw and return false on
    /// failure.
    pub unsafe fn ensure_fully_compiled(
        isolate: *mut Isolate,
        re_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String>,
    ) -> bool {
        match RegExpData::type_tag(re_data.arrow().arrow().arrow()) {
            RegExpDataType::ATOM => true,
            RegExpDataType::IRREGEXP => {
                if RegExpImpl::irregexp_prepare(
                    isolate,
                    trusted_cast::<IrRegExpData, RegExpData, _, _>(re_data),
                    subject,
                ) == -1
                {
                    rt::dcheck!(Isolate::has_exception(isolate));
                    return false;
                }
                true
            }
            RegExpDataType::EXPERIMENTAL => {
                if !ExperimentalRegExp::is_compiled(trusted_cast::<IrRegExpData, RegExpData, _, _>(re_data), isolate)
                    && !ExperimentalRegExp::compile(isolate, trusted_cast::<IrRegExpData, RegExpData, _, _>(re_data))
                {
                    rt::dcheck!(Isolate::has_exception(isolate));
                    return false;
                }
                true
            }
        }
    }

    pub unsafe fn experimental_oneshot_exec(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String>,
        index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: u32,
    ) -> optional<i32> {
        ExperimentalRegExp::oneshot_exec(
            isolate,
            sbx_cast_direct_handle::<_, _, CastTraitsIrRegExpData>(regexp_data),
            subject,
            index,
            result_offsets_vector,
            result_offsets_vector_length,
        )
    }

    pub unsafe fn exec_(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String>,
        index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: u32,
    ) -> optional<i32> {
        match RegExpData::type_tag(regexp_data.arrow().arrow().arrow()) {
            RegExpDataType::ATOM => optional::from_value(RegExpImpl::atom_exec(
                isolate,
                trusted_cast::<AtomRegExpData, RegExpData, _, _>(regexp_data),
                subject,
                index,
                result_offsets_vector,
                result_offsets_vector_length as i32,
            )),
            RegExpDataType::IRREGEXP => RegExpImpl::irregexp_exec(
                isolate,
                trusted_cast::<IrRegExpData, RegExpData, _, _>(regexp_data),
                subject,
                index,
                result_offsets_vector,
                result_offsets_vector_length,
            ),
            RegExpDataType::EXPERIMENTAL => ExperimentalRegExp::exec_(
                isolate,
                trusted_cast::<IrRegExpData, RegExpData, _, _>(regexp_data),
                subject,
                index,
                result_offsets_vector,
                result_offsets_vector_length,
            ),
        }
    }

    pub unsafe fn exec_single(
        isolate: *mut Isolate,
        regexp: DirectHandle<JSRegExp>,
        subject: DirectHandle<String>,
        index: i32,
        last_match_info: DirectHandle<RegExpMatchInfo>,
    ) -> MaybeDirectHandle<Object> {
        rt::object!(stack_scope = StackScope::construct(isolate));
        let data = DirectHandle::with_object(
            JSRegExp::data(regexp.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)),
            isolate,
        );
        let capture_count = RegExpData::capture_count(data.arrow().arrow().arrow());
        let result_offsets_vector_length = JSRegExp::registers_for_capture_count(capture_count);
        rt::object!(
            result_vector_scope = ResultVectorScope::construct_with_size(isolate, result_offsets_vector_length)
        );
        let mut result = Self::exec_(
            isolate,
            data,
            subject,
            index,
            ResultVectorScope::value(result_vector_scope),
            result_offsets_vector_length as u32,
        );
        // DCHECK_EQ(!result, isolate->has_exception());
        if !result.to_bool() {
            return MaybeDirectHandle::new();
        }
        if *optional::value_mut(&raw mut result) == 0 {
            return MaybeDirectHandle::from_handle(FactoryBase::<Factory>::null_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ));
        }
        // DCHECK_EQ(result.value(), 1);
        MaybeDirectHandle::<Object>::from_direct_handle_regexp_match_info(Self::set_last_match_info(
            isolate,
            last_match_info,
            subject,
            capture_count,
            ResultVectorScope::value(result_vector_scope),
        ))
    }

    pub unsafe fn atom_exec_raw(
        isolate: *mut Isolate,
        data_address: usize,
        subject_address: usize,
        index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: i32,
    ) -> isize {
        let no_gc = DisallowGarbageCollection::new();
        let data = sbx_cast::<AtomRegExpData, _, CastTraitsAtomRegExpData>(trusted_cast::<
            TrustedObject,
            Object,
            _,
            Tagged<TrustedObject>,
        >(TaggedObject::with_usize(
            data_address,
        )));
        let subject = cast::<String, Object, _, Tagged<String>>(TaggedObject::with_usize(subject_address));
        let pattern = AtomRegExpData::pattern(data.arrow());
        let flags = JSRegExp::as_regexp_flags(RegExpData::flags(data.arrow() as *const RegExpData));
        let mut pattern_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut pattern_content, pattern.arrow(), &raw const no_gc);
        let mut subject_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut subject_content, subject.arrow(), &raw const no_gc);
        RegExpImpl::atom_exec_raw_flat_content(
            isolate,
            &raw const pattern_content,
            &raw const subject_content,
            index,
            flags,
            result_offsets_vector,
            result_offsets_vector_length,
            &raw const no_gc,
        ) as isize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureIndexLess {
    pub _empty: u8,
}

impl CaptureIndexLess {
    #[inline]
    // DCHECK_NOT_NULL(lhs);
    // DCHECK_NOT_NULL(rhs);
    pub unsafe fn call(self, lhs: *const Capture, rhs: *const Capture) -> bool {
        Capture::index(lhs) < Capture::index(rhs)
    }
}

rt::forward!(CaptureIndexLess as CallWithValue<Capture>: call(this: Self, lhs: *const Capture, rhs: *const Capture) -> bool = Self::call);

impl RegExp {
    pub unsafe fn create_capture_name_map(
        isolate: *mut Isolate,
        named_captures: *mut ZoneVector<*mut Capture>,
    ) -> DirectHandle<TrustedFixedArray> {
        if named_captures.is_null() {
            return DirectHandle::new();
        }
        // DCHECK(!named_captures->empty());
        // Named captures are sorted by name (because the set is used to ensure
        // name uniqueness). But the capture name map must to be sorted by index.

        sort_with_comp_ptr(
            ZoneVector::begin_mut(named_captures),
            ZoneVector::end_mut(named_captures),
            CaptureIndexLess { _empty: 0 },
        );
        let len = (ZoneVector::size(named_captures) as i32).wrapping_mul(2);
        let array = DirectHandle::from_handle(FactoryBase::<Factory>::new_trusted_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            len as u32,
            AllocationType::Trusted,
        ));
        let mut i: i32 = 0;
        for at_1 in rt::each(ZoneVector::begin_mut(named_captures), ZoneVector::end_mut(named_captures)) {
            let capture = *at_1 as *const Capture;
            let capture_name = ConstVector::with_data(
                ZoneVector::data(Capture::name(capture)),
                ZoneVector::size(Capture::name(capture)),
            );
            // CSA code in ConstructNewResultFromMatchInfo requires these strings to be
            // internalized so they can be used as property names in the 'exec' results.
            let name = DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::internalize_string_u16::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    capture_name,
                ),
            );
            TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::set_value(
                array.arrow().arrow().arrow() as *mut TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
                i.wrapping_mul(2) as u32,
                TaggedObject::from_tagged_impl(name.deref().base.base),
                DEFAULT_MODE,
            );
            TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::set(
                array.arrow().arrow().arrow() as *mut TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
                i.wrapping_mul(2).wrapping_add(1) as u32,
                Smi::from_int(Capture::index(capture)),
            );
            i = i.wrapping_add(1);
        }
        rt::dcheck!(i.wrapping_mul(2) == len);
        array
    }

    /// Set last match info.  If match is nullptr, then setting captures is
    /// omitted.
    pub unsafe fn set_last_match_info(
        isolate: *mut Isolate,
        last_match_info: DirectHandle<RegExpMatchInfo>,
        subject: DirectHandle<String>,
        capture_count: i32,
        match_: *mut i32,
    ) -> DirectHandle<RegExpMatchInfo> {
        let result = RegExpMatchInfo::reserve_captures(isolate, last_match_info, capture_count);
        if result.deref().base.base.ne(last_match_info.deref().base.base) {
            if last_match_info.deref().base.base.eq(Isolate::regexp_last_match_info(isolate).deref().base.base) {
                // This inner condition is only needed for special situations like the
                // regexp fuzzer, where we pass our own custom RegExpMatchInfo to
                // regexp::RegExpImpl::exec; there actually want to bypass the Isolate's
                // match info and execute the regexp without side effects.
                Context::set_regexp_last_match_info(
                    Isolate::native_context(isolate).arrow().arrow() as *mut Context,
                    result.deref(),
                );
            }
        }
        let capture_register_count = JSRegExp::registers_for_capture_count(capture_count);
        if !match_.is_null() {
            let mut i: i32 = 0;
            while i < capture_register_count {
                RegExpMatchInfo::set_capture(result.arrow().arrow().arrow(), i, *match_.offset(i as isize));
                RegExpMatchInfo::set_capture(result.arrow().arrow().arrow(), i + 1, *match_.offset((i + 1) as isize));
                i = i.wrapping_add(2);
            }
        }
        RegExpMatchInfo::set_last_subject(
            result.arrow().arrow().arrow(),
            subject.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        RegExpMatchInfo::set_last_input(
            result.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(subject.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        result
    }

    pub unsafe fn dot_print_for_testing(label: *const i8, node: *mut Node) {}

    pub unsafe fn compile_for_testing(
        isolate: *mut Isolate,
        zone: *mut Zone,
        data: *mut CompileData,
        flags: Flags<i32, i32, i32>,
        pattern: DirectHandle<String>,
        sample_subject: DirectHandle<String>,
        re_data: DirectHandle<IrRegExpData>,
        is_one_byte: bool,
    ) -> bool {
        RegExpImpl::compile(isolate, zone, data, flags, sample_subject, re_data, is_one_byte)
    }
}

// RegExp Atom implementation: Simple string search using indexOf.

pub unsafe fn atom_exec_raw_impl<PChar: Copy>(
    isolate: *mut Isolate,
    subject: ConstVector<u8>,
    pattern: ConstVector<PChar>,
    mut index: i32,
    flags: Flags<i32, i32, i32>,
    output: *mut i32,
    output_size: i32,
    no_gc: DisallowGarbageCollection,
) -> i32
where
    StringSearch<PChar, u8>: New<PChar>,
{
    let subject_length = subject.length();
    let pattern_length = pattern.length();
    // DCHECK_GT(pattern_length, 0);
    let max_index = subject_length.wrapping_sub(pattern_length);
    let mut search = <StringSearch<PChar, u8> as New<PChar>>::new(isolate, pattern);
    let mut i: i32 = 0;
    while i < output_size {
        if index > max_index {
            // Return number of matches.
            return i / JSRegExp::ATOM_REGISTER_COUNT;
        }
        index = StringSearch::search(&raw mut search, subject, index);
        if index == -1 {
            // Return number of matches.
            return i / JSRegExp::ATOM_REGISTER_COUNT;
        } else {
            *output.offset(i as isize) = index; // match start
            index = index.wrapping_add(pattern_length);
            *output.offset((i + 1) as isize) = index; // match end
        }
        i = i.wrapping_add(JSRegExp::ATOM_REGISTER_COUNT);
    }
    output_size / JSRegExp::ATOM_REGISTER_COUNT
}

pub unsafe fn atom_exec_raw_impl_u16<PChar: Copy>(
    isolate: *mut Isolate,
    subject: ConstVector<u16>,
    pattern: ConstVector<PChar>,
    mut index: i32,
    flags: Flags<i32, i32, i32>,
    output: *mut i32,
    output_size: i32,
    no_gc: DisallowGarbageCollection,
) -> i32
where
    StringSearch<PChar, u16>: New<PChar>,
{
    let subject_length = subject.length();
    let pattern_length = pattern.length();
    // DCHECK_GT(pattern_length, 0);
    let max_index = subject_length.wrapping_sub(pattern_length);
    let mut search = <StringSearch<PChar, u16> as New<PChar>>::new(isolate, pattern);
    let mut i: i32 = 0;
    while i < output_size {
        if index > 0 && index < subject_length && should_optionally_step_back_to_lead_surrogate(flags) {
            // See https://github.com/tc39/ecma262/issues/128 and
            // https://codereview.chromium.org/1608693003.
            if Utf16::is_trail_surrogate(*subject.index(index as usize) as i32)
                && Utf16::is_lead_surrogate(*subject.index(index.wrapping_sub(1) as usize) as i32)
            {
                index -= 1;
            }
        }
        if index > max_index {
            // Return number of matches.
            return i / JSRegExp::ATOM_REGISTER_COUNT;
        }
        index = StringSearch::search(&raw mut search, subject, index);
        if index == -1 {
            // Return number of matches.
            return i / JSRegExp::ATOM_REGISTER_COUNT;
        } else {
            *output.offset(i as isize) = index; // match start
            index = index.wrapping_add(pattern_length);
            *output.offset((i + 1) as isize) = index; // match end
        }
        i = i.wrapping_add(JSRegExp::ATOM_REGISTER_COUNT);
    }
    output_size / JSRegExp::ATOM_REGISTER_COUNT
}

pub trait New<PatternChar>: Sized {
    unsafe fn new(isolate: *mut Isolate, pattern: ConstVector<PatternChar>) -> Self;
}

impl RegExpImpl {
    pub unsafe fn atom_compile(
        isolate: *mut Isolate,
        re: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
        match_pattern: DirectHandle<String>,
    ) {
        Factory::set_regexp_atom_data(
            Isolate::factory(isolate),
            re,
            original_source,
            escaped_source,
            JSRegExp::as_js_regexp_flags(flags),
            match_pattern,
        );
    }

    pub unsafe fn atom_exec_raw(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<AtomRegExpData>,
        mut subject: DirectHandle<String>,
        index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: i32,
    ) -> i32 {
        subject = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, subject, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        let needle = AtomRegExpData::pattern(regexp_data.arrow().arrow().arrow());
        let flags =
            JSRegExp::as_regexp_flags(RegExpData::flags(regexp_data.arrow().arrow().arrow() as *const RegExpData));
        let mut needle_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut needle_content, needle.arrow(), &raw const no_gc);
        let mut subject_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut subject_content, subject.arrow().arrow().arrow(), &raw const no_gc);
        Self::atom_exec_raw_flat_content(
            isolate,
            &raw const needle_content,
            &raw const subject_content,
            index,
            flags,
            result_offsets_vector,
            result_offsets_vector_length,
            &raw const no_gc,
        )
    }

    pub unsafe fn atom_exec_raw_flat_content(
        isolate: *mut Isolate,
        pattern: *const FlatContent,
        subject: *const FlatContent,
        index: i32,
        flags: Flags<i32, i32, i32>,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: i32,
        no_gc: *const DisallowGarbageCollection,
    ) -> i32 {
        rt::dcheck!(index >= 0);
        rt::dcheck!(index as i128 <= FlatContent::length(subject) as i128);
        check_eq!(
            result_offsets_vector_length % JSRegExp::ATOM_REGISTER_COUNT,
            0,
            c"result_offsets_vector_length % JSRegExp::kAtomRegisterCount == 0"
        );
        // DCHECK(pattern.is_flat());
        // DCHECK(subject.is_flat());
        if FlatContent::is_one_byte(pattern) {
            if FlatContent::is_one_byte(subject) {
                atom_exec_raw_impl(
                    isolate,
                    FlatContent::to_one_byte_vector(subject),
                    FlatContent::to_one_byte_vector(pattern),
                    index,
                    flags,
                    result_offsets_vector,
                    result_offsets_vector_length,
                    *no_gc,
                )
            } else {
                atom_exec_raw_impl_u16(
                    isolate,
                    FlatContent::to_uc16_vector(subject),
                    FlatContent::to_one_byte_vector(pattern),
                    index,
                    flags,
                    result_offsets_vector,
                    result_offsets_vector_length,
                    *no_gc,
                )
            }
        } else if FlatContent::is_one_byte(subject) {
            atom_exec_raw_impl(
                isolate,
                FlatContent::to_one_byte_vector(subject),
                FlatContent::to_uc16_vector(pattern),
                index,
                flags,
                result_offsets_vector,
                result_offsets_vector_length,
                *no_gc,
            )
        } else {
            atom_exec_raw_impl_u16(
                isolate,
                FlatContent::to_uc16_vector(subject),
                FlatContent::to_uc16_vector(pattern),
                index,
                flags,
                result_offsets_vector,
                result_offsets_vector_length,
                *no_gc,
            )
        }
    }

    pub unsafe fn atom_exec(
        isolate: *mut Isolate,
        re_data: DirectHandle<AtomRegExpData>,
        subject: DirectHandle<String>,
        index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: i32,
    ) -> i32 {
        let res =
            Self::atom_exec_raw(isolate, re_data, subject, index, result_offsets_vector, result_offsets_vector_length);
        rt::dcheck!(res == IrregexpResult::RE_FAILURE as i32 || res == IrregexpResult::RE_SUCCESS as i32);
        res
    }

    // Irregexp implementation.

    // Ensures that the regexp object contains a compiled version of the
    // source for either one-byte or two-byte subject strings.
    // If the compiled version doesn't already exist, it is compiled
    // from the source pattern.
    // If compilation fails, an exception is thrown and this function
    // returns false.

    #[inline]
    pub unsafe fn ensure_compiled_irregexp(
        isolate: *mut Isolate,
        re_data: DirectHandle<IrRegExpData>,
        sample_subject: DirectHandle<String>,
        is_one_byte: bool,
    ) -> bool {
        let has_bytecode = IrRegExpData::has_bytecode(re_data.arrow().arrow().arrow(), is_one_byte);
        let needs_initial_compilation = !IrRegExpData::has_code(re_data.arrow().arrow().arrow(), is_one_byte);
        // Recompile is needed when we're dealing with the first execution of the
        // regexp after the decision to tier up has been made. If the tiering up
        // strategy is not in use, this value is always false.
        // The has_bytecode check detects post-tier-up state: after successful
        // tier-up, bytecode is cleared, so marked_for_tier_up() && !has_bytecode &&
        // has_code means tier-up already completed. With tier_up_ticks=0 however,
        // tier-up is requested immediately before any compilation, so !has_bytecode
        // && needs_initial_compilation means we need to compile bytecode first.
        let needs_tier_up_compilation = IrRegExpData::marked_for_tier_up(re_data.arrow().arrow().arrow())
            && (has_bytecode || needs_initial_compilation);
        if !needs_initial_compilation && !needs_tier_up_compilation {
            // DCHECK(re_data->has_code(is_one_byte));
            // DCHECK_IMPLIES(v8_flags.regexp_interpret_all, has_bytecode);
            return true;
        }
        if V8_FLAGS.regexp_assemble_from_bytecode.to_value() && needs_tier_up_compilation {
            if Self::compile_irregexp_from_bytecode(isolate, re_data, sample_subject, is_one_byte) {
                return true;
            }
            // compile_irregexp_from_bytecode() itself doesn't throw exceptions, but in
            // case of eager tier-ups we call compile_irregexp_from_source() which might
            // throw.
            if Isolate::has_exception(isolate) {
                return false;
            }
            // If Assembling from bytecode wasn't successful, we fall-through to the
            // old pipeline compiling everything from scratch.
            if FlagValues::TRACE_REGEXP_ASSEMBLER.to_value() {
                printf(c"JSRegExp object (data: %p) has unsupported bytecodes for assembling from bytecode. Falling back to re-compilation.\n".as_ptr(), rt::va!(HeapObject::ptr(re_data.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void));
            }
        }
        // The compilation target is a Bytecode if we're interpreting all regexp
        // objects, or if we're using the tier-up strategy but the tier-up hasn't
        // happened yet. The compilation target is a Native if we're using the
        // tier-up strategy and we need to recompile to tier-up, or if we're producing
        // native code for all regexp objects.
        let compilation_target: CompilationTarget =
            if IrRegExpData::should_produce_bytecode(re_data.arrow().arrow().arrow()) {
                CompilationTarget::Bytecode
            } else {
                CompilationTarget::Native
            };
        Self::compile_irregexp_from_source(isolate, re_data, sample_subject, is_one_byte, compilation_target)
    }

    pub unsafe fn compile_irregexp_from_source(
        isolate: *mut Isolate,
        re_data: DirectHandle<IrRegExpData>,
        sample_subject: DirectHandle<String>,
        is_one_byte: bool,
        compilation_target: CompilationTarget,
    ) -> bool {
        // Since we can't abort gracefully during compilation, check for sufficient
        // stack space (including the additional gap as used for Turbofan
        // compilation) here in advance.
        let check = StackLimitCheck::new(isolate);
        if StackLimitCheck::js_has_overflowed(&raw const check, (STACK_SPACE_REQUIRED_FOR_COMPILATION * KB) as usize) {
            RegExp::throw_regexp_exception(
                isolate,
                DirectHandle::<RegExpData>::from_direct_handle_ir_regexp_data(re_data),
                Error::AnalysisStackOverflow,
            );
            return false;
        }
        // Compile the RegExp.
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"CompileIrregexpFromSource".as_ptr()));
        rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
        // DCHECK(CodeIsValidForPreCompilation(isolate, re_data, is_one_byte));
        let flags = JSRegExp::as_regexp_flags(RegExpData::flags(re_data.arrow().arrow().arrow() as *const RegExpData));
        let mut original_source = DirectHandle::with_object(
            RegExpData::original_source(re_data.arrow().arrow().arrow() as *const RegExpData),
            isolate,
        );
        DirectHandle::with_object(
            RegExpData::escaped_source(re_data.arrow().arrow().arrow() as *const RegExpData),
            isolate,
        );
        original_source =
            String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, original_source, AllocationType::Young);
        let mut compile_data = CompileData::new();
        if !Parser::parse_regexp_from_heap_string(isolate, zone, original_source, flags, &raw mut compile_data) {
            // Throw an exception if we fail to parse the pattern.
            // THIS SHOULD NOT HAPPEN. We already pre-parsed it successfully once.
            RegExp::throw_regexp_exception(
                isolate,
                DirectHandle::<RegExpData>::from_direct_handle_ir_regexp_data(re_data),
                compile_data.error,
            );
            return false;
        }
        // The capture_count cannot change in any valid scenario. Prevent corrupted
        // pattern strings from generating invalid regexp code.
        let _cmp =
            cmp_eq_impl_i32(compile_data.capture_count, IrRegExpData::capture_count(re_data.arrow().arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"compile_data.capture_count == re_data->capture_count()");
        let can_be_zero_length = Tree::min_match(compile_data.tree) == 0;
        IrRegExpData::set_can_be_zero_length(re_data.arrow().arrow().arrow(), can_be_zero_length);
        compile_data.compilation_target = compilation_target;
        let compilation_succeeded =
            Self::compile(isolate, zone, &raw mut compile_data, flags, sample_subject, re_data, is_one_byte);
        if !compilation_succeeded {
            rt::dcheck!(!matches!(compile_data.error, Error::None));
            RegExp::throw_regexp_exception(
                isolate,
                DirectHandle::<RegExpData>::from_direct_handle_ir_regexp_data(re_data),
                compile_data.error,
            );
            return false;
        }
        if matches!(compile_data.compilation_target, CompilationTarget::Native) {
            IrRegExpData::set_code(
                re_data.arrow().arrow().arrow(),
                is_one_byte,
                sbx_cast::<_, _, CastTraitsCode>(trusted_cast::<TrustedObject, Object, _, Tagged<TrustedObject>>(
                    compile_data.code.deref_object(),
                )),
            );
            // Reset bytecode to uninitialized. In case we use tier-up we know that
            // tier-up has happened this way.
            IrRegExpData::clear_bytecode(re_data.arrow().arrow().arrow(), is_one_byte);
        } else {
            rt::dcheck!(matches!(compile_data.compilation_target, CompilationTarget::Bytecode));
            // Store code generated by compiler in bytecode and trampoline to
            // interpreter in code.
            IrRegExpData::set_bytecode(
                re_data.arrow().arrow().arrow(),
                is_one_byte,
                sbx_cast::<_, _, CastTraitsTrustedByteArray>(trusted_cast::<
                    TrustedObject,
                    Object,
                    _,
                    Tagged<TrustedObject>,
                >(compile_data.code.deref_object())),
            );
            let trampoline = DirectHandle::from_handle(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::RegExpInterpreterTrampoline,
            ));
            IrRegExpData::set_code(re_data.arrow().arrow().arrow(), is_one_byte, trampoline.deref());
        }
        let register_max = IrRegExpData::max_register_count(re_data.arrow().arrow().arrow());
        if compile_data.register_count > register_max {
            IrRegExpData::set_max_register_count(re_data.arrow().arrow().arrow(), compile_data.register_count);
        }
        true
    }
}

/// Create the correct assembler for the architecture.
pub unsafe fn create_native_macro_assembler(
    isolate: *mut Isolate,
    zone: *mut Zone,
    is_one_byte: bool,
    output_register_count: i32,
) -> unique_ptr<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>> {
    let mut macro_assembler = unique_ptr::<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>::new();
    let _macro_assembler = rt::guard(&raw mut macro_assembler);
    let mode: RegExpMacroAssemblerMode =
        if is_one_byte { RegExpMacroAssembler::LATIN1 } else { RegExpMacroAssembler::UC16 };
    let p = rt::operator_new(size_of::<RegExpMacroAssemblerX64>()) as *mut RegExpMacroAssemblerX64;
    RegExpMacroAssemblerX64::construct(p, isolate, zone, mode, output_register_count);
    unique_ptr::<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>::reset_ptr::<(), (), ()>(
        &raw mut macro_assembler,
        p as *mut RegExpMacroAssembler,
    );
    core::mem::forget(_macro_assembler);
    macro_assembler
}

pub unsafe fn set_backtrack_and_experimental_fallback(
    macro_assembler: *mut RegExpMacroAssembler,
    re_data: DirectHandle<IrRegExpData>,
) {
    let mut backtrack_limit = IrRegExpData::backtrack_limit(re_data.arrow().arrow().arrow()) as u32;
    if V8_FLAGS.enable_experimental_regexp_engine_on_excessive_backtracks.to_value()
        && IrRegExpData::is_linear_executable(re_data.arrow().arrow().arrow())
    {
        if backtrack_limit == JSRegExp::NO_BACKTRACK_LIMIT {
            backtrack_limit = V8_FLAGS.regexp_backtracks_before_fallback.to_value();
        } else {
            backtrack_limit = backtrack_limit.min(V8_FLAGS.regexp_backtracks_before_fallback.value());
        }
        IrRegExpData::set_backtrack_limit(re_data.arrow().arrow().arrow(), backtrack_limit as i32);
        RegExpMacroAssembler::set_backtrack_limit(macro_assembler, backtrack_limit);
        RegExpMacroAssembler::set_can_fallback(macro_assembler, true);
    } else {
        RegExpMacroAssembler::set_backtrack_limit(macro_assembler, backtrack_limit);
        RegExpMacroAssembler::set_can_fallback(macro_assembler, false);
    }
}

impl RegExpImpl {
    pub unsafe fn compile_irregexp_from_bytecode(
        isolate: *mut Isolate,
        re_data: DirectHandle<IrRegExpData>,
        sample_subject: DirectHandle<String>,
        is_one_byte: bool,
    ) -> bool {
        // DCHECK(v8_flags.regexp_assemble_from_bytecode);
        if !IrRegExpData::has_bytecode(re_data.arrow().arrow().arrow(), is_one_byte) {
            // This can only happen if we decided to immediately tier-up for long
            // subject strings or global mode. For this case we create bytecode and
            // immediately assemble JIT code from it.
            // DCHECK(!re_data->has_code(is_one_byte));
            if !Self::compile_irregexp_from_source(
                isolate,
                re_data,
                sample_subject,
                is_one_byte,
                CompilationTarget::Bytecode,
            ) {
                return false;
            }
        }
        // DCHECK(re_data->has_bytecode(is_one_byte));
        // DCHECK(re_data->marked_for_tier_up());
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"CompileIrregexpFromBytecode".as_ptr()));
        let bytecode =
            DirectHandle::with_object(IrRegExpData::bytecode(re_data.arrow().arrow().arrow(), is_one_byte), isolate);
        let flags = JSRegExp::as_regexp_flags(RegExpData::flags(re_data.arrow().arrow().arrow() as *const RegExpData));
        let output_register_count =
            JSRegExp::registers_for_capture_count(IrRegExpData::capture_count(re_data.arrow().arrow().arrow()));
        rt::scoped!(unique_ptr<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>, macro_assembler = create_native_macro_assembler(isolate, zone, is_one_byte, output_register_count));
        if is_global(flags) {
            let mut mode = RegExpMacroAssemblerGlobalMode::GLOBAL;
            if !IrRegExpData::can_be_zero_length(re_data.arrow().arrow().arrow()) {
                mode = RegExpMacroAssemblerGlobalMode::GLOBAL_NO_ZERO_LENGTH_CHECK;
            } else if is_either_unicode(flags) {
                mode = RegExpMacroAssemblerGlobalMode::GLOBAL_UNICODE;
            }
            RegExpMacroAssembler::set_global_mode(macro_assembler.arrow(), mode);
        }
        set_backtrack_and_experimental_fallback(macro_assembler.get(), re_data);
        rt::object!(code_gen = CodeGenerator::construct(isolate, macro_assembler.get(), bytecode));
        let result = CodeGenerator::assemble(
            code_gen,
            DirectHandle::<RegExpData>::from_direct_handle_ir_regexp_data(re_data),
            flags,
        );
        if !result.succeeded() {
            // We only expect unsupported bytecodes here if assembling failed.
            // This is an internal error, so we won't raise an exception.
            // DCHECK_EQ(result.error(), Error::UnsupportedBytecode);
            return false;
        }
        IrRegExpData::set_code(re_data.arrow().arrow().arrow(), is_one_byte, result.code().deref());
        // Reset bytecode to uninitialized. In case we use tier-up we know that
        // tier-up has happened this way.
        IrRegExpData::clear_bytecode(re_data.arrow().arrow().arrow(), is_one_byte);
        true
    }

    /// Prepares a JSRegExp object with Irregexp-specific data.
    pub unsafe fn irregexp_initialize(
        isolate: *mut Isolate,
        re: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
        capture_count: i32,
        backtrack_limit: u32,
        bit_field: u32,
        named_captures: *mut ZoneVector<*mut Capture>,
    ) {
        let capture_name_map = RegExp::create_capture_name_map(isolate, named_captures);
        // Initialize compiled code entries to null.
        Factory::set_regexp_irregexp_data(
            Isolate::factory(isolate),
            re,
            original_source,
            escaped_source,
            JSRegExp::as_js_regexp_flags(flags),
            capture_count,
            backtrack_limit,
            bit_field,
            capture_name_map,
        );
    }

    /// Prepare a RegExp for being executed one or more times (using
    /// IrregexpExecOnce) on the subject.
    /// This ensures that the regexp is compiled for the subject, and that
    /// the subject is flat.
    /// Returns the number of integer spaces required by IrregexpExecOnce
    /// as its "registers" argument.  If the regexp cannot be compiled,
    /// an exception is thrown as indicated by a negative return value.
    pub unsafe fn irregexp_prepare(
        isolate: *mut Isolate,
        re_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String>,
    ) -> i32 {
        // DCHECK(subject->is_flat());
        // Check representation of the underlying storage.
        let is_one_byte = String::is_one_byte_representation_underneath(subject.deref());
        if !Self::ensure_compiled_irregexp(isolate, re_data, subject, is_one_byte) {
            return -1;
        }
        // Only reserve room for output captures. Internal registers are allocated by
        // the engine.
        JSRegExp::registers_for_capture_count(IrRegExpData::capture_count(re_data.arrow().arrow().arrow()))
    }

    /// Execute a regular expression on the subject, starting from index.
    /// If matching succeeds, return the number of matches.  This can be larger
    /// than one in the case of global regular expressions.
    /// The captures and subcaptures are stored into the registers vector.
    /// If matching fails, returns RE_FAILURE.
    /// If execution fails, sets an exception and returns RE_EXCEPTION.
    pub unsafe fn irregexp_exec_raw(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String>,
        index: i32,
        output: *mut i32,
        output_size: i32,
    ) -> i32 {
        rt::dcheck!(0 <= index);
        // DCHECK_LE(index, subject->length());
        // DCHECK(subject->is_flat());
        // DCHECK_GE(output_size, JSRegExp::registers_for_capture_count(regexp_data->capture_count()));
        let mut is_one_byte = String::is_one_byte_representation_underneath(subject.deref());
        if !IrRegExpData::should_produce_bytecode(regexp_data.arrow().arrow().arrow()) {
            loop {
                Self::ensure_compiled_irregexp(isolate, regexp_data, subject, is_one_byte);
                synchronization_point!(string_view::of(c"IrregexpExecRaw_JIT"));
                // The stack is used to allocate registers for the compiled regexp code.
                // This means that in case of failure, the output registers array is left
                // untouched and contains the capture results from the previous successful
                // match.  We can use that to set the last match info lazily.
                let res = NativeRegExpMacroAssembler::match_(
                    regexp_data,
                    subject,
                    is_one_byte,
                    output,
                    output_size,
                    index,
                    isolate,
                );
                if res != NativeRegExpMacroAssemblerResult::RETRY as i32 {
                    rt::dcheck!(
                        res != NativeRegExpMacroAssemblerResult::EXCEPTION as i32 || Isolate::has_exception(isolate)
                    );
                    const { assert!(NativeRegExpMacroAssemblerResult::SUCCESS as i32 == IrregexpResult::RE_SUCCESS as i32) };
                    const { assert!(NativeRegExpMacroAssemblerResult::FAILURE as i32 == IrregexpResult::RE_FAILURE as i32) };
                    const {
                        assert!(
                            NativeRegExpMacroAssemblerResult::EXCEPTION as i32 == IrregexpResult::RE_EXCEPTION as i32
                        )
                    };
                    return res;
                }
                // If result is RETRY, the string has changed representation, and we
                // must restart from scratch.
                // In this case, it means we must make sure we are prepared to handle
                // the, potentially, different subject (the string can switch between
                // being internal and external, and even between being Latin1 and
                // UC16, but the characters are always the same).
                is_one_byte = String::is_one_byte_representation_underneath(subject.deref());
            }
        } else {
            // DCHECK(regexp_data->should_produce_bytecode());
            loop {
                let result = IrregexpInterpreter::match_for_call_from_runtime(
                    isolate,
                    regexp_data,
                    subject,
                    output,
                    output_size,
                    index,
                );
                rt::dcheck!(
                    !(result == IrregexpInterpreterResult::EXCEPTION as i32) || Isolate::has_exception(isolate)
                );
                const { assert!(IrregexpInterpreterResult::FAILURE as i32 == 0) };
                const { assert!(IrregexpInterpreterResult::SUCCESS as i32 == 1) };
                const { assert!((IrregexpInterpreterResult::FALLBACK_TO_EXPERIMENTAL as i32) < 0) };
                const { assert!((IrregexpInterpreterResult::EXCEPTION as i32) < 0) };
                const { assert!((IrregexpInterpreterResult::RETRY as i32) < 0) };
                if result >= IrregexpInterpreterResult::FAILURE as i32 {
                    return result;
                }
                if result == IrregexpInterpreterResult::RETRY as i32 {
                    // The string has changed representation, and we must restart the
                    // match. We need to reset the tier up to start over with compilation.
                    if V8_FLAGS.regexp_tier_up.to_value() {
                        IrRegExpData::reset_last_tier_up_tick(regexp_data.arrow().arrow().arrow());
                    }
                    is_one_byte = String::is_one_byte_representation_underneath(subject.deref());
                    Self::ensure_compiled_irregexp(isolate, regexp_data, subject, is_one_byte);
                } else {
                    rt::dcheck!(
                        result == IrregexpInterpreterResult::EXCEPTION as i32
                            || result == IrregexpInterpreterResult::FALLBACK_TO_EXPERIMENTAL as i32
                    );
                    return result;
                }
            }
        }
    }

    /// Execute an Irregexp bytecode pattern. Returns the number of matches, or an
    /// empty handle in case of an exception.
    pub unsafe fn irregexp_exec(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<IrRegExpData>,
        mut subject: DirectHandle<String>,
        previous_index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: u32,
    ) -> optional<i32> {
        subject = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, subject, AllocationType::Young);
        let original_register_count =
            JSRegExp::registers_for_capture_count(IrRegExpData::capture_count(regexp_data.arrow().arrow().arrow()));
        // Maybe force early tier up:
        if V8_FLAGS.regexp_tier_up.to_value() {
            if String::length(subject.arrow().arrow().arrow()) >= JSRegExp::TIER_UP_FOR_SUBJECT_LENGTH_VALUE as u32 {
                // For very long subject strings, the regexp interpreter is currently much
                // slower than the jitted code execution. If the tier-up strategy is
                // turned on, we want to avoid this performance penalty so we eagerly
                // tier-up if the subject string length is equal or greater than the given
                // heuristic value.
                IrRegExpData::mark_tier_up_for_next_exec(regexp_data.arrow().arrow().arrow());
            } else if (original_register_count as u32) < result_offsets_vector_length {
                // Tier up because the interpreter doesn't do global execution.
                IrRegExpData::mark_tier_up_for_next_exec(regexp_data.arrow().arrow().arrow());
            }
        }
        let is_one_byte = String::is_one_byte_representation_underneath(subject.deref());
        let had_code = IrRegExpData::has_code(regexp_data.arrow().arrow().arrow(), is_one_byte);
        let output_register_count = Self::irregexp_prepare(isolate, regexp_data, subject);
        if output_register_count < 0 {
            rt::dcheck!(Isolate::has_exception(isolate));
            return optional::<i32>::new_2();
        }
        // The call above is what fills in the filters, so this exec already passed
        // the builtin's check while they were still empty.  Check it here instead,
        // so that the exec which compiles rejects like every later one.
        if !had_code && IrRegExpData::has_code(regexp_data.arrow().arrow().arrow(), is_one_byte) {
            let no_gc = DisallowGarbageCollection::new();
            let mut content = rt::room!(FlatContent);
            String::get_flat_content(&raw mut content, subject.arrow().arrow().arrow(), &raw const no_gc);
            if FlatContent::is_one_byte(&raw const content)
                && RegExpData::quick_check_rejects(
                    regexp_data.arrow().arrow().arrow() as *const RegExpData,
                    FlatContent::to_one_byte_vector(&raw const content),
                    previous_index,
                )
            {
                return optional::from_value(0);
            }
        }
        // TODO(jgruber): Consider changing these into DCHECKs once we're convinced
        // the conditions hold.
        check_eq!(original_register_count, output_register_count, c"original_register_count == output_register_count");
        check_le_3!(
            output_register_count as u32,
            result_offsets_vector_length,
            c"static_cast<uint32_t>(output_register_count) <= result_offsets_vector_length"
        );
        rt::object!(stack_scope = StackScope::construct(isolate));
        let res = Self::irregexp_exec_raw(
            isolate,
            regexp_data,
            subject,
            previous_index,
            result_offsets_vector,
            result_offsets_vector_length as i32,
        );
        if res >= IrregexpResult::RE_SUCCESS as i32 {
            optional::from_value(res)
        } else if res == IrregexpResult::RE_FALLBACK_TO_EXPERIMENTAL as i32 {
            ExperimentalRegExp::oneshot_exec(
                isolate,
                regexp_data,
                subject,
                previous_index,
                result_offsets_vector,
                result_offsets_vector_length,
            )
        } else if res == IrregexpResult::RE_EXCEPTION as i32 {
            optional::<i32>::new_2()
        } else {
            optional::<i32>::from_value(0)
        }
    }

    /// Returns true on success, false on failure.
    pub unsafe fn compile(
        isolate: *mut Isolate,
        zone: *mut Zone,
        data: *mut CompileData,
        flags: Flags<i32, i32, i32>,
        mut sample_subject: DirectHandle<String>,
        re_data: DirectHandle<IrRegExpData>,
        is_one_byte: bool,
    ) -> bool {
        if JSRegExp::registers_for_capture_count((*data).capture_count) > RegExpMacroAssembler::MAX_REGISTER_COUNT {
            (*data).error = Error::TooLarge;
            return false;
        }
        rt::local!(compiler = Compiler::construct(isolate, zone, (*data).capture_count, flags, is_one_byte));
        if Compiler::optimize(compiler) {
            Compiler::set_optimize(
                compiler,
                String::length(
                    RegExpData::original_source(re_data.arrow().arrow().arrow() as *const RegExpData).arrow(),
                ) <= RegExp::MAX_OPTIMIZED_PATTERN_LENGTH as u32,
            );
        }
        // Sample some characters from the middle of the string.
        sample_subject =
            String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, sample_subject, AllocationType::Young);
        let start: u32;
        let end: u32;
        if String::length(sample_subject.arrow().arrow().arrow()) > SAMPLE_SIZE as u32 {
            start = String::length(sample_subject.arrow().arrow().arrow()).wrapping_sub(SAMPLE_SIZE as u32) / 2;
            end = start.wrapping_add(SAMPLE_SIZE as u32);
        } else {
            start = 0;
            end = String::length(sample_subject.arrow().arrow().arrow());
        }
        for i in start..end {
            FrequencyCollator::count_character(
                Compiler::frequency_collator(compiler),
                String::get(sample_subject.arrow().arrow().arrow(), i) as i32,
            );
        }
        (*data).node = Compiler::preprocess_regexp(compiler, data, is_one_byte);
        if !matches!((*data).error, Error::None) {
            return false;
        }
        (*data).error = analyze_regexp(isolate, is_one_byte, (*data).node);
        if !matches!((*data).error, Error::None) {
            return false;
        }
        rt::scoped!(unique_ptr<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>, macro_assembler = unique_ptr::<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>::new());
        if matches!((*data).compilation_target, CompilationTarget::Native) {
            // Native regexp implementation.
            // DCHECK(!v8_flags.jitless);
            let output_register_count = JSRegExp::registers_for_capture_count((*data).capture_count);
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut macro_assembler,
                &mut rt::scoped(create_native_macro_assembler(isolate, zone, is_one_byte, output_register_count)).0,
            );
        } else {
            rt::dcheck!(matches!((*data).compilation_target, CompilationTarget::Bytecode));
            // Interpreted regexp implementation.
            let p = rt::operator_new(size_of::<BytecodeGenerator>()) as *mut BytecodeGenerator;
            BytecodeGenerator::construct(
                p,
                isolate,
                zone,
                if is_one_byte { RegExpMacroAssembler::LATIN1 } else { RegExpMacroAssembler::UC16 },
            );
            unique_ptr::<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>::reset_ptr::<(), (), ()>(
                &raw mut macro_assembler,
                p as *mut RegExpMacroAssembler,
            );
        }
        set_backtrack_and_experimental_fallback(macro_assembler.get(), re_data);
        // Inserted here, instead of in Assembler, because it depends on information
        // in the AST that isn't replicated in the Node structure.
        let is_end_anchored = Tree::dyn_is_certainly_anchored_at_end((*data).tree, Node::RECURSION_BUDGET);
        let is_start_anchored = Tree::dyn_is_certainly_anchored_at_start((*data).tree, Node::RECURSION_BUDGET);
        let max_length = Tree::max_match((*data).tree);
        if is_end_anchored && !is_start_anchored && !is_sticky(flags) && max_length < MAX_BACKSEARCH_LIMIT {
            RegExpMacroAssembler::set_current_position_from_end(macro_assembler.arrow(), max_length);
        }
        if is_global(flags) {
            let mut mode = RegExpMacroAssemblerGlobalMode::GLOBAL;
            if Tree::min_match((*data).tree) > 0 {
                mode = RegExpMacroAssemblerGlobalMode::GLOBAL_NO_ZERO_LENGTH_CHECK;
            } else if is_either_unicode(flags) {
                mode = RegExpMacroAssemblerGlobalMode::GLOBAL_UNICODE;
            }
            RegExpMacroAssembler::set_global_mode(macro_assembler.arrow(), mode);
        }
        let result = Compiler::assemble(
            compiler,
            isolate,
            macro_assembler.get(),
            (*data).node,
            (*data).capture_count,
            DirectHandle::<RegExpData>::from_direct_handle_ir_regexp_data(re_data),
        );
        // Code / bytecode printing.
        if !matches!(result.error, Error::None) {
            (*data).error = result.error;
        }
        (*data).code = result.code;
        (*data).register_count = result.num_registers;
        CompilerCompilationResult::succeeded(&raw const result)
    }
}

/// Sample some characters from the middle of the string.
pub const SAMPLE_SIZE: i32 = 128;

pub const MAX_BACKSEARCH_LIMIT: i32 = 1024;

impl GlobalExecRunner {
    pub unsafe fn construct(
        this: *mut Self,
        regexp_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String>,
        isolate: *mut Isolate,
    ) {
        ResultVectorScope::construct(&raw mut (*this).result_vector_scope, isolate);
        (*this).num_matches = 0;
        (*this).current_match_index = 0;
        (*this).registers_per_match = 0;
        (*this).register_array = ptr::null_mut();
        (*this).register_array_size = 0;
        (*this).regexp_data = regexp_data;
        (*this).subject = subject;
        (*this).isolate = isolate;
        // DCHECK(is_global(JSRegExp::as_regexp_flags(regexp_data->flags())));
        match RegExpData::type_tag((*this).regexp_data.arrow().arrow().arrow()) {
            RegExpDataType::ATOM => {
                (*this).registers_per_match = JSRegExp::ATOM_REGISTER_COUNT;
                (*this).register_array_size = Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE;
            }
            RegExpDataType::IRREGEXP => {
                (*this).registers_per_match = RegExpImpl::irregexp_prepare(
                    (*this).isolate,
                    trusted_cast::<IrRegExpData, RegExpData, _, _>((*this).regexp_data),
                    (*this).subject,
                );
                if (*this).registers_per_match < 0 {
                    (*this).num_matches = -1; // Signal exception.
                    return;
                }
                if IrRegExpData::should_produce_bytecode(
                    trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>((*this).regexp_data)
                        .arrow()
                        .arrow()
                        .arrow(),
                ) {
                    // Global loop in interpreted regexp is not implemented.  We choose the
                    // size of the offsets vector so that it can only store one match.
                    (*this).register_array_size = (*this).registers_per_match;
                } else {
                    (*this).register_array_size =
                        (*this).registers_per_match.max(Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE);
                }
            }
            RegExpDataType::EXPERIMENTAL => {
                if !ExperimentalRegExp::is_compiled(
                    trusted_cast::<IrRegExpData, RegExpData, _, _>((*this).regexp_data),
                    (*this).isolate,
                ) && !ExperimentalRegExp::compile(
                    (*this).isolate,
                    trusted_cast::<IrRegExpData, RegExpData, _, _>((*this).regexp_data),
                ) {
                    rt::dcheck!(Isolate::has_exception(isolate));
                    (*this).num_matches = -1; // Signal exception.
                    return;
                }
                (*this).registers_per_match = JSRegExp::registers_for_capture_count(IrRegExpData::capture_count(
                    trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>((*this).regexp_data)
                        .arrow()
                        .arrow()
                        .arrow(),
                ));
                (*this).register_array_size =
                    (*this).registers_per_match.max(Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE);
            }
        }
        // Cache the result vector location.

        (*this).register_array =
            ResultVectorScope::initialize(&raw mut (*this).result_vector_scope, (*this).register_array_size);
        // Set state so that fetching the results the first time triggers a call
        // to the compiled regexp.
        (*this).current_match_index = Self::max_matches(this).wrapping_sub(1);
        (*this).num_matches = Self::max_matches(this);
        rt::dcheck!(2 <= (*this).registers_per_match); // Each match has at least one capture.
        rt::dcheck!((*this).register_array_size >= (*this).registers_per_match);
        let last_match = (*this)
            .register_array
            .offset((*this).current_match_index.wrapping_mul((*this).registers_per_match) as isize);
        *last_match.add(0) = -1;
        *last_match.add(1) = 0;
    }

    pub unsafe fn advance_zero_length(this: *const Self, last_index: i32) -> i32 {
        if is_either_unicode(JSRegExp::as_regexp_flags(RegExpData::flags((*this).regexp_data.arrow().arrow().arrow())))
            && (last_index.wrapping_add(1) as u32) < String::length((*this).subject.arrow().arrow().arrow())
            && Utf16::is_lead_surrogate(String::get((*this).subject.arrow().arrow().arrow(), last_index as u32) as i32)
            && Utf16::is_trail_surrogate(String::get(
                (*this).subject.arrow().arrow().arrow(),
                last_index.wrapping_add(1) as u32,
            ) as i32)
        {
            // Advance over the surrogate pair.
            return last_index.wrapping_add(2);
        }
        last_index.wrapping_add(1)
    }

    /// Fetch the next entry in the cache for global regexp match results.
    /// This does not set the last match info.  Upon failure, nullptr is
    /// returned. The cause can be checked with Result().  The previous result is
    /// still in available in memory when a failure happens.
    pub unsafe fn fetch_next(this: *mut Self) -> *mut i32 {
        (*this).current_match_index = (*this).current_match_index.wrapping_add(1);
        if (*this).current_match_index >= (*this).num_matches {
            // Current batch of results exhausted.
            // Fail if last batch was not even fully filled.
            if (*this).num_matches < Self::max_matches(this) {
                (*this).num_matches = 0; // Signal failed match.
                return ptr::null_mut();
            }
            let last_match = (*this)
                .register_array
                .offset((*this).current_match_index.wrapping_sub(1).wrapping_mul((*this).registers_per_match) as isize);
            let mut last_end_index = *last_match.add(1);
            match RegExpData::type_tag((*this).regexp_data.arrow().arrow().arrow()) {
                RegExpDataType::ATOM => {
                    (*this).num_matches = RegExpImpl::atom_exec_raw(
                        (*this).isolate,
                        trusted_cast::<AtomRegExpData, RegExpData, _, _>((*this).regexp_data),
                        (*this).subject,
                        last_end_index,
                        (*this).register_array,
                        (*this).register_array_size,
                    );
                }
                RegExpDataType::EXPERIMENTAL => {
                    // DCHECK(ExperimentalRegExp::is_compiled(trusted_cast<IrRegExpData>(regexp_data), isolate));
                    (*this).num_matches = ExperimentalRegExp::exec_raw(
                        (*this).isolate,
                        RegExpCallOrigin::FromRuntime,
                        trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>((*this).regexp_data)
                            .deref(),
                        (*this).subject.deref(),
                        (*this).register_array,
                        (*this).register_array_size,
                        last_end_index,
                    );
                }
                RegExpDataType::IRREGEXP => {
                    let last_start_index = *last_match.add(0);
                    if last_start_index == last_end_index {
                        // Zero-length match. Advance by one code point.
                        last_end_index = Self::advance_zero_length(this, last_end_index);
                    }
                    if last_end_index as u32 > String::length((*this).subject.arrow().arrow().arrow()) {
                        (*this).num_matches = 0; // Signal failed match.
                        return ptr::null_mut();
                    }
                    (*this).num_matches = RegExpImpl::irregexp_exec_raw(
                        (*this).isolate,
                        trusted_cast::<IrRegExpData, RegExpData, _, _>((*this).regexp_data),
                        (*this).subject,
                        last_end_index,
                        (*this).register_array,
                        (*this).register_array_size,
                    );
                }
            }
            // Fall back to experimental engine if needed and possible.
            if (*this).num_matches == RegExp::INTERNAL_REGEXP_FALLBACK_TO_EXPERIMENTAL {
                (*this).num_matches = ExperimentalRegExp::oneshot_exec_raw(
                    (*this).isolate,
                    trusted_cast::<IrRegExpData, RegExpData, _, _>((*this).regexp_data),
                    (*this).subject,
                    (*this).register_array,
                    (*this).register_array_size,
                    last_end_index,
                );
            }
            if (*this).num_matches <= 0 {
                return ptr::null_mut();
            }
            // Number of matches can't exceed maximum matches.
            // This check is enough to prevent OOB accesses to register_array in the
            // else branch below, since current_match_index < num_matches in this
            // branch, it follows that current_match_index < max_matches(). And since
            // max_matches() = register_array_size / registers_per_match it follows
            // that current_match_index * registers_per_match < register_array_size.
            let _cmp = cmp_le_impl_i32((*this).num_matches, Self::max_matches(this));
            rt::check!(_cmp, v8_fatal, c"num_matches_ <= max_matches()");
            (*this).current_match_index = 0;
            (*this).register_array
        } else {
            (*this)
                .register_array
                .offset((*this).current_match_index.wrapping_mul((*this).registers_per_match) as isize)
        }
    }

    pub unsafe fn last_successful_match(this: *const Self) -> *mut i32 {
        let mut index = (*this).current_match_index.wrapping_mul((*this).registers_per_match);
        if (*this).num_matches == 0 {
            // After a failed match we shift back by one result.
            index = index.wrapping_sub((*this).registers_per_match);
        }
        (*this).register_array.offset(index as isize)
    }
}

/// The split cache is by far the largest of the regexp caches, so it is
/// allocated on first use rather than deserialized into every isolate. Enter is
/// the only place that has to materialize it: a lookup cannot hit before
/// something was entered, so it just misses.
pub unsafe fn ensure_regexp_split_cache(isolate: *mut Isolate) -> DirectHandle<FixedArray> {
    let mut cache = DirectHandle::from_handle(Factory::regexp_split_cache(Isolate::factory(isolate)));
    if cache.deref().base.base.ne(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array().base.base.base) {
        return cache;
    }
    cache = FactoryBase::<Factory>::new_fixed_array_with_zeroes::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ResultsCache::REGEXP_SPLIT_RESULTS_CACHE_SIZE as u32,
        AllocationType::Old,
    );
    Heap::set_regexp_split_cache_2(Isolate::heap_mut(isolate), cache.deref());
    cache
}

impl ResultsCache {
    /// Attempt to retrieve a cached result.  On failure, 0 is returned as a Smi.
    /// On success, the returned result is guaranteed to be a COW-array.
    pub unsafe fn lookup(
        heap: *mut Heap,
        key_string: Tagged<String>,
        key_pattern: TaggedObject,
        last_match_cache: *mut Tagged<FixedArray>,
        type_: ResultsCacheType,
    ) -> TaggedObject {
        if !V8_FLAGS.regexp_results_cache.to_value() {
            return TaggedObject::from_tagged_impl(Smi::zero().base);
        }
        if !is_internalized_string_heap_object(key_string.base) {
            return TaggedObject::from_tagged_impl(Smi::zero().base);
        }
        let cache: Tagged<FixedArray>;
        match type_ {
            ResultsCacheType::STRING_SPLIT_SUBSTRINGS => {
                rt::dcheck!(is_string(key_pattern));
                if !is_internalized_string(key_pattern) {
                    return TaggedObject::from_tagged_impl(Smi::zero().base);
                }
                cache = Heap::string_split_cache(heap);
            }
            ResultsCacheType::REGEXP_SPLIT_SUBSTRINGS => {
                rt::dcheck!(is_regexp_data_wrapper(key_pattern));
                cache = Heap::regexp_split_cache(heap);
                if cache.base.base.eq(ReadOnlyRoots::from_heap(heap).empty_fixed_array().base.base.base) {
                    return TaggedObject::from_tagged_impl(Smi::zero().base);
                }
            }
            ResultsCacheType::REGEXP_MULTIPLE_INDICES => {
                rt::dcheck!(is_regexp_data_wrapper(key_pattern));
                cache = Heap::regexp_multiple_cache(heap);
            }
        }
        let cache_size = Self::size_for_type(type_);
        let hash = Name::hash(key_string.arrow() as *const Name);
        let mut index = (hash as i32 & cache_size.wrapping_sub(1) & !(Self::ARRAY_ENTRIES_PER_CACHE_ENTRY - 1)) as u32;
        if <TaggedArrayBase<FixedArray, Object>>::get(
            cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            index + Self::STRING_OFFSET as u32,
        )
        .base
        .ne(key_string.base.base)
            || <TaggedArrayBase<FixedArray, Object>>::get(
                cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(Self::PATTERN_OFFSET as u32),
            )
            .base
            .ne(key_pattern.base)
        {
            index =
                ((index as i32).wrapping_add(Self::ARRAY_ENTRIES_PER_CACHE_ENTRY) & cache_size.wrapping_sub(1)) as u32;
            if <TaggedArrayBase<FixedArray, Object>>::get(
                cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index + Self::STRING_OFFSET as u32,
            )
            .base
            .ne(key_string.base.base)
                || <TaggedArrayBase<FixedArray, Object>>::get(
                    cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    index.wrapping_add(Self::PATTERN_OFFSET as u32),
                )
                .base
                .ne(key_pattern.base)
            {
                return TaggedObject::from_tagged_impl(Smi::zero().base);
            }
        }
        *last_match_cache = cast::<FixedArray, Object, _, _>(<TaggedArrayBase<FixedArray, Object>>::get(
            cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            index.wrapping_add(Self::LAST_MATCH_OFFSET as u32),
        ));
        <TaggedArrayBase<FixedArray, Object>>::get(
            cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            index.wrapping_add(Self::ARRAY_OFFSET as u32),
        )
    }

    /// Attempt to add value_array to the cache specified by type.  On success,
    /// value_array is turned into a COW-array.
    pub unsafe fn enter(
        isolate: *mut Isolate,
        key_string: DirectHandle<String>,
        key_pattern: DirectHandle<Object>,
        value_array: DirectHandle<FixedArray>,
        last_match_cache: DirectHandle<FixedArray>,
        type_: ResultsCacheType,
    ) {
        if !V8_FLAGS.regexp_results_cache.to_value() {
            return;
        }
        let factory = Isolate::factory(isolate);
        if !is_internalized_string_heap_object(key_string.deref().base) {
            return;
        }
        let cache: DirectHandle<FixedArray> = match type_ {
            ResultsCacheType::STRING_SPLIT_SUBSTRINGS => {
                rt::dcheck!(is_string(key_pattern.deref_object()));
                if !is_internalized_string(key_pattern.deref_object()) {
                    return;
                }
                DirectHandle::from_handle(Factory::string_split_cache(factory))
            }
            // DCHECK(is_regexp_data_wrapper(*key_pattern));
            // DCHECK(is_regexp_data_wrapper(*key_pattern));
            ResultsCacheType::REGEXP_SPLIT_SUBSTRINGS => ensure_regexp_split_cache(isolate),
            ResultsCacheType::REGEXP_MULTIPLE_INDICES => {
                DirectHandle::from_handle(Factory::regexp_multiple_cache(factory))
            }
        };
        let cache_size = Self::size_for_type(type_);
        let hash = Name::hash(key_string.arrow().arrow().arrow() as *const Name);
        let index = (hash as i32 & cache_size.wrapping_sub(1) & !(Self::ARRAY_ENTRIES_PER_CACHE_ENTRY - 1)) as u32;
        if <TaggedArrayBase<FixedArray, Object>>::get(
            cache.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            index + Self::STRING_OFFSET as u32,
        )
        .base
        .eq(Smi::zero().base)
        {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index + Self::STRING_OFFSET as u32,
                TaggedObject::from_tagged_impl(key_string.deref().base.base),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(Self::PATTERN_OFFSET as u32),
                key_pattern.deref_object(),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(Self::ARRAY_OFFSET as u32),
                TaggedObject::from_tagged_impl(value_array.deref().base.base),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(Self::LAST_MATCH_OFFSET as u32),
                TaggedObject::from_tagged_impl(last_match_cache.deref().base.base),
                DEFAULT_MODE,
            );
        } else {
            let index2 =
                ((index as i32).wrapping_add(Self::ARRAY_ENTRIES_PER_CACHE_ENTRY) & cache_size.wrapping_sub(1)) as u32;
            if <TaggedArrayBase<FixedArray, Object>>::get(
                cache.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index2 + Self::STRING_OFFSET as u32,
            )
            .base
            .eq(Smi::zero().base)
            {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index2 + Self::STRING_OFFSET as u32,
                    TaggedObject::from_tagged_impl(key_string.deref().base.base),
                    DEFAULT_MODE,
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::PATTERN_OFFSET as u32),
                    key_pattern.deref_object(),
                    DEFAULT_MODE,
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::ARRAY_OFFSET as u32),
                    TaggedObject::from_tagged_impl(value_array.deref().base.base),
                    DEFAULT_MODE,
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::LAST_MATCH_OFFSET as u32),
                    TaggedObject::from_tagged_impl(last_match_cache.deref().base.base),
                    DEFAULT_MODE,
                );
            } else {
                <TaggedArrayBase<FixedArray, Object>>::set(
                    cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index2 + Self::STRING_OFFSET as u32,
                    Smi::zero(),
                );
                <TaggedArrayBase<FixedArray, Object>>::set(
                    cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::PATTERN_OFFSET as u32),
                    Smi::zero(),
                );
                <TaggedArrayBase<FixedArray, Object>>::set(
                    cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::ARRAY_OFFSET as u32),
                    Smi::zero(),
                );
                <TaggedArrayBase<FixedArray, Object>>::set(
                    cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::LAST_MATCH_OFFSET as u32),
                    Smi::zero(),
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index + Self::STRING_OFFSET as u32,
                    TaggedObject::from_tagged_impl(key_string.deref().base.base),
                    DEFAULT_MODE,
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index.wrapping_add(Self::PATTERN_OFFSET as u32),
                    key_pattern.deref_object(),
                    DEFAULT_MODE,
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index.wrapping_add(Self::ARRAY_OFFSET as u32),
                    TaggedObject::from_tagged_impl(value_array.deref().base.base),
                    DEFAULT_MODE,
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index.wrapping_add(Self::LAST_MATCH_OFFSET as u32),
                    TaggedObject::from_tagged_impl(last_match_cache.deref().base.base),
                    DEFAULT_MODE,
                );
            }
        }
        // If the array is a reasonably short list of substrings, convert it into a
        // list of internalized strings.
        let value_array_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            value_array.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        if matches!(type_, ResultsCacheType::STRING_SPLIT_SUBSTRINGS) && value_array_len < 100 {
            for i in 0..value_array_len {
                let str_ = DirectHandle::with_object(
                    cast::<String, Object, _, Tagged<String>>(<TaggedArrayBase<FixedArray, Object>>::get(
                        value_array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    )),
                    isolate,
                );
                let internalized_str = Factory::internalize_string_direct_handle_string(factory, str_);
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    value_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    TaggedObject::from_tagged_impl(internalized_str.deref().base.base),
                    DEFAULT_MODE,
                );
            }
        }
        // Convert backing store to a copy-on-write array.
        HeapObject::set_map_no_write_barrier(
            value_array.arrow().arrow().arrow() as *mut HeapObject,
            isolate,
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map()),
        );
    }

    /// Enter, for generated code. {raw_pattern} is a JSRegExp, keyed on its
    /// RegExpData wrapper; {raw_value_array} a JSArray, cached by its elements.
    /// Does not allocate.
    pub unsafe fn enter_raw(
        isolate: *mut Isolate,
        raw_key_string: usize,
        raw_pattern: usize,
        raw_value_array: usize,
        raw_last_match_cache: usize,
    ) -> usize {
        // Entering may allocate the cache, and allocation is allowed in a fast C
        // call, so every argument has to be handlified before that can happen.
        let _scope = rt::scoped(HandleScope::new(isolate));
        let key_string = DirectHandle::with_object(
            cast::<String, Object, _, Tagged<String>>(TaggedObject::with_usize(raw_key_string)),
            isolate,
        );
        let pattern = DirectHandle::with_object(
            cast::<JSRegExp, Object, _, Tagged<JSRegExp>>(TaggedObject::with_usize(raw_pattern)),
            isolate,
        );
        let value_array = DirectHandle::with_object(
            cast::<JSArray, Object, _, Tagged<JSArray>>(TaggedObject::with_usize(raw_value_array)),
            isolate,
        );
        let last_match_cache = DirectHandle::with_object(
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(TaggedObject::with_usize(raw_last_match_cache)),
            isolate,
        );
        // The elements are cached as-is, so they must hold exactly the split parts.
        // to_js_array has already shrunk to fit, so no trimming is needed here.
        let elements = DirectHandle::with_object(
            cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(JSObject::elements(
                value_array.arrow().arrow().arrow() as *const JSObject,
            )),
            isolate,
        );
        // DCHECK_EQ(elements->length().value(), Smi::to_int(value_array->length()));
        Self::enter(
            isolate,
            key_string,
            DirectHandle::<Object>::from_direct_handle_regexp_data_wrapper(direct_handle_tagged::<
                RegExpDataWrapper,
                Tagged<RegExpDataWrapper>,
            >(
                RegExpData::wrapper(
                    JSRegExp::data(pattern.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)).arrow(),
                ),
                isolate,
            )),
            elements,
            last_match_cache,
            ResultsCacheType::REGEXP_SPLIT_SUBSTRINGS,
        );
        ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base.ptr()
    }

    pub unsafe fn clear(cache: Tagged<FixedArray>) {
        let mut i: i32 = 0;
        let length =
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(cache.arrow() as *const FixedArrayBase)) as i32;
        while i < length {
            <TaggedArrayBase<FixedArray, Object>>::set(
                cache.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                Smi::zero(),
            );
            i += 1;
        }
    }
}

impl ResultsCacheMatchGlobalAtom {
    pub unsafe fn try_insert(
        isolate: *mut Isolate,
        subject: Tagged<String>,
        pattern: Tagged<String>,
        number_of_matches: u32,
        last_match_index: i32,
    ) {
        rt::dcheck!(Smi::is_valid_u32(number_of_matches));
        // DCHECK(Smi::is_valid(last_match_index));
        if !is_sliced_string_heap_object(subject.base) {
            return;
        }
        let cache = Heap::regexp_match_global_atom_cache(Isolate::heap_mut(isolate));
        // DCHECK_EQ(cache->ulength().value(), SIZE);
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            cache.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::SUBJECT_INDEX as u32,
            TaggedObject::from_tagged_impl(subject.base.base),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            cache.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::PATTERN_INDEX as u32,
            TaggedObject::from_tagged_impl(pattern.base.base),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set(
            cache.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::NUMBER_OF_MATCHES_INDEX as u32,
            Smi::from_uint(number_of_matches),
        );
        <TaggedArrayBase<FixedArray, Object>>::set(
            cache.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::LAST_MATCH_INDEX_INDEX as u32,
            Smi::from_int(last_match_index),
        );
    }

    pub unsafe fn try_get(
        isolate: *mut Isolate,
        subject: Tagged<String>,
        pattern: Tagged<String>,
        number_of_matches_out: *mut u32,
        last_match_index_out: *mut i32,
    ) -> bool {
        let cache = Heap::regexp_match_global_atom_cache(Isolate::heap_mut(isolate));
        // DCHECK_EQ(cache->ulength().value(), SIZE);
        if !is_sliced_string_heap_object(subject.base) {
            return false;
        }
        if pattern.base.base.ne(<TaggedArrayBase<FixedArray, Object>>::get(
            cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            Self::PATTERN_INDEX as u32,
        )
        .base)
        {
            return false;
        }
        // Here we are looking for a subject slice that 1. starts at the same point
        // and 2. is of equal length or longer than the cached subject slice.
        let sliced_subject = cast::<SlicedString, String, _, Tagged<SlicedString>>(subject);
        let cached_subject_object = <TaggedArrayBase<FixedArray, Object>>::get(
            cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            Self::SUBJECT_INDEX as u32,
        );
        if !is::<
            Object,
            _,
            CastTraitsImpl<SlicedString>,
            CastTraitsSlicedString,
            (),
            false,
            (),
            CastTraitsSlicedString,
            (),
            _,
            _,
            _,
            _,
            _,
        >(cached_subject_object)
        {
            // Note while we insert only sliced strings, they may be converted into
            // other kinds, e.g. during GC or internalization.
            Self::clear(Isolate::heap_mut(isolate));
            return false;
        }
        let cached_subject = cast::<SlicedString, Object, _, Tagged<SlicedString>>(cached_subject_object);
        if SlicedString::parent(cached_subject.arrow())
            .base
            .base
            .ne(SlicedString::parent(sliced_subject.arrow()).base.base)
        {
            return false;
        }
        if SlicedString::offset(cached_subject.arrow()) != SlicedString::offset(sliced_subject.arrow()) {
            return false;
        }
        if String::length(cached_subject.arrow() as *const String)
            > String::length(sliced_subject.arrow() as *const String)
        {
            return false;
        }
        *number_of_matches_out = Smi::to_uint(<TaggedArrayBase<FixedArray, Object>>::get(
            cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            Self::NUMBER_OF_MATCHES_INDEX as u32,
        ));
        *last_match_index_out = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            Self::LAST_MATCH_INDEX_INDEX as u32,
        ));
        true
    }

    pub unsafe fn clear(heap: *mut Heap) {
        relaxed_memset_tagged_compressed_object_slot(
            TaggedArrayBase::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                Heap::regexp_match_global_atom_cache(heap).arrow() as *const TaggedArrayBase<FixedArray, Object>,
            )
            .base,
            TaggedUnion::from_tagged_smi(Smi::zero()),
            Self::SIZE as usize,
        );
    }
}

// clang-format on

pub unsafe fn print_flags(os: *mut ostream, flags: Flags<i32, i32, i32>) -> *mut ostream {
    if bitand_4(flags, flag::HAS_INDICES).to_mask_type() != 0 {
        print_i8(os, b'd' as i8);
    }
    if bitand_4(flags, flag::GLOBAL).to_mask_type() != 0 {
        print_i8(os, b'g' as i8);
    }
    if bitand_4(flags, flag::IGNORE_CASE).to_mask_type() != 0 {
        print_i8(os, b'i' as i8);
    }
    if bitand_4(flags, flag::LINEAR).to_mask_type() != 0 {
        print_i8(os, b'l' as i8);
    }
    if bitand_4(flags, flag::MULTILINE).to_mask_type() != 0 {
        print_i8(os, b'm' as i8);
    }
    if bitand_4(flags, flag::DOT_ALL).to_mask_type() != 0 {
        print_i8(os, b's' as i8);
    }
    if bitand_4(flags, flag::UNICODE).to_mask_type() != 0 {
        print_i8(os, b'u' as i8);
    }
    if bitand_4(flags, flag::UNICODE_SETS).to_mask_type() != 0 {
        print_i8(os, b'v' as i8);
    }
    if bitand_4(flags, flag::STICKY).to_mask_type() != 0 {
        print_i8(os, b'y' as i8);
    }
    os
}
