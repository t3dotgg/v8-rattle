// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp.cc, src/regexp/regexp.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::KB;
use crate::include::v8_maybe::NULL_MAYBE;
use crate::lib::algorithm::sort_with_comp_ptr;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::ostream::{ostream, print_i8};
use crate::lib::string_view::string_view;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::{check_eq, check_le, fatal_no_security_impact};
use crate::src::base::macros::{Use, use_};
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::base::vector::Vector;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType, STACK_SPACE_REQUIRED_FOR_COMPILATION};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::isolate::{Isolate, StackLimitCheck, assign_return_on_exception, throw_new_error};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::{CastTraitsImpl, cast, is, sbx_cast, sbx_cast_direct_handle, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TrustedFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::{
    CastTraitsSlicedString, is_internalized_string, is_internalized_string_heap_object, is_sliced_string_heap_object,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, IrRegExpDataBits, JSRegExp, JSRegExpFlag, RegExpData, RegExpDataType,
};
use crate::src::objects::objects::{
    CastTraitsAtomRegExpData, CastTraitsCode, CastTraitsIrRegExpData, CastTraitsTrustedByteArray, Object,
    WriteBarrierMode,
};
use crate::src::objects::oddball::Null;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::slots::relaxed_memset_tagged_compressed_object_slot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    FlatContent, InternalizedString, SeqOneByteString, SeqTwoByteString, SlicedString, String,
};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::regexp::experimental::experimental::ExperimentalRegExp;
use crate::src::regexp::regexp_ast::{Capture, Tree};
use crate::src::regexp::regexp_bytecode_generator::BytecodeGenerator;
use crate::src::regexp::regexp_code_generator::CodeGenerator;
use crate::src::regexp::regexp_compiler::{
    Compiler, MAX_LOOKAHEAD_FOR_BOYER_MOORE, PATTERN_TOO_SHORT_FOR_BOYER_MOORE, analyze_regexp,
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
use crate::src::sandbox::check::{sbxcheck_eq, sbxcheck_le};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::unicode;
use crate::src::strings::string_search::{StringSearch, find_first_character_u16_u8};
use crate::src::strings::unicode::Utf16;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};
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
    pub tree: Ptr<Tree>,
    /// The compiled Node graph as produced by Tree::to_node methods.
    pub node: Ptr<Node>,
    /// Either the generated code as produced by the compiler or a trampoline
    /// to the interpreter.
    pub code: DirectHandle<Object, Handle<Object>>,
    /// True, iff the pattern is a 'simple' atom with zero captures. In other
    /// words, the pattern consists of a string with no metacharacters and special
    /// regexp features, and can be implemented as a standard string search.
    pub simple: bool,
    /// True, iff the pattern is anchored at the start of the string with '^'.
    pub contains_anchor: bool,
    /// Only set if the pattern contains named captures.
    /// Note: the lifetime equals that of the parse/compile zone.
    pub named_captures: Ptr<ZoneVector<Ptr<Capture>>>,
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
            tree: Ptr::null(),
            node: Ptr::null(),
            code: DirectHandle::new(),
            simple: true,
            contains_anchor: false,
            named_captures: Ptr::null(),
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
    pub unsafe fn atom_exec_raw_plain(p0: *mut Isolate, p1: usize, p2: usize, p3: i32, p4: *mut i32, p5: i32) -> isize {
        Self::atom_exec_raw(Ptr::new(p0), p1, p2, p3, Ptr::new(p4), p5)
    }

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
    pub register_array: Ptr<i32>,
    pub register_array_size: i32,
    pub regexp_data: DirectHandle<RegExpData>,
    pub subject: DirectHandle<String>,
    pub isolate: Ptr<Isolate>,
}

impl GlobalExecRunner {
    #[inline]
    pub unsafe fn destroy(&self) { self.result_vector_scope.destroy(); }

    #[inline]
    pub unsafe fn has_exception(&self) -> bool { self.num_matches < 0 }

    #[inline]
    // DCHECK_NE(register_array_size, 0);
    pub unsafe fn max_matches(&self) -> i32 { rt::div(self.register_array_size, self.registers_per_match) }
}

impl rt::Destroy for GlobalExecRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalExecRunner) { GlobalExecRunner::destroy(&*this) }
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

    pub unsafe fn enter_raw_plain(p0: *mut Isolate, p1: usize, p2: usize, p3: usize, p4: usize) -> usize {
        Self::enter_raw(Ptr::new(p0), p1, p2, p3, p4)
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
        zone: Ptr<Zone>,
        stack_limit: usize,
        input: Ptr<CharT>,
        input_length: i32,
        flags: Flags<i32, i32, i32>,
        regexp_error_out: Ptr<Error>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> bool
    where
        ParserImpl<CharT, { ParseMode::VerifySyntax as i32 }>: ReadNext + ReadNext_2,
    {
        let mut data = CompileData::new();
        let pattern_is_valid =
            Parser::verify_regexp_syntax(zone, stack_limit, input, input_length, flags, data.p(), no_gc);
        *regexp_error_out.m() = data.error;
        pattern_is_valid
    }

    pub unsafe fn throw_regexp_exception_flags(
        isolate: Ptr<Isolate>,
        flags: Flags<i32, i32, i32>,
        original_source: DirectHandle<String>,
        error: Error,
    ) -> MaybeDirectHandle<Object> {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() && error_is_stack_overflow(error) {
            fatal_no_security_impact(c"Aborting on stack overflow".p(), rt::va!());
        }
        let error_text = <DirectHandle<String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(error_string(error), AllocationType::Young),
        );
        let flag_string = JSRegExp::string_from_flags(isolate, JSRegExp::as_js_regexp_flags(flags));
        throw_new_error!(
            isolate,
            new_syntax_error_with_3_args(MessageTemplate::MalformedRegExp, original_source, flag_string, error_text)
        );
    }

    pub unsafe fn throw_regexp_exception(isolate: Ptr<Isolate>, re_data: DirectHandle<RegExpData>, error_text: Error) {
        use_!(Use::new(Ptr::to(&mut Self::throw_regexp_exception_flags(
            isolate,
            JSRegExp::as_regexp_flags(re_data.flags()),
            direct_handle_tagged(re_data.original_source(), isolate),
            error_text
        ))));
    }

    pub unsafe fn is_unmodified_regexp(isolate: Ptr<Isolate>, regexp: DirectHandle<JSRegExp>) -> bool {
        Utils::is_unmodified_regexp(isolate, DirectHandle::from_direct_handle_js_regexp(regexp))
    }
}

/// Identifies the sort of regexps where the regexp engine is faster
/// than the code used for atom matches.
pub unsafe fn has_few_different_characters(pattern: DirectHandle<String>) -> bool {
    let length = MAX_LOOKAHEAD_FOR_BOYER_MOORE.min(pattern.length());
    if length <= PATTERN_TOO_SHORT_FOR_BOYER_MOORE {
        return false;
    }
    let mod_: i32 = 128;
    rt::local!(character_found, [bool; 128]);
    let mut different: u32 = 0;
    rt::memset_inline(character_found[0].p().cast::<rt::c_void>(), 0i32, rt::len(character_found));
    for i in 0..length {
        let ch = pattern.get(i) as i32 & (mod_ - 1);
        if !*character_found.cast::<bool>().offset(ch as isize) {
            *character_found.cast::<bool>().offset(ch as isize).m() = true;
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
pub unsafe fn count_additional_escape_chars_u8(source: DirectHandle<String>, needs_escapes_out: Ptr<bool>) -> u32 {
    let no_gc = DisallowGarbageCollection::new();
    let mut escapes: u32 = 0;
    // The maximum growth-factor is 5 (for \u2028 and \u2029). Make sure that we
    // won't overflow |escapes| given the current constraints on string length.
    let mut needs_escapes = false;
    let mut in_character_class = false;
    let src = source.get_char_vector(no_gc.p());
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
    *needs_escapes_out.m() = needs_escapes;
    escapes
}

pub unsafe fn count_additional_escape_chars_u16(source: DirectHandle<String>, needs_escapes_out: Ptr<bool>) -> u32 {
    let no_gc = DisallowGarbageCollection::new();
    let mut escapes: u32 = 0;
    // The maximum growth-factor is 5 (for \u2028 and \u2029). Make sure that we
    // won't overflow |escapes| given the current constraints on string length.
    let mut needs_escapes = false;
    let mut in_character_class = false;
    let src = source.get_char_vector_u16(no_gc.p());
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
    *needs_escapes_out.m() = needs_escapes;
    escapes
}

pub unsafe fn write_string_to_char_vector_u8(v: Vector<u8>, d: Ptr<u32>, string: Ptr<i8>) {
    let mut s: i32 = 0;
    while *string.offset(s as isize) != 0 {
        *v.index({
            let v_2 = *d;
            *d.m() = v_2.wrapping_add(1);
            v_2
        } as usize)
            .m() = *string.offset(s as isize) as u8;
        s = s.wrapping_add(1);
    }
}

pub unsafe fn write_string_to_char_vector_u16(v: Vector<u16>, d: Ptr<u32>, string: Ptr<i8>) {
    let mut s: i32 = 0;
    while *string.offset(s as isize) != 0 {
        *v.index({
            let v_2 = *d;
            *d.m() = v_2.wrapping_add(1);
            v_2
        } as usize)
            .m() = *string.offset(s as isize) as u16;
        s = s.wrapping_add(1);
    }
}

pub unsafe fn write_escaped_regexp_source_u8(
    source: DirectHandle<String>,
    result: DirectHandle<SeqOneByteString>,
) -> DirectHandle<SeqOneByteString> {
    let no_gc = DisallowGarbageCollection::new();
    let src = source.get_char_vector(no_gc.p());
    let dst = Vector::with_data(result.get_chars(no_gc), result.length() as usize);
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
                } as usize)
                    .m() = *src.index(s as usize);
                s = s.wrapping_add(1);
            }
            if s as usize == src.size() {
                break;
            }
        } else if c == b'/' && !in_character_class {
            // Not escaped forward-slash needs escape.
            let v = d;
            d = v.wrapping_add(1);
            *dst.index(v as usize).m() = 92;
        } else if c == b'[' {
            in_character_class = true;
        } else if c == b']' {
            in_character_class = false;
        } else if c == b'\n' {
            write_string_to_char_vector_u8(dst, d.p(), c"\\n".p());
            s = s.wrapping_add(1);
            continue;
        } else if c == 13 {
            write_string_to_char_vector_u8(dst, d.p(), c"\\r".p());
            s = s.wrapping_add(1);
            continue;
        } else if c as i32 == 0x2028 {
            write_string_to_char_vector_u8(dst, d.p(), c"\\u2028".p());
            s = s.wrapping_add(1);
            continue;
        } else if c as i32 == 0x2029 {
            write_string_to_char_vector_u8(dst, d.p(), c"\\u2029".p());
            s = s.wrapping_add(1);
            continue;
            // DCHECK(!is_line_terminator(c));
        }
        *dst.index({
            let v = d;
            d = v.wrapping_add(1);
            v
        } as usize)
            .m() = *src.index(s as usize);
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
    let src = source.get_char_vector_u16(no_gc.p());
    let dst = Vector::with_data(result.get_chars(no_gc), result.length() as usize);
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
                } as usize)
                    .m() = *src.index(s as usize);
                s = s.wrapping_add(1);
            }
            if s as usize == src.size() {
                break;
            }
        } else if c == b'/' as u16 && !in_character_class {
            // Not escaped forward-slash needs escape.
            let v = d;
            d = v.wrapping_add(1);
            *dst.index(v as usize).m() = 92;
        } else if c == b'[' as u16 {
            in_character_class = true;
        } else if c == b']' as u16 {
            in_character_class = false;
        } else if c == b'\n' as u16 {
            write_string_to_char_vector_u16(dst, d.p(), c"\\n".p());
            s = s.wrapping_add(1);
            continue;
        } else if c == 13 {
            write_string_to_char_vector_u16(dst, d.p(), c"\\r".p());
            s = s.wrapping_add(1);
            continue;
        } else if c == 0x2028 {
            write_string_to_char_vector_u16(dst, d.p(), c"\\u2028".p());
            s = s.wrapping_add(1);
            continue;
        } else if c == 0x2029 {
            write_string_to_char_vector_u16(dst, d.p(), c"\\u2029".p());
            s = s.wrapping_add(1);
            continue;
            // DCHECK(!is_line_terminator(c));
        }
        *dst.index({
            let v = d;
            d = v.wrapping_add(1);
            v
        } as usize)
            .m() = *src.index(s as usize);
        s = s.wrapping_add(1);
    }
    // DCHECK_EQ(result->length(), d);
    // DCHECK(!in_character_class);
    result
}

pub unsafe fn escape_regexp_source(isolate: Ptr<Isolate>, source: DirectHandle<String>) -> MaybeDirectHandle<String> {
    // DCHECK(source->is_flat());
    if source.length() == 0 {
        return MaybeDirectHandle::from_handle::<InternalizedString, _>(isolate.factory().query_colon_string());
    }
    let one_byte = String::is_one_byte_representation_underneath(source.deref());
    let mut needs_escapes = false;
    let additional_escape_chars: u32 = if one_byte {
        count_additional_escape_chars_u8(source, needs_escapes.p())
    } else {
        count_additional_escape_chars_u16(source, needs_escapes.p())
    };
    if !needs_escapes {
        return MaybeDirectHandle::from_direct_handle(source);
    }
    let original_length = source.length();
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
        let mut result = <DirectHandle<SeqOneByteString>>::new();
        if !isolate
            .factory()
            .new_raw_one_byte_string(length, AllocationType::Young, AllocationHint::new())
            .to_direct_handle_direct_handle_ptr(result.p())
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::<String>::from_direct_handle_seq_one_byte_string(write_escaped_regexp_source_u8(
            source, result,
        ))
    } else {
        let mut result = <DirectHandle<SeqTwoByteString>>::new();
        if !isolate
            .factory()
            .new_raw_two_byte_string(length, AllocationType::Young, AllocationHint::new())
            .to_direct_handle_direct_handle_ptr(result.p())
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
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
        isolate: Ptr<Isolate>,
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
        rt::object!(zone = Zone::construct(isolate.allocator(), c"Compile".p()));
        let mut compilation_cache: Ptr<CompilationCache> = Ptr::null();
        if is_compilation_cache_enabled {
            compilation_cache = isolate.compilation_cache();
            let maybe_cached = compilation_cache.lookup_regexp(original_source, JSRegExp::as_js_regexp_flags(flags));
            let mut cached = <DirectHandle<RegExpData>>::new();
            if maybe_cached.to_handle(cached.p()) {
                re.set_data(cached.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                return MaybeDirectHandle::<Object>::from_direct_handle_js_regexp(re);
            }
        }
        rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
        let mut parse_result = CompileData::new();
        rt::dcheck!(!isolate.has_exception());
        if !Parser::parse_regexp_from_heap_string(isolate, zone, original_source, flags, parse_result.p()) {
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
        let mut escaped_source = <DirectHandle<String>>::new();
        assign_return_on_exception!(escaped_source.p(), escape_regexp_source(isolate, original_source));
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
        } else if parse_result.tree.dyn_is_atom() && !is_sticky(flags) && parse_result.capture_count == 0 {
            let atom = parse_result.tree.dyn_as_atom();
            // The pattern source might (?) contain escape sequences, but they're
            // resolved in atom_string.
            let atom_pattern = atom.data();
            let mut atom_string = <DirectHandle<String>>::new();
            if !isolate
                .factory()
                .new_string_from_two_byte(atom_pattern, AllocationType::Young)
                .to_direct_handle_direct_handle_ptr(atom_string.p())
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if !is_ignore_case(flags) && !has_few_different_characters(atom_string) {
                RegExpImpl::atom_compile(isolate, re, original_source, escaped_source, flags, atom_string);
                has_been_compiled = true;
            }
        }
        if !has_been_compiled {
            let can_be_zero_length = parse_result.tree.min_match() == 0;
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
                bit_field.to_value(),
                parse_result.named_captures,
            );
        }
        // Compilation succeeded so the data is set on the regexp
        // and we can store it in the cache.
        let data = <DirectHandle<RegExpData>>::with_object(re.data(IsolateForSandbox::from_isolate(isolate)), isolate);
        if is_compilation_cache_enabled {
            compilation_cache.put_regexp(original_source, JSRegExp::as_js_regexp_flags(flags), data);
        }
        MaybeDirectHandle::<Object>::from_direct_handle_js_regexp(re)
    }

    /// Ensures that a regexp is fully compiled and ready to be executed on a
    /// subject string.  Returns true on success. Throw and return false on
    /// failure.
    pub unsafe fn ensure_fully_compiled(
        isolate: Ptr<Isolate>,
        re_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String>,
    ) -> bool {
        match re_data.type_tag() {
            RegExpDataType::ATOM => true,
            RegExpDataType::IRREGEXP => {
                if RegExpImpl::irregexp_prepare(
                    isolate,
                    trusted_cast::<IrRegExpData, RegExpData, _, _>(re_data),
                    subject,
                ) == -1
                {
                    rt::dcheck!(isolate.has_exception());
                    return false;
                }
                true
            }
            RegExpDataType::EXPERIMENTAL => {
                if !ExperimentalRegExp::is_compiled(trusted_cast::<IrRegExpData, RegExpData, _, _>(re_data), isolate)
                    && !ExperimentalRegExp::compile(isolate, trusted_cast::<IrRegExpData, RegExpData, _, _>(re_data))
                {
                    rt::dcheck!(isolate.has_exception());
                    return false;
                }
                true
            }
        }
    }

    pub unsafe fn experimental_oneshot_exec(
        isolate: Ptr<Isolate>,
        regexp_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String>,
        index: i32,
        result_offsets_vector: Ptr<i32>,
        result_offsets_vector_length: u32,
    ) -> optional_2<i32> {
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
        isolate: Ptr<Isolate>,
        regexp_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String>,
        index: i32,
        result_offsets_vector: Ptr<i32>,
        result_offsets_vector_length: u32,
    ) -> optional_2<i32> {
        match regexp_data.type_tag() {
            RegExpDataType::ATOM => {
                let atom_data =
                    trusted_cast::<AtomRegExpData, RegExpData, _, DirectHandle<AtomRegExpData>>(regexp_data);
                let mut irregexp_data = <DirectHandle<IrRegExpData>>::new();
                if RegExpImpl::atom_tier_up(isolate, atom_data, subject).to_handle(irregexp_data.p()) {
                    return RegExpImpl::irregexp_exec(
                        isolate,
                        irregexp_data,
                        subject,
                        index,
                        result_offsets_vector,
                        result_offsets_vector_length,
                    );
                }
                optional_2::from_value(RegExpImpl::atom_exec(
                    isolate,
                    atom_data,
                    subject,
                    index,
                    result_offsets_vector,
                    result_offsets_vector_length as i32,
                ))
            }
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
        isolate: Ptr<Isolate>,
        regexp: DirectHandle<JSRegExp>,
        subject: DirectHandle<String>,
        index: i32,
        last_match_info: DirectHandle<RegExpMatchInfo>,
    ) -> MaybeDirectHandle<Object> {
        rt::object!(stack_scope = StackScope::construct(isolate));
        let data =
            <DirectHandle<RegExpData>>::with_object(regexp.data(IsolateForSandbox::from_isolate(isolate)), isolate);
        let capture_count = data.capture_count();
        let result_offsets_vector_length = JSRegExp::registers_for_capture_count(capture_count);
        rt::object!(
            result_vector_scope = ResultVectorScope::construct_with_size(isolate, result_offsets_vector_length)
        );
        let result = Self::exec_(
            isolate,
            data,
            subject,
            index,
            result_vector_scope.value(),
            result_offsets_vector_length as u32,
        );
        // DCHECK_EQ(!result, isolate->has_exception());
        if !result.to_bool() {
            return MaybeDirectHandle::new();
        }
        if *result.value_mut() == 0 {
            return MaybeDirectHandle::from_handle::<Null, _>(isolate.factory().null_value());
        }
        // DCHECK_EQ(result.value(), 1);
        MaybeDirectHandle::<Object>::from_direct_handle_regexp_match_info(Self::set_last_match_info(
            isolate,
            last_match_info,
            subject,
            capture_count,
            result_vector_scope.value(),
        ))
    }

    pub unsafe fn atom_exec_raw(
        isolate: Ptr<Isolate>,
        data_address: usize,
        subject_address: usize,
        index: i32,
        result_offsets_vector: Ptr<i32>,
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
        // Nothing can be compiled in here, so let the caller go to the runtime.
        let ticks = data.ticks_until_tier_up();
        if ticks == 0 {
            return Self::INTERNAL_REGEXP_RETRY as isize;
        }
        let pattern = data.pattern();
        let flags = JSRegExp::as_regexp_flags(data.flags());
        rt::local!(FlatContent, mut pattern_content = pattern.get_flat_content(no_gc.p()));
        rt::local!(FlatContent, mut subject_content = subject.get_flat_content(no_gc.p()));
        let matches = RegExpImpl::atom_exec_raw_flat_content(
            isolate,
            pattern_content.p(),
            subject_content.p(),
            index,
            flags,
            result_offsets_vector,
            result_offsets_vector_length,
            no_gc.p(),
        );
        if ticks > 0 {
            // If all of the vector is used, the search ended at the last match.
            rt::dcheck!(result_offsets_vector_length > 0);
            let offsets = matches.wrapping_mul(JSRegExp::ATOM_REGISTER_COUNT);
            let end = if offsets == result_offsets_vector_length {
                *result_offsets_vector.offset(offsets.wrapping_sub(1) as isize) as u32
            } else {
                subject_content.length()
            } as i32;
            let used: i32 = 1i32
                .wrapping_add(matches)
                .wrapping_add(end.wrapping_sub(index) / AtomRegExpData::SUBJECT_LENGTH_PER_TIER_UP_TICK);
            data.set_ticks_until_tier_up(ticks.wrapping_sub(used).max(0));
        }
        matches as isize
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
    pub unsafe fn call(self, lhs: Ptr<Capture>, rhs: Ptr<Capture>) -> bool { lhs.index() < rhs.index() }
}

impl RegExp {
    pub unsafe fn create_capture_name_map(
        isolate: Ptr<Isolate>,
        named_captures: Ptr<ZoneVector<Ptr<Capture>>>,
    ) -> DirectHandle<TrustedFixedArray> {
        if named_captures.is_null() {
            return DirectHandle::new();
        }
        // DCHECK(!named_captures->empty());
        // Named captures are sorted by name (because the set is used to ensure
        // name uniqueness). But the capture name map must to be sorted by index.

        sort_with_comp_ptr(named_captures.begin_mut(), named_captures.end_mut(), CaptureIndexLess { _empty: 0 });
        let len = (named_captures.size() as i32).wrapping_mul(2);
        let array = <DirectHandle<TrustedFixedArray>>::from_handle(
            isolate.factory().new_trusted_fixed_array(len as u32, AllocationType::Trusted),
        );
        let mut i: i32 = 0;
        for at_1 in rt::each(named_captures.begin_mut(), named_captures.end_mut()) {
            let capture = *at_1;
            let capture_name = Vector::with_data(capture.name().data(), capture.name().size());
            // CSA code in ConstructNewResultFromMatchInfo requires these strings to be
            // internalized so they can be used as property names in the 'exec' results.
            let name = <DirectHandle<String>>::from_handle_internalized_string(
                FactoryBase::<Factory>::internalize_string_u16(&*isolate.factory(), capture_name),
            );
            array.set_value(
                i.wrapping_mul(2) as u32,
                TaggedObject::from_tagged_impl(name.deref().base.base),
                DEFAULT_MODE,
            );
            array.set(i.wrapping_mul(2).wrapping_add(1) as u32, Smi::from_int(capture.index()));
            i = i.wrapping_add(1);
        }
        rt::dcheck!(i.wrapping_mul(2) == len);
        array
    }

    /// Set last match info.  If match is nullptr, then setting captures is
    /// omitted.
    pub unsafe fn set_last_match_info(
        isolate: Ptr<Isolate>,
        last_match_info: DirectHandle<RegExpMatchInfo>,
        subject: DirectHandle<String>,
        capture_count: i32,
        match_: Ptr<i32>,
    ) -> DirectHandle<RegExpMatchInfo> {
        let result = RegExpMatchInfo::reserve_captures(isolate, last_match_info, capture_count);
        if result.deref().base.base.ne(last_match_info.deref().base.base) {
            if last_match_info.deref().base.base.eq(isolate.regexp_last_match_info().deref().base.base) {
                // This inner condition is only needed for special situations like the
                // regexp fuzzer, where we pass our own custom RegExpMatchInfo to
                // regexp::RegExpImpl::exec; there actually want to bypass the Isolate's
                // match info and execute the regexp without side effects.
                isolate.native_context().set_regexp_last_match_info(result.deref());
            }
        }
        let capture_register_count = JSRegExp::registers_for_capture_count(capture_count);
        if !match_.is_null() {
            let mut i: i32 = 0;
            while i < capture_register_count {
                result.set_capture(i, *match_.offset(i as isize));
                result.set_capture(i + 1, *match_.offset((i + 1) as isize));
                i = i.wrapping_add(2);
            }
        }
        result.set_last_subject(subject.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // Undefined stands for the last subject.
        result.set_last_input(
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        result
    }

    pub unsafe fn dot_print_for_testing(label: Ptr<i8>, node: Ptr<Node>) {}

    pub unsafe fn compile_for_testing(
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        data: Ptr<CompileData>,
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

/// {search} takes an index into {subject} and returns the index of the next
/// match, or -1.
#[inline(always)]
pub unsafe fn atom_exec_raw_loop(
    subject: Vector<u8>,
    pattern_length: i32,
    mut index: i32,
    flags: Flags<i32, i32, i32>,
    output: Ptr<i32>,
    output_size: i32,
    search: impl Fn(i32) -> i32 + Copy,
) -> i32 {
    let subject_length = subject.length();
    // DCHECK_GT(pattern_length, 0);
    let max_index = subject_length.wrapping_sub(pattern_length);
    let mut i: i32 = 0;
    while i < output_size {
        if index > max_index {
            // Return number of matches.
            return i / JSRegExp::ATOM_REGISTER_COUNT;
        }
        index = search(index);
        if index == -1 {
            // Return number of matches.
            return i / JSRegExp::ATOM_REGISTER_COUNT;
        } else {
            *output.offset(i as isize).m() = index; // match start
            index = index.wrapping_add(pattern_length);
            *output.offset((i + 1) as isize).m() = index; // match end
        }
        i = i.wrapping_add(JSRegExp::ATOM_REGISTER_COUNT);
    }
    output_size / JSRegExp::ATOM_REGISTER_COUNT
}

#[inline(always)]
pub unsafe fn atom_exec_raw_loop_u16(
    subject: Vector<u16>,
    pattern_length: i32,
    mut index: i32,
    flags: Flags<i32, i32, i32>,
    output: Ptr<i32>,
    output_size: i32,
    search: impl Fn(i32) -> i32 + Copy,
) -> i32 {
    let subject_length = subject.length();
    // DCHECK_GT(pattern_length, 0);
    let max_index = subject_length.wrapping_sub(pattern_length);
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
        index = search(index);
        if index == -1 {
            // Return number of matches.
            return i / JSRegExp::ATOM_REGISTER_COUNT;
        } else {
            *output.offset(i as isize).m() = index; // match start
            index = index.wrapping_add(pattern_length);
            *output.offset((i + 1) as isize).m() = index; // match end
        }
        i = i.wrapping_add(JSRegExp::ATOM_REGISTER_COUNT);
    }
    output_size / JSRegExp::ATOM_REGISTER_COUNT
}

impl AtomExecRawLoop for Vector<u8> {
    #[inline(always)]
    unsafe fn atom_exec_raw_loop(
        subject: Self,
        pattern_length: i32,
        index: i32,
        flags: Flags<i32, i32, i32>,
        output: Ptr<i32>,
        output_size: i32,
        search: impl Fn(i32) -> i32 + Copy,
    ) -> i32 {
        atom_exec_raw_loop(subject, pattern_length, index, flags, output, output_size, search)
    }
}

impl AtomExecRawLoop for Vector<u16> {
    #[inline(always)]
    unsafe fn atom_exec_raw_loop(
        subject: Self,
        pattern_length: i32,
        index: i32,
        flags: Flags<i32, i32, i32>,
        output: Ptr<i32>,
        output_size: i32,
        search: impl Fn(i32) -> i32 + Copy,
    ) -> i32 {
        atom_exec_raw_loop_u16(subject, pattern_length, index, flags, output, output_size, search)
    }
}

pub trait AtomExecRawLoop: Sized {
    unsafe fn atom_exec_raw_loop(
        subject: Self,
        pattern_length: i32,
        index: i32,
        flags: Flags<i32, i32, i32>,
        output: Ptr<i32>,
        output_size: i32,
        search: impl Fn(i32) -> i32 + Copy,
    ) -> i32;
}

#[inline(always)]
pub unsafe fn atom_exec_raw_impl<SChar: Copy, PChar: Copy>(
    isolate: Ptr<Isolate>,
    subject: Vector<SChar>,
    pattern: Vector<PChar>,
    index: i32,
    flags: Flags<i32, i32, i32>,
    output: Ptr<i32>,
    output_size: i32,
    no_gc: DisallowGarbageCollection,
) -> i32
where
    Vector<SChar>: AtomExecRawLoop + AtomExecRawLoop,
    Vector<PChar>: FindFirstCharacter<SChar>,
    StringSearch<PChar, SChar>: New<PChar>,
{
    let pattern_length = pattern.length();
    if pattern_length == 1 {
        // This is so common, and mostly so short, that choosing and calling a
        // search strategy would take longer than the search.
        return <Vector<SChar> as AtomExecRawLoop>::atom_exec_raw_loop(
            subject,
            pattern_length,
            index,
            flags,
            output,
            output_size,
            move |start: i32| {
                <Vector<PChar> as FindFirstCharacter<SChar>>::find_first_character(pattern, subject, start)
            },
        );
    }
    let mut search = <StringSearch<PChar, SChar> as New<PChar>>::new(isolate, pattern);
    let search = search.p();
    <Vector<SChar> as AtomExecRawLoop>::atom_exec_raw_loop(
        subject,
        pattern_length,
        index,
        flags,
        output,
        output_size,
        move |start: i32| search.search(subject, start),
    )
}

#[inline(always)]
pub unsafe fn atom_exec_raw_impl_u8(
    isolate: Ptr<Isolate>,
    subject: Vector<u8>,
    pattern: Vector<u16>,
    index: i32,
    flags: Flags<i32, i32, i32>,
    output: Ptr<i32>,
    output_size: i32,
    no_gc: DisallowGarbageCollection,
) -> i32 {
    let pattern_length = pattern.length();
    if pattern_length == 1 {
        // This is so common, and mostly so short, that choosing and calling a
        // search strategy would take longer than the search.
        if *pattern.index(0) as u32 > String::MAX_ONE_BYTE_CHAR_CODE_U {
            return IrregexpResult::RE_FAILURE as i32;
        }
        return atom_exec_raw_loop(subject, pattern_length, index, flags, output, output_size, move |start: i32| {
            find_first_character_u16_u8(pattern, subject, start)
        });
    }
    let mut search = StringSearch::<u16, u8>::new(isolate, pattern);
    let search = search.p();
    atom_exec_raw_loop(subject, pattern_length, index, flags, output, output_size, move |start: i32| {
        search.search(subject, start)
    })
}

pub trait New<PatternChar>: Sized {
    unsafe fn new(isolate: Ptr<Isolate>, pattern: Vector<PatternChar>) -> Self;
}

pub trait FindFirstCharacter<SubjectChar>: Sized {
    unsafe fn find_first_character(pattern: Self, subject: Vector<SubjectChar>, index: i32) -> i32;
}

impl RegExpImpl {
    pub unsafe fn atom_compile(
        isolate: Ptr<Isolate>,
        re: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
        match_pattern: DirectHandle<String>,
    ) {
        isolate.factory().set_regexp_atom_data(
            re,
            original_source,
            escaped_source,
            JSRegExp::as_js_regexp_flags(flags),
            match_pattern,
        );
    }

    pub unsafe fn atom_exec_raw(
        isolate: Ptr<Isolate>,
        regexp_data: DirectHandle<AtomRegExpData>,
        mut subject: DirectHandle<String>,
        index: i32,
        result_offsets_vector: Ptr<i32>,
        result_offsets_vector_length: i32,
    ) -> i32 {
        subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        let needle = regexp_data.pattern();
        let flags = JSRegExp::as_regexp_flags(regexp_data.flags());
        rt::local!(FlatContent, mut needle_content = needle.get_flat_content(no_gc.p()));
        rt::local!(FlatContent, mut subject_content = subject.get_flat_content(no_gc.p()));
        Self::atom_exec_raw_flat_content(
            isolate,
            needle_content.p(),
            subject_content.p(),
            index,
            flags,
            result_offsets_vector,
            result_offsets_vector_length,
            no_gc.p(),
        )
    }

    pub unsafe fn atom_exec_raw_flat_content(
        isolate: Ptr<Isolate>,
        pattern: Ptr<FlatContent>,
        subject: Ptr<FlatContent>,
        index: i32,
        flags: Flags<i32, i32, i32>,
        result_offsets_vector: Ptr<i32>,
        result_offsets_vector_length: i32,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> i32 {
        rt::dcheck!(index >= 0);
        rt::dcheck!(index as i128 <= subject.length() as i128);
        check_eq!(
            result_offsets_vector_length % JSRegExp::ATOM_REGISTER_COUNT,
            0,
            c"result_offsets_vector_length % JSRegExp::kAtomRegisterCount == 0"
        );
        rt::dcheck!(pattern.is_flat());
        rt::dcheck!(subject.is_flat());
        if pattern.is_one_byte() {
            if subject.is_one_byte() {
                atom_exec_raw_impl(
                    isolate,
                    subject.to_one_byte_vector(),
                    pattern.to_one_byte_vector(),
                    index,
                    flags,
                    result_offsets_vector,
                    result_offsets_vector_length,
                    *no_gc,
                )
            } else {
                atom_exec_raw_impl(
                    isolate,
                    subject.to_uc16_vector(),
                    pattern.to_one_byte_vector(),
                    index,
                    flags,
                    result_offsets_vector,
                    result_offsets_vector_length,
                    *no_gc,
                )
            }
        } else if subject.is_one_byte() {
            atom_exec_raw_impl_u8(
                isolate,
                subject.to_one_byte_vector(),
                pattern.to_uc16_vector(),
                index,
                flags,
                result_offsets_vector,
                result_offsets_vector_length,
                *no_gc,
            )
        } else {
            atom_exec_raw_impl(
                isolate,
                subject.to_uc16_vector(),
                pattern.to_uc16_vector(),
                index,
                flags,
                result_offsets_vector,
                result_offsets_vector_length,
                *no_gc,
            )
        }
    }

    pub unsafe fn atom_exec(
        isolate: Ptr<Isolate>,
        re_data: DirectHandle<AtomRegExpData>,
        subject: DirectHandle<String>,
        index: i32,
        result_offsets_vector: Ptr<i32>,
        result_offsets_vector_length: i32,
    ) -> i32 {
        let res =
            Self::atom_exec_raw(isolate, re_data, subject, index, result_offsets_vector, result_offsets_vector_length);
        // The number of matches, as many as the vector has space for.
        rt::dcheck!(res >= IrregexpResult::RE_FAILURE as i32);
        res
    }
}

/// Whether irregexp finds a plain pattern about as fast as the search in the
/// runtime, which looks at many characters at once wherever memchr does.
pub unsafe fn has_fast_search_for_atoms() -> bool { RegExpMacroAssemblerX64::can_skip_until_masked_pair() }

impl RegExpImpl {
    /// Returns the data for irregexp of a plain pattern that has been used often,
    /// with code for this subject. Compiles it if necessary. Returns nothing if
    /// there is no such code. This never throws.
    pub unsafe fn atom_tier_up(
        isolate: Ptr<Isolate>,
        re_data: DirectHandle<AtomRegExpData>,
        mut subject: DirectHandle<String>,
    ) -> MaybeDirectHandle<IrRegExpData> {
        if !re_data.marked_for_tier_up() {
            return MaybeDirectHandle::new();
        }
        if !V8_FLAGS.regexp_tier_up_atoms.to_value() || !has_fast_search_for_atoms() {
            // The data is from a snapshot that was made with other flags, or this
            // processor hasn't got the vectors. Don't come here again.
            re_data.set_ticks_until_tier_up(JSRegExp::UNINITIALIZED_VALUE);
            return MaybeDirectHandle::new();
        }
        subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
        let is_one_byte = String::is_one_byte_representation_underneath(subject.deref());
        let mut irregexp_data = <DirectHandle<IrRegExpData>>::new();
        if re_data.has_irregexp_data() {
            irregexp_data =
                direct_handle_tagged::<IrRegExpData, _, Handle_2<IrRegExpData>>(re_data.irregexp_data(), isolate);
            if irregexp_data.has_code(is_one_byte) {
                return MaybeDirectHandle::from_direct_handle(irregexp_data);
            }
        }
        // Irregexp would throw if there isn't enough space on the stack. The search
        // needs none, so go on with it for now.
        let check = StackLimitCheck::new(isolate);
        if check.js_has_overflowed((2 * STACK_SPACE_REQUIRED_FOR_COMPILATION * KB) as usize) {
            return MaybeDirectHandle::new();
        }
        if irregexp_data.is_null() {
            irregexp_data = trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>(
                isolate.factory().new_ir_regexp_data(
                    direct_handle_tagged(re_data.original_source(), isolate),
                    direct_handle_tagged(re_data.escaped_source(), isolate),
                    re_data.flags(),
                    re_data.capture_count(),
                    JSRegExp::NO_BACKTRACK_LIMIT,
                    0,
                    DirectHandle::new(),
                ),
            );
            // The search was the first tier already.
            if V8_FLAGS.regexp_tier_up.to_value() {
                irregexp_data.mark_tier_up_for_next_exec();
            }
        }
        if !Self::ensure_compiled_irregexp(isolate, irregexp_data, subject, is_one_byte) {
            isolate.clear_exception();
            isolate.clear_pending_message();
            if !re_data.has_irregexp_data() {
                re_data.set_ticks_until_tier_up(JSRegExp::UNINITIALIZED_VALUE);
            }
            return MaybeDirectHandle::new();
        }
        re_data.set_irregexp_data(irregexp_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        MaybeDirectHandle::from_direct_handle(irregexp_data)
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
        isolate: Ptr<Isolate>,
        re_data: DirectHandle<IrRegExpData>,
        sample_subject: DirectHandle<String>,
        is_one_byte: bool,
    ) -> bool {
        let has_bytecode = re_data.has_bytecode(is_one_byte);
        let needs_initial_compilation = !re_data.has_code(is_one_byte);
        // Recompile is needed when we're dealing with the first execution of the
        // regexp after the decision to tier up has been made. If the tiering up
        // strategy is not in use, this value is always false.
        // The has_bytecode check detects post-tier-up state: after successful
        // tier-up, bytecode is cleared, so marked_for_tier_up() && !has_bytecode &&
        // has_code means tier-up already completed. With tier_up_ticks=0 however,
        // tier-up is requested immediately before any compilation, so !has_bytecode
        // && needs_initial_compilation means we need to compile bytecode first.
        let needs_tier_up_compilation = re_data.marked_for_tier_up() && (has_bytecode || needs_initial_compilation);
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
            if isolate.has_exception() {
                return false;
            }
            // If Assembling from bytecode wasn't successful, we fall-through to the
            // old pipeline compiling everything from scratch.
            if FlagValues::TRACE_REGEXP_ASSEMBLER.to_value() {
                printf(c"JSRegExp object (data: %p) has unsupported bytecodes for assembling from bytecode. Falling back to re-compilation.\n".p(), rt::va!(Ptr::new(re_data.ptr() as *mut rt::c_void)));
            }
        }
        // The compilation target is a Bytecode if we're interpreting all regexp
        // objects, or if we're using the tier-up strategy but the tier-up hasn't
        // happened yet. The compilation target is a Native if we're using the
        // tier-up strategy and we need to recompile to tier-up, or if we're producing
        // native code for all regexp objects.
        let compilation_target: CompilationTarget =
            if re_data.should_produce_bytecode() { CompilationTarget::Bytecode } else { CompilationTarget::Native };
        Self::compile_irregexp_from_source(isolate, re_data, sample_subject, is_one_byte, compilation_target)
    }

    pub unsafe fn compile_irregexp_from_source(
        isolate: Ptr<Isolate>,
        re_data: DirectHandle<IrRegExpData>,
        sample_subject: DirectHandle<String>,
        is_one_byte: bool,
        compilation_target: CompilationTarget,
    ) -> bool {
        // Since we can't abort gracefully during compilation, check for sufficient
        // stack space (including the additional gap as used for Turbofan
        // compilation) here in advance.
        let check = StackLimitCheck::new(isolate);
        if check.js_has_overflowed((STACK_SPACE_REQUIRED_FOR_COMPILATION * KB) as usize) {
            RegExp::throw_regexp_exception(
                isolate,
                <DirectHandle<RegExpData>>::from_direct_handle_ir_regexp_data(re_data),
                Error::AnalysisStackOverflow,
            );
            return false;
        }
        // Compile the RegExp.
        rt::object!(zone = Zone::construct(isolate.allocator(), c"CompileIrregexpFromSource".p()));
        rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
        // DCHECK(CodeIsValidForPreCompilation(isolate, re_data, is_one_byte));
        let flags = JSRegExp::as_regexp_flags(re_data.flags());
        let mut original_source = <DirectHandle<String>>::with_object(re_data.original_source(), isolate);
        <DirectHandle<String>>::with_object(re_data.escaped_source(), isolate);
        original_source = String::flatten_isolate_string_direct_handle(isolate, original_source, AllocationType::Young);
        let mut compile_data = CompileData::new();
        if !Parser::parse_regexp_from_heap_string(isolate, zone, original_source, flags, compile_data.p()) {
            // Throw an exception if we fail to parse the pattern.
            // THIS SHOULD NOT HAPPEN. We already pre-parsed it successfully once.
            RegExp::throw_regexp_exception(
                isolate,
                <DirectHandle<RegExpData>>::from_direct_handle_ir_regexp_data(re_data),
                compile_data.error,
            );
            return false;
        }
        // The capture_count cannot change in any valid scenario. Prevent corrupted
        // pattern strings from generating invalid regexp code.
        sbxcheck_eq!(
            compile_data.capture_count,
            re_data.capture_count(),
            c"compile_data.capture_count == re_data->capture_count()"
        );
        let can_be_zero_length = compile_data.tree.min_match() == 0;
        re_data.set_can_be_zero_length(can_be_zero_length);
        compile_data.compilation_target = compilation_target;
        let compilation_succeeded =
            Self::compile(isolate, zone, compile_data.p(), flags, sample_subject, re_data, is_one_byte);
        if !compilation_succeeded {
            rt::dcheck!(!matches!(compile_data.error, Error::None));
            RegExp::throw_regexp_exception(
                isolate,
                <DirectHandle<RegExpData>>::from_direct_handle_ir_regexp_data(re_data),
                compile_data.error,
            );
            return false;
        }
        if matches!(compile_data.compilation_target, CompilationTarget::Native) {
            re_data.set_code(
                is_one_byte,
                sbx_cast::<_, _, CastTraitsCode>(trusted_cast::<TrustedObject, Object, _, Tagged<TrustedObject>>(
                    compile_data.code.deref_object(),
                )),
            );
            // Reset bytecode to uninitialized. In case we use tier-up we know that
            // tier-up has happened this way.
            re_data.clear_bytecode(is_one_byte);
        } else {
            rt::dcheck!(matches!(compile_data.compilation_target, CompilationTarget::Bytecode));
            // Store code generated by compiler in bytecode and trampoline to
            // interpreter in code.
            re_data.set_bytecode(
                is_one_byte,
                sbx_cast::<_, _, CastTraitsTrustedByteArray>(trusted_cast::<
                    TrustedObject,
                    Object,
                    _,
                    Tagged<TrustedObject>,
                >(compile_data.code.deref_object())),
            );
            let trampoline =
                <DirectHandle<Code>>::from_handle(isolate.builtins().code_handle(builtin::RegExpInterpreterTrampoline));
            re_data.set_code(is_one_byte, trampoline.deref());
        }
        let register_max = re_data.max_register_count();
        if compile_data.register_count > register_max {
            re_data.set_max_register_count(compile_data.register_count);
        }
        true
    }
}

/// Create the correct assembler for the architecture.
pub unsafe fn create_native_macro_assembler(
    isolate: Ptr<Isolate>,
    zone: Ptr<Zone>,
    is_one_byte: bool,
    output_register_count: i32,
) -> unique_ptr<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>> {
    let mut macro_assembler = unique_ptr::<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>::new();
    let _macro_assembler = rt::guard(macro_assembler.p());
    let mode: RegExpMacroAssemblerMode =
        if is_one_byte { RegExpMacroAssembler::LATIN1 } else { RegExpMacroAssembler::UC16 };
    macro_assembler.reset::<(), (), (), ()>(
        ({
            let p = rt::operator_new(size_of::<RegExpMacroAssemblerX64>()).cast::<RegExpMacroAssemblerX64>();
            p.construct(isolate, zone, mode, output_register_count);
            p
        })
        .cast(),
    );
    core::mem::forget(_macro_assembler);
    macro_assembler
}

pub unsafe fn set_backtrack_and_experimental_fallback(
    macro_assembler: Ptr<RegExpMacroAssembler>,
    re_data: DirectHandle<IrRegExpData>,
) {
    let mut backtrack_limit = re_data.backtrack_limit() as u32;
    if V8_FLAGS.enable_experimental_regexp_engine_on_excessive_backtracks.to_value() && re_data.is_linear_executable() {
        if backtrack_limit == JSRegExp::NO_BACKTRACK_LIMIT {
            backtrack_limit = V8_FLAGS.regexp_backtracks_before_fallback.to_value();
        } else {
            backtrack_limit = backtrack_limit.min(V8_FLAGS.regexp_backtracks_before_fallback.value());
        }
        re_data.set_backtrack_limit(backtrack_limit as i32);
        macro_assembler.set_backtrack_limit(backtrack_limit);
        macro_assembler.set_can_fallback(true);
    } else {
        macro_assembler.set_backtrack_limit(backtrack_limit);
        macro_assembler.set_can_fallback(false);
    }
}

impl RegExpImpl {
    pub unsafe fn compile_irregexp_from_bytecode(
        isolate: Ptr<Isolate>,
        re_data: DirectHandle<IrRegExpData>,
        sample_subject: DirectHandle<String>,
        is_one_byte: bool,
    ) -> bool {
        // DCHECK(v8_flags.regexp_assemble_from_bytecode);
        if !re_data.has_bytecode(is_one_byte) {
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
        rt::object!(zone = Zone::construct(isolate.allocator(), c"CompileIrregexpFromBytecode".p()));
        let bytecode = <DirectHandle<TrustedByteArray>>::with_object(re_data.bytecode(is_one_byte), isolate);
        let flags = JSRegExp::as_regexp_flags(re_data.flags());
        let output_register_count = JSRegExp::registers_for_capture_count(re_data.capture_count());
        rt::scoped!(unique_ptr<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>, macro_assembler = create_native_macro_assembler(isolate, zone, is_one_byte, output_register_count));
        if is_global(flags) {
            let mut mode = RegExpMacroAssemblerGlobalMode::GLOBAL;
            if !re_data.can_be_zero_length() {
                mode = RegExpMacroAssemblerGlobalMode::GLOBAL_NO_ZERO_LENGTH_CHECK;
            } else if is_either_unicode(flags) {
                mode = RegExpMacroAssemblerGlobalMode::GLOBAL_UNICODE;
            }
            macro_assembler.set_global_mode(mode);
        }
        set_backtrack_and_experimental_fallback(macro_assembler.get(), re_data);
        rt::object!(code_gen = CodeGenerator::construct(isolate, macro_assembler.get(), bytecode));
        let result = code_gen.assemble(<DirectHandle<RegExpData>>::from_direct_handle_ir_regexp_data(re_data), flags);
        if !result.succeeded() {
            // We only expect unsupported bytecodes here if assembling failed.
            // This is an internal error, so we won't raise an exception.
            // DCHECK_EQ(result.error(), Error::UnsupportedBytecode);
            return false;
        }
        re_data.set_code(is_one_byte, result.code().deref());
        // Reset bytecode to uninitialized. In case we use tier-up we know that
        // tier-up has happened this way.
        re_data.clear_bytecode(is_one_byte);
        true
    }

    /// Prepares a JSRegExp object with Irregexp-specific data.
    pub unsafe fn irregexp_initialize(
        isolate: Ptr<Isolate>,
        re: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
        capture_count: i32,
        backtrack_limit: u32,
        bit_field: u32,
        named_captures: Ptr<ZoneVector<Ptr<Capture>>>,
    ) {
        let capture_name_map = RegExp::create_capture_name_map(isolate, named_captures);
        // Initialize compiled code entries to null.
        isolate.factory().set_regexp_irregexp_data(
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
        isolate: Ptr<Isolate>,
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
        JSRegExp::registers_for_capture_count(re_data.capture_count())
    }

    /// Execute a regular expression on the subject, starting from index.
    /// If matching succeeds, return the number of matches.  This can be larger
    /// than one in the case of global regular expressions.
    /// The captures and subcaptures are stored into the registers vector.
    /// If matching fails, returns RE_FAILURE.
    /// If execution fails, sets an exception and returns RE_EXCEPTION.
    pub unsafe fn irregexp_exec_raw(
        isolate: Ptr<Isolate>,
        regexp_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String>,
        index: i32,
        output: Ptr<i32>,
        output_size: i32,
    ) -> i32 {
        rt::dcheck!(0 <= index);
        // DCHECK_LE(index, subject->length());
        // DCHECK(subject->is_flat());
        rt::dcheck!(output_size >= JSRegExp::registers_for_capture_count(RegExpData::capture_count(&regexp_data)));
        let mut is_one_byte = String::is_one_byte_representation_underneath(subject.deref());
        if !regexp_data.should_produce_bytecode() {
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
                    rt::dcheck!(res != NativeRegExpMacroAssemblerResult::EXCEPTION as i32 || isolate.has_exception());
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
                rt::dcheck!(!(result == IrregexpInterpreterResult::EXCEPTION as i32) || isolate.has_exception());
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
                        regexp_data.reset_last_tier_up_tick();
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
        isolate: Ptr<Isolate>,
        regexp_data: DirectHandle<IrRegExpData>,
        mut subject: DirectHandle<String>,
        previous_index: i32,
        result_offsets_vector: Ptr<i32>,
        result_offsets_vector_length: u32,
    ) -> optional_2<i32> {
        subject = String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young);
        let original_register_count = JSRegExp::registers_for_capture_count(regexp_data.capture_count());
        // Maybe force early tier up:
        if V8_FLAGS.regexp_tier_up.to_value() {
            if subject.length() >= JSRegExp::TIER_UP_FOR_SUBJECT_LENGTH_VALUE as u32 {
                // For very long subject strings, the regexp interpreter is currently much
                // slower than the jitted code execution. If the tier-up strategy is
                // turned on, we want to avoid this performance penalty so we eagerly
                // tier-up if the subject string length is equal or greater than the given
                // heuristic value.
                regexp_data.mark_tier_up_for_next_exec();
            } else if (original_register_count as u32) < result_offsets_vector_length {
                // Tier up because the interpreter doesn't do global execution.
                regexp_data.mark_tier_up_for_next_exec();
            }
        }
        let is_one_byte = String::is_one_byte_representation_underneath(subject.deref());
        let had_code = regexp_data.has_code(is_one_byte);
        let output_register_count = Self::irregexp_prepare(isolate, regexp_data, subject);
        if output_register_count < 0 {
            rt::dcheck!(isolate.has_exception());
            return optional_2::new();
        }
        // The call above is what fills in the filters, so this exec already passed
        // the builtin's check while they were still empty.  Check it here instead,
        // so that the exec which compiles rejects like every later one.
        if !had_code && regexp_data.has_code(is_one_byte) {
            let no_gc = DisallowGarbageCollection::new();
            rt::local!(FlatContent, mut content = subject.get_flat_content(no_gc.p()));
            if content.is_one_byte() && regexp_data.quick_check_rejects(content.to_one_byte_vector(), previous_index) {
                return optional_2::from_value(0);
            }
        }
        // TODO(jgruber): Consider changing these into DCHECKs once we're convinced
        // the conditions hold.
        check_eq!(original_register_count, output_register_count, c"original_register_count == output_register_count");
        check_le!(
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
            optional_2::from_value(res)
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
            optional_2::<i32>::new()
        } else {
            optional_2::<i32>::from_value(0)
        }
    }

    /// Returns true on success, false on failure.
    pub unsafe fn compile(
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        data: Ptr<CompileData>,
        flags: Flags<i32, i32, i32>,
        mut sample_subject: DirectHandle<String>,
        re_data: DirectHandle<IrRegExpData>,
        is_one_byte: bool,
    ) -> bool {
        if JSRegExp::registers_for_capture_count(data.capture_count) > RegExpMacroAssembler::MAX_REGISTER_COUNT {
            data.m().error = Error::TooLarge;
            return false;
        }
        rt::local!(compiler = Compiler::construct(isolate, zone, data.capture_count, flags, is_one_byte));
        if compiler.optimize() {
            compiler.set_optimize(re_data.original_source().length() <= RegExp::MAX_OPTIMIZED_PATTERN_LENGTH as u32);
        }
        // Sample some characters from the middle of the string.
        sample_subject = String::flatten_isolate_string_direct_handle(isolate, sample_subject, AllocationType::Young);
        let start: u32;
        let end: u32;
        if sample_subject.length() > SAMPLE_SIZE as u32 {
            start = sample_subject.length().wrapping_sub(SAMPLE_SIZE as u32) / 2;
            end = start.wrapping_add(SAMPLE_SIZE as u32);
        } else {
            start = 0;
            end = sample_subject.length();
        }
        for i in start..end {
            compiler.frequency_collator().count_character(sample_subject.get(i) as i32);
        }
        data.m().node = compiler.preprocess_regexp(data, is_one_byte);
        if !matches!(data.error, Error::None) {
            return false;
        }
        data.m().error = analyze_regexp(isolate, is_one_byte, data.node);
        if !matches!(data.error, Error::None) {
            return false;
        }
        rt::scoped!(unique_ptr<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>, macro_assembler = unique_ptr::<RegExpMacroAssembler, default_delete<RegExpMacroAssembler>>::new());
        if matches!(data.compilation_target, CompilationTarget::Native) {
            // Native regexp implementation.
            // DCHECK(!v8_flags.jitless);
            let output_register_count = JSRegExp::registers_for_capture_count(data.capture_count);
            macro_assembler.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(create_native_macro_assembler(isolate, zone, is_one_byte, output_register_count)).0,
            ));
        } else {
            rt::dcheck!(matches!(data.compilation_target, CompilationTarget::Bytecode));
            // Interpreted regexp implementation.
            macro_assembler.reset::<(), (), (), ()>(
                ({
                    let p = rt::operator_new(size_of::<BytecodeGenerator>()).cast::<BytecodeGenerator>();
                    p.construct(
                        isolate,
                        zone,
                        if is_one_byte { RegExpMacroAssembler::LATIN1 } else { RegExpMacroAssembler::UC16 },
                    );
                    p
                })
                .cast(),
            );
        }
        set_backtrack_and_experimental_fallback(macro_assembler.get(), re_data);
        // Inserted here, instead of in Assembler, because it depends on information
        // in the AST that isn't replicated in the Node structure.
        let is_end_anchored = data.tree.dyn_is_certainly_anchored_at_end(Node::RECURSION_BUDGET);
        let is_start_anchored = data.tree.dyn_is_certainly_anchored_at_start(Node::RECURSION_BUDGET);
        let max_length = data.tree.max_match();
        if is_end_anchored && !is_start_anchored && !is_sticky(flags) && max_length < MAX_BACKSEARCH_LIMIT {
            macro_assembler.set_current_position_from_end(max_length);
        }
        if is_global(flags) {
            let mut mode = RegExpMacroAssemblerGlobalMode::GLOBAL;
            if data.tree.min_match() > 0 {
                mode = RegExpMacroAssemblerGlobalMode::GLOBAL_NO_ZERO_LENGTH_CHECK;
            } else if is_either_unicode(flags) {
                mode = RegExpMacroAssemblerGlobalMode::GLOBAL_UNICODE;
            }
            macro_assembler.set_global_mode(mode);
        }
        let result = compiler.assemble(
            isolate,
            macro_assembler.get(),
            data.node,
            data.capture_count,
            <DirectHandle<RegExpData>>::from_direct_handle_ir_regexp_data(re_data),
        );
        // Code / bytecode printing.
        if !matches!(result.error, Error::None) {
            data.m().error = result.error;
        }
        data.m().code = result.code;
        data.m().register_count = result.num_registers;
        result.succeeded()
    }
}

/// Sample some characters from the middle of the string.
pub const SAMPLE_SIZE: i32 = 128;

pub const MAX_BACKSEARCH_LIMIT: i32 = 1024;

impl GlobalExecRunner {
    pub unsafe fn construct(
        &self,
        regexp_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String>,
        isolate: Ptr<Isolate>,
    ) {
        self.result_vector_scope.construct(isolate);
        self.m().num_matches = 0;
        self.m().current_match_index = 0;
        self.m().registers_per_match = 0;
        self.m().register_array = Ptr::null();
        self.m().register_array_size = 0;
        self.m().regexp_data = regexp_data;
        self.m().subject = subject;
        self.m().isolate = isolate;
        // DCHECK(is_global(JSRegExp::as_regexp_flags(regexp_data->flags())));
        match self.regexp_data.type_tag() {
            RegExpDataType::ATOM => {
                self.m().registers_per_match = JSRegExp::ATOM_REGISTER_COUNT;
                self.m().register_array_size = Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE;
            }
            RegExpDataType::IRREGEXP => {
                self.m().registers_per_match = RegExpImpl::irregexp_prepare(
                    self.isolate,
                    trusted_cast::<IrRegExpData, RegExpData, _, _>(self.regexp_data),
                    self.subject,
                );
                if self.registers_per_match < 0 {
                    self.m().num_matches = -1; // Signal exception.
                    return;
                }
                if trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>(self.regexp_data)
                    .should_produce_bytecode()
                {
                    // Global loop in interpreted regexp is not implemented.  We choose the
                    // size of the offsets vector so that it can only store one match.
                    self.m().register_array_size = self.registers_per_match;
                } else {
                    self.m().register_array_size =
                        self.registers_per_match.max(Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE);
                }
            }
            RegExpDataType::EXPERIMENTAL => {
                if !ExperimentalRegExp::is_compiled(
                    trusted_cast::<IrRegExpData, RegExpData, _, _>(self.regexp_data),
                    self.isolate,
                ) && !ExperimentalRegExp::compile(
                    self.isolate,
                    trusted_cast::<IrRegExpData, RegExpData, _, _>(self.regexp_data),
                ) {
                    rt::dcheck!(isolate.has_exception());
                    self.m().num_matches = -1; // Signal exception.
                    return;
                }
                self.m().registers_per_match = JSRegExp::registers_for_capture_count(
                    trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>(self.regexp_data)
                        .capture_count(),
                );
                self.m().register_array_size =
                    self.registers_per_match.max(Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE);
            }
        }
        // Cache the result vector location.

        self.m().register_array = self.result_vector_scope.initialize(self.register_array_size);
        // Set state so that fetching the results the first time triggers a call
        // to the compiled regexp.
        self.m().current_match_index = self.max_matches().wrapping_sub(1);
        self.m().num_matches = self.max_matches();
        rt::dcheck!(2 <= self.registers_per_match); // Each match has at least one capture.
        rt::dcheck!(self.register_array_size >= self.registers_per_match);
        let last_match =
            self.register_array.offset(self.current_match_index.wrapping_mul(self.registers_per_match) as isize);
        *last_match.add(0).m() = -1;
        *last_match.add(1).m() = 0;
    }

    pub unsafe fn advance_zero_length(&self, last_index: i32) -> i32 {
        if is_either_unicode(JSRegExp::as_regexp_flags(self.regexp_data.flags()))
            && (last_index.wrapping_add(1) as u32) < self.subject.length()
            && Utf16::is_lead_surrogate(self.subject.get(last_index as u32) as i32)
            && Utf16::is_trail_surrogate(self.subject.get(last_index.wrapping_add(1) as u32) as i32)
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
    pub unsafe fn fetch_next(&self) -> Ptr<i32> {
        self.m().current_match_index = self.current_match_index.wrapping_add(1);
        if self.current_match_index >= self.num_matches {
            // Current batch of results exhausted.
            // Fail if last batch was not even fully filled.
            if self.num_matches < self.max_matches() {
                self.m().num_matches = 0; // Signal failed match.
                return Ptr::null();
            }
            let last_match = self
                .register_array
                .offset(self.current_match_index.wrapping_sub(1).wrapping_mul(self.registers_per_match) as isize);
            let mut last_end_index = *last_match.add(1);
            match self.regexp_data.type_tag() {
                RegExpDataType::ATOM => {
                    self.m().num_matches = RegExpImpl::atom_exec_raw(
                        self.isolate,
                        trusted_cast::<AtomRegExpData, RegExpData, _, _>(self.regexp_data),
                        self.subject,
                        last_end_index,
                        self.register_array,
                        self.register_array_size,
                    );
                }
                RegExpDataType::EXPERIMENTAL => {
                    // DCHECK(ExperimentalRegExp::is_compiled(trusted_cast<IrRegExpData>(regexp_data), isolate));
                    self.m().num_matches = ExperimentalRegExp::exec_raw(
                        self.isolate,
                        RegExpCallOrigin::FromRuntime,
                        trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>(self.regexp_data)
                            .deref(),
                        self.subject.deref(),
                        self.register_array,
                        self.register_array_size,
                        last_end_index,
                    );
                }
                RegExpDataType::IRREGEXP => {
                    let last_start_index = *last_match.add(0);
                    if last_start_index == last_end_index {
                        // Zero-length match. Advance by one code point.
                        last_end_index = self.advance_zero_length(last_end_index);
                    }
                    if last_end_index as u32 > self.subject.length() {
                        self.m().num_matches = 0; // Signal failed match.
                        return Ptr::null();
                    }
                    self.m().num_matches = RegExpImpl::irregexp_exec_raw(
                        self.isolate,
                        trusted_cast::<IrRegExpData, RegExpData, _, _>(self.regexp_data),
                        self.subject,
                        last_end_index,
                        self.register_array,
                        self.register_array_size,
                    );
                }
            }
            // Fall back to experimental engine if needed and possible.
            if self.num_matches == RegExp::INTERNAL_REGEXP_FALLBACK_TO_EXPERIMENTAL {
                self.m().num_matches = ExperimentalRegExp::oneshot_exec_raw(
                    self.isolate,
                    trusted_cast::<IrRegExpData, RegExpData, _, _>(self.regexp_data),
                    self.subject,
                    self.register_array,
                    self.register_array_size,
                    last_end_index,
                );
            }
            if self.num_matches <= 0 {
                return Ptr::null();
            }
            // Number of matches can't exceed maximum matches.
            // This check is enough to prevent OOB accesses to register_array in the
            // else branch below, since current_match_index < num_matches in this
            // branch, it follows that current_match_index < max_matches(). And since
            // max_matches() = register_array_size / registers_per_match it follows
            // that current_match_index * registers_per_match < register_array_size.
            sbxcheck_le!(self.num_matches, self.max_matches(), c"num_matches_ <= max_matches()");
            self.m().current_match_index = 0;
            self.register_array
        } else {
            self.register_array.offset(self.current_match_index.wrapping_mul(self.registers_per_match) as isize)
        }
    }

    pub unsafe fn last_successful_match(&self) -> Ptr<i32> {
        let mut index = self.current_match_index.wrapping_mul(self.registers_per_match);
        if self.num_matches == 0 {
            // After a failed match we shift back by one result.
            index = index.wrapping_sub(self.registers_per_match);
        }
        self.register_array.offset(index as isize)
    }
}

/// The split cache is by far the largest of the regexp caches, so it is
/// allocated on first use rather than deserialized into every isolate. Enter is
/// the only place that has to materialize it: a lookup cannot hit before
/// something was entered, so it just misses.
pub unsafe fn ensure_regexp_split_cache(isolate: Ptr<Isolate>) -> DirectHandle<FixedArray> {
    let mut cache = <DirectHandle<FixedArray>>::from_handle(isolate.factory().regexp_split_cache());
    if cache.deref().base.base.ne(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array().base.base.base) {
        return cache;
    }
    cache = isolate.factory().new_fixed_array_with_zeroes::<Isolate>(
        ResultsCache::REGEXP_SPLIT_RESULTS_CACHE_SIZE as u32,
        AllocationType::Old,
    );
    isolate.heap_mut().set_regexp_split_cache_2(cache.deref());
    cache
}

impl ResultsCache {
    /// Attempt to retrieve a cached result.  On failure, 0 is returned as a Smi.
    /// On success, the returned result is guaranteed to be a COW-array.
    pub unsafe fn lookup(
        heap: Ptr<Heap>,
        key_string: Tagged<String>,
        key_pattern: TaggedObject,
        last_match_cache: Ptr<Tagged<FixedArray>>,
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
                cache = heap.string_split_cache();
            }
            ResultsCacheType::REGEXP_SPLIT_SUBSTRINGS => {
                rt::dcheck!(is_regexp_data_wrapper(key_pattern));
                cache = heap.regexp_split_cache();
                if cache.base.base.eq(ReadOnlyRoots::from_heap(heap).empty_fixed_array().base.base.base) {
                    return TaggedObject::from_tagged_impl(Smi::zero().base);
                }
            }
            ResultsCacheType::REGEXP_MULTIPLE_INDICES => {
                rt::dcheck!(is_regexp_data_wrapper(key_pattern));
                cache = heap.regexp_multiple_cache();
            }
        }
        let cache_size = Self::size_for_type(type_);
        let hash = key_string.hash();
        let mut index = (hash as i32 & cache_size.wrapping_sub(1) & !(Self::ARRAY_ENTRIES_PER_CACHE_ENTRY - 1)) as u32;
        if cache.get(index + Self::STRING_OFFSET as u32).ne(key_string.base.base)
            || cache.get(index.wrapping_add(Self::PATTERN_OFFSET as u32)).ne(key_pattern.base)
        {
            index =
                ((index as i32).wrapping_add(Self::ARRAY_ENTRIES_PER_CACHE_ENTRY) & cache_size.wrapping_sub(1)) as u32;
            if cache.get(index + Self::STRING_OFFSET as u32).ne(key_string.base.base)
                || cache.get(index.wrapping_add(Self::PATTERN_OFFSET as u32)).ne(key_pattern.base)
            {
                return TaggedObject::from_tagged_impl(Smi::zero().base);
            }
        }
        *last_match_cache.m() =
            cast::<FixedArray, Object, _, _>(cache.get(index.wrapping_add(Self::LAST_MATCH_OFFSET as u32)));
        cache.get(index.wrapping_add(Self::ARRAY_OFFSET as u32))
    }

    /// Attempt to add value_array to the cache specified by type.  On success,
    /// value_array is turned into a COW-array.
    pub unsafe fn enter(
        isolate: Ptr<Isolate>,
        key_string: DirectHandle<String>,
        key_pattern: DirectHandle<Object, Handle<Object>>,
        value_array: DirectHandle<FixedArray>,
        last_match_cache: DirectHandle<FixedArray>,
        type_: ResultsCacheType,
    ) {
        if !V8_FLAGS.regexp_results_cache.to_value() {
            return;
        }
        let factory = isolate.factory();
        if !is_internalized_string_heap_object(key_string.deref().base) {
            return;
        }
        let cache: DirectHandle<FixedArray> = match type_ {
            ResultsCacheType::STRING_SPLIT_SUBSTRINGS => {
                rt::dcheck!(is_string(key_pattern.deref_object()));
                if !is_internalized_string(key_pattern.deref_object()) {
                    return;
                }
                <DirectHandle<FixedArray>>::from_handle(factory.string_split_cache())
            }
            // DCHECK(is_regexp_data_wrapper(*key_pattern));
            // DCHECK(is_regexp_data_wrapper(*key_pattern));
            ResultsCacheType::REGEXP_SPLIT_SUBSTRINGS => ensure_regexp_split_cache(isolate),
            ResultsCacheType::REGEXP_MULTIPLE_INDICES => {
                <DirectHandle<FixedArray>>::from_handle(factory.regexp_multiple_cache())
            }
        };
        let cache_size = Self::size_for_type(type_);
        let hash = key_string.hash();
        let index = (hash as i32 & cache_size.wrapping_sub(1) & !(Self::ARRAY_ENTRIES_PER_CACHE_ENTRY - 1)) as u32;
        if cache.get(index + Self::STRING_OFFSET as u32).eq(Smi::zero().base) {
            cache.set_value(
                index + Self::STRING_OFFSET as u32,
                TaggedObject::from_tagged_impl(key_string.deref().base.base),
                DEFAULT_MODE,
            );
            cache.set_value(index.wrapping_add(Self::PATTERN_OFFSET as u32), key_pattern.deref_object(), DEFAULT_MODE);
            cache.set_value(
                index.wrapping_add(Self::ARRAY_OFFSET as u32),
                TaggedObject::from_tagged_impl(value_array.deref().base.base),
                DEFAULT_MODE,
            );
            cache.set_value(
                index.wrapping_add(Self::LAST_MATCH_OFFSET as u32),
                TaggedObject::from_tagged_impl(last_match_cache.deref().base.base),
                DEFAULT_MODE,
            );
        } else {
            let index2 =
                ((index as i32).wrapping_add(Self::ARRAY_ENTRIES_PER_CACHE_ENTRY) & cache_size.wrapping_sub(1)) as u32;
            if cache.get(index2 + Self::STRING_OFFSET as u32).eq(Smi::zero().base) {
                cache.set_value(
                    index2 + Self::STRING_OFFSET as u32,
                    TaggedObject::from_tagged_impl(key_string.deref().base.base),
                    DEFAULT_MODE,
                );
                cache.set_value(
                    index2.wrapping_add(Self::PATTERN_OFFSET as u32),
                    key_pattern.deref_object(),
                    DEFAULT_MODE,
                );
                cache.set_value(
                    index2.wrapping_add(Self::ARRAY_OFFSET as u32),
                    TaggedObject::from_tagged_impl(value_array.deref().base.base),
                    DEFAULT_MODE,
                );
                cache.set_value(
                    index2.wrapping_add(Self::LAST_MATCH_OFFSET as u32),
                    TaggedObject::from_tagged_impl(last_match_cache.deref().base.base),
                    DEFAULT_MODE,
                );
            } else {
                cache.set(index2 + Self::STRING_OFFSET as u32, Smi::zero());
                cache.set(index2.wrapping_add(Self::PATTERN_OFFSET as u32), Smi::zero());
                cache.set(index2.wrapping_add(Self::ARRAY_OFFSET as u32), Smi::zero());
                cache.set(index2.wrapping_add(Self::LAST_MATCH_OFFSET as u32), Smi::zero());
                cache.set_value(
                    index + Self::STRING_OFFSET as u32,
                    TaggedObject::from_tagged_impl(key_string.deref().base.base),
                    DEFAULT_MODE,
                );
                cache.set_value(
                    index.wrapping_add(Self::PATTERN_OFFSET as u32),
                    key_pattern.deref_object(),
                    DEFAULT_MODE,
                );
                cache.set_value(
                    index.wrapping_add(Self::ARRAY_OFFSET as u32),
                    TaggedObject::from_tagged_impl(value_array.deref().base.base),
                    DEFAULT_MODE,
                );
                cache.set_value(
                    index.wrapping_add(Self::LAST_MATCH_OFFSET as u32),
                    TaggedObject::from_tagged_impl(last_match_cache.deref().base.base),
                    DEFAULT_MODE,
                );
            }
        }
        // If the array is a reasonably short list of substrings, convert it into a
        // list of internalized strings.
        let value_array_len = *Ptr::to(&mut value_array.ulength()).value_move();
        if matches!(type_, ResultsCacheType::STRING_SPLIT_SUBSTRINGS) && value_array_len < 100 {
            for i in 0..value_array_len {
                let str_ = <DirectHandle<String>>::with_object(
                    cast::<String, Object, _, Tagged<String>>(value_array.get(i)),
                    isolate,
                );
                let internalized_str = factory.internalize_string_direct_handle_string(str_);
                value_array.set_value(
                    i,
                    TaggedObject::from_tagged_impl(internalized_str.deref().base.base),
                    DEFAULT_MODE,
                );
            }
        }
        // Convert backing store to a copy-on-write array.
        value_array.set_map_no_write_barrier(
            isolate,
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map()),
        );
    }

    /// Enter, for generated code. {raw_pattern} is a JSRegExp, keyed on its
    /// RegExpData wrapper; {raw_value_array} a JSArray, cached by its elements.
    /// Does not allocate.
    pub unsafe fn enter_raw(
        isolate: Ptr<Isolate>,
        raw_key_string: usize,
        raw_pattern: usize,
        raw_value_array: usize,
        raw_last_match_cache: usize,
    ) -> usize {
        // Entering may allocate the cache, and allocation is allowed in a fast C
        // call, so every argument has to be handlified before that can happen.
        let _scope = rt::scoped(HandleScope::new(isolate));
        let key_string = <DirectHandle<String>>::with_object(
            cast::<String, Object, _, Tagged<String>>(TaggedObject::with_usize(raw_key_string)),
            isolate,
        );
        let pattern = <DirectHandle<JSRegExp>>::with_object(
            cast::<JSRegExp, Object, _, Tagged<JSRegExp>>(TaggedObject::with_usize(raw_pattern)),
            isolate,
        );
        let value_array = <DirectHandle<JSArray>>::with_object(
            cast::<JSArray, Object, _, Tagged<JSArray>>(TaggedObject::with_usize(raw_value_array)),
            isolate,
        );
        let last_match_cache = <DirectHandle<FixedArray>>::with_object(
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(TaggedObject::with_usize(raw_last_match_cache)),
            isolate,
        );
        // The elements are cached as-is, so they must hold exactly the split parts.
        // to_js_array has already shrunk to fit, so no trimming is needed here.
        let elements = <DirectHandle<FixedArray>>::with_object(
            cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(value_array.elements()),
            isolate,
        );
        // DCHECK_EQ(elements->length().value(), Smi::to_int(value_array->length()));
        Self::enter(
            isolate,
            key_string,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_regexp_data_wrapper(direct_handle_tagged(
                pattern.data(IsolateForSandbox::from_isolate(isolate)).wrapper(),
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
        let length = *Ptr::to(&mut cache.length()).value_move() as i32;
        while i < length {
            cache.set(i as u32, Smi::zero());
            i += 1;
        }
    }
}

impl ResultsCacheMatchGlobalAtom {
    pub unsafe fn try_insert(
        isolate: Ptr<Isolate>,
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
        let cache = isolate.heap_mut().regexp_match_global_atom_cache();
        // DCHECK_EQ(cache->ulength().value(), SIZE);
        cache.set_value(Self::SUBJECT_INDEX as u32, TaggedObject::from_tagged_impl(subject.base.base), DEFAULT_MODE);
        cache.set_value(Self::PATTERN_INDEX as u32, TaggedObject::from_tagged_impl(pattern.base.base), DEFAULT_MODE);
        cache.set(Self::NUMBER_OF_MATCHES_INDEX as u32, Smi::from_uint(number_of_matches));
        cache.set(Self::LAST_MATCH_INDEX_INDEX as u32, Smi::from_int(last_match_index));
    }

    pub unsafe fn try_get(
        isolate: Ptr<Isolate>,
        subject: Tagged<String>,
        pattern: Tagged<String>,
        number_of_matches_out: Ptr<u32>,
        last_match_index_out: Ptr<i32>,
    ) -> bool {
        let cache = isolate.heap_mut().regexp_match_global_atom_cache();
        // DCHECK_EQ(cache->ulength().value(), SIZE);
        if !is_sliced_string_heap_object(subject.base) {
            return false;
        }
        if pattern.base.base.ne(cache.get(Self::PATTERN_INDEX as u32).base) {
            return false;
        }
        // Here we are looking for a subject slice that 1. starts at the same point
        // and 2. is of equal length or longer than the cached subject slice.
        let sliced_subject = cast::<SlicedString, String, _, Tagged<SlicedString>>(subject);
        let cached_subject_object = cache.get(Self::SUBJECT_INDEX as u32);
        if !is::<
            Object,
            _,
            CastTraitsImpl<SlicedString>,
            CastTraitsSlicedString,
            (),
            _,
            CastTraitsSlicedString,
            (),
            _,
            _,
            _,
            _,
        >(cached_subject_object)
        {
            // Note while we insert only sliced strings, they may be converted into
            // other kinds, e.g. during GC or internalization.
            Self::clear(isolate.heap_mut());
            return false;
        }
        let cached_subject = cast::<SlicedString, Object, _, Tagged<SlicedString>>(cached_subject_object);
        if cached_subject.parent().base.base.ne(sliced_subject.parent().base.base) {
            return false;
        }
        if (*cached_subject.arrow()).offset() != (*sliced_subject.arrow()).offset() {
            return false;
        }
        if cached_subject.length() > sliced_subject.length() {
            return false;
        }
        *number_of_matches_out.m() = Smi::to_uint(cache.get(Self::NUMBER_OF_MATCHES_INDEX as u32));
        *last_match_index_out.m() = Smi::to_int(cache.get(Self::LAST_MATCH_INDEX_INDEX as u32));
        true
    }

    pub unsafe fn clear(heap: Ptr<Heap>) {
        relaxed_memset_tagged_compressed_object_slot(
            heap.regexp_match_global_atom_cache().raw_field_of_first_element().base,
            TaggedUnion::from_tagged_smi(Smi::zero()),
            Self::SIZE as usize,
        );
    }
}

// clang-format on

pub unsafe fn print_flags(os: Ptr<ostream>, flags: Flags<i32, i32, i32>) -> Ptr<ostream> {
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
