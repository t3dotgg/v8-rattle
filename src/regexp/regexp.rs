// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp.cc, src/regexp/regexp.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, ostream};
use crate::include::v8_internal::KB;
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort_Capture_ptr_ptr_CaptureIndexLess;
use crate::lib::__memory::unique_ptr::unique_ptr_RegExpMacroAssembler;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::flags::{Flags, base_op_and_T_T_10d27};
use crate::src::base::logging::{CmpLEImpl_i32_i32, FatalNoSecurityImpact, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::macros::Use;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{AllocationHint, allocation_type, kRelaxedStore, kStackSpaceRequiredForCompilation};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::logging::CmpLEImpl_u32_u32;
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::{
    Is_SlicedString_Object, SbxCast_AtomRegExpData_e5e5, SbxCast_Code_TrustedObject_Tagged, SbxCast_IrRegExpData_3298,
    SbxCast_TrustedByteArray_7475, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_TrustedCast_T_SourceLocation_390_5e17d,
    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, TaggedArrayBase_bb52, TrustedFixedArray, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::{
    HeapObject, IsInternalizedString, IsInternalizedString_Tagged_HeapObject, IsSlicedString_Tagged_HeapObject,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, IrRegExpData_Bits, JSRegExp, RegExpData, RegExpDataWrapper, reg_exp_data_type,
};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Null;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::slots::Relaxed_MemsetTagged_CompressedObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    InternalizedString, SeqOneByteString, SeqTwoByteString, SlicedString, String_, String__FlatContent,
};
use crate::src::objects::tagged::{Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::regexp::experimental::experimental::ExperimentalRegExp;
use crate::src::regexp::regexp_ast::{Atom, Capture, Tree, Tree_vtable};
use crate::src::regexp::regexp_bytecode_generator::BytecodeGenerator;
use crate::src::regexp::regexp_code_generator::CodeGenerator;
use crate::src::regexp::regexp_compiler::{
    AnalyzeRegExp, Compiler, Compiler_CompilationResult, FrequencyCollator, kMaxLookaheadForBoyerMoore,
    kPatternTooShortForBoyerMoore,
};
use crate::src::regexp::regexp_error::{Error, ErrorIsStackOverflow, ErrorString, error};
use crate::src::regexp::regexp_flags::{
    IsEitherUnicode, IsGlobal, IsIgnoreCase, IsSticky, IsUnicode, IsUnicodeSets,
    ShouldOptionallyStepBackToLeadSurrogate, flag,
};
use crate::src::regexp::regexp_interpreter::IrregexpInterpreter;
use crate::src::regexp::regexp_macro_assembler::{
    NativeRegExpMacroAssembler, RegExpMacroAssembler, RegExpMacroAssembler_Mode, RegExpMacroAssembler_vtable,
};
use crate::src::regexp::regexp_nodes::Node;
use crate::src::regexp::regexp_parser::Parser;
use crate::src::regexp::regexp_result_vector::ResultVectorScope;
use crate::src::regexp::regexp_stack::StackScope;
use crate::src::regexp::regexp_utils::Utils;
use crate::src::regexp::x64::regexp_macro_assembler_x64::RegExpMacroAssemblerX64;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_search::StringSearch;
use crate::src::strings::unicode::Utf16;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpImpl {
    pub _empty: u8,
}

impl RegExp {
    /// Whether the irregexp engine generates interpreter bytecode.
    pub unsafe fn CanGenerateBytecode() -> bool {
        (*v8_flags.p()).regexp_interpret_all.to_bool() || (*v8_flags.p()).regexp_tier_up.to_bool()
    }

    pub unsafe fn VerifyFlags(flags: Flags<i32>) -> bool {
        if IsUnicode(flags) && IsUnicodeSets(flags) {
            return false;
        }
        true
    }

    /// Verify the given pattern, i.e. check that parsing succeeds. If
    /// verification fails, `regexp_error_out` is set.
    pub unsafe fn VerifySyntax_u8(
        zone: *mut Zone,
        stack_limit: usize,
        input: *const u8,
        input_length: i32,
        flags: Flags<i32>,
        regexp_error_out: *mut Error,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut data = CompileData::new();
        let pattern_is_valid =
            Parser::VerifyRegExpSyntax_u8(zone, stack_limit, input, input_length, flags, &raw mut data, no_gc);
        *regexp_error_out = data.error;
        pattern_is_valid
    }

    pub unsafe fn VerifySyntax_u16(
        zone: *mut Zone,
        stack_limit: usize,
        input: *const u16,
        input_length: i32,
        flags: Flags<i32>,
        regexp_error_out: *mut Error,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        let mut data = CompileData::new();
        let pattern_is_valid =
            Parser::VerifyRegExpSyntax_u16(zone, stack_limit, input, input_length, flags, &raw mut data, no_gc);
        *regexp_error_out = data.error;
        pattern_is_valid
    }

    pub unsafe fn ThrowRegExpException_Flags(
        isolate: *mut Isolate,
        flags: Flags<i32>,
        original_source: DirectHandle<String_>,
        error: Error,
    ) -> MaybeDirectHandle<Object> {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() && ErrorIsStackOverflow(error) {
            FatalNoSecurityImpact(c"Aborting on stack overflow".as_ptr(), rt::va!());
        }
        let error_text = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ErrorString(error),
                allocation_type::kYoung,
            ),
        );
        let flag_string = JSRegExp::StringFromFlags(isolate, JSRegExp::AsJSRegExpFlags(flags));
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewSyntaxError_5d75(
                    Isolate::factory(isolate),
                    message_template::kMalformedRegExp,
                    original_source,
                    flag_string,
                    error_text,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe)
    }

    pub unsafe fn ThrowRegExpException(isolate: *mut Isolate, re_data: DirectHandle<RegExpData>, error_text: Error) {
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<MaybeDirectHandle<Object>>(&mut Self::ThrowRegExpException_Flags(
                isolate,
                JSRegExp::AsRegExpFlags(RegExpData::flags(
                    re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                    RegExpData::original_source(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                ),
                error_text,
            ))];
    }

    pub unsafe fn IsUnmodifiedRegExp(isolate: *mut Isolate, regexp: DirectHandle<JSRegExp>) -> bool {
        Utils::IsUnmodifiedRegExp(isolate, DirectHandle::<Object>::new_T_669::<JSRegExp>(regexp))
    }
}

/// Identifies the sort of regexps where the regexp engine is faster
/// than the code used for atom matches.
pub unsafe fn HasFewDifferentCharacters(pattern: DirectHandle<String_>) -> bool {
    let length =
        kMaxLookaheadForBoyerMoore.min(String_::length(pattern.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
    if length <= kPatternTooShortForBoyerMoore {
        return false;
    }
    let kMod: i32 = 128;
    rt::local!(character_found, [bool; 128]);
    let mut different: u32 = 0;
    rt::memset_inline(&raw mut (*character_found)[0] as *mut rt::c_void, 0i32, size_of::<[bool; 128]>());
    for i in 0..length {
        let ch = String_::Get(pattern.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i) as i32
            & kMod.wrapping_sub(1);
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

pub unsafe fn IsLineTerminator(c: i32) -> bool {
    // Expected to return true for '\n', '\r', 0x2028, and 0x2029.
    crate::src::strings::unicode::IsLineTerminator(c as u32)
}

/// TODO(jgruber): Consider merging CountAdditionalEscapeChars and
/// WriteEscapedRegExpSource into a single function to deduplicate dispatch logic
/// and move related code closer to each other.
pub unsafe fn CountAdditionalEscapeChars_u8(source: DirectHandle<String_>, needs_escapes_out: *mut bool) -> u32 {
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let mut escapes: u32 = 0;
    // The maximum growth-factor is 5 (for \u2028 and \u2029). Make sure that we
    // won't overflow |escapes| given the current constraints on string length.
    let mut needs_escapes = false;
    let mut in_character_class = false;
    let src = String_::GetCharVector_u8(source.op_arrow().internal_op_arrow_const_e867b().op_arrow(), &raw const no_gc);
    let mut i: i32 = 0;
    while i < src.length() {
        let c = *src.op_index(i as usize);
        if c == 92 {
            if i.wrapping_add(1) < src.length() && IsLineTerminator(*src.op_index(i.wrapping_add(1) as usize) as i32) {
                // This '\' is ignored since the next character itself will be escaped.
                escapes = escapes.wrapping_sub(1);
            } else {
                // Escape. Skip next character, which will be copied verbatim;
                i = i.wrapping_add(1);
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
        }
        i = i.wrapping_add(1);
    }
    *needs_escapes_out = needs_escapes;
    escapes
}

pub unsafe fn CountAdditionalEscapeChars_u16(source: DirectHandle<String_>, needs_escapes_out: *mut bool) -> u32 {
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let mut escapes: u32 = 0;
    // The maximum growth-factor is 5 (for \u2028 and \u2029). Make sure that we
    // won't overflow |escapes| given the current constraints on string length.
    let mut needs_escapes = false;
    let mut in_character_class = false;
    let src =
        String_::GetCharVector_u16(source.op_arrow().internal_op_arrow_const_e867b().op_arrow(), &raw const no_gc);
    let mut i: i32 = 0;
    while i < src.length() {
        let c = *src.op_index(i as usize);
        if c == 92 {
            if i.wrapping_add(1) < src.length() && IsLineTerminator(*src.op_index(i.wrapping_add(1) as usize) as i32) {
                // This '\' is ignored since the next character itself will be escaped.
                escapes = escapes.wrapping_sub(1);
            } else {
                // Escape. Skip next character, which will be copied verbatim;
                i = i.wrapping_add(1);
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
        }
        i = i.wrapping_add(1);
    }
    *needs_escapes_out = needs_escapes;
    escapes
}

pub unsafe fn WriteStringToCharVector_u8(v: base_Vector_02473<u8>, d: *mut u32, string: *const i8) {
    let mut s: i32 = 0;
    while *string.offset(s as isize) != 0 {
        *v.op_index({
            let v_1 = *d;
            *d = v_1.wrapping_add(1);
            v_1
        } as usize) = *string.offset(s as isize) as u8;
        s = s.wrapping_add(1);
    }
}

pub unsafe fn WriteStringToCharVector_u16(v: base_Vector_02473<u16>, d: *mut u32, string: *const i8) {
    let mut s: i32 = 0;
    while *string.offset(s as isize) != 0 {
        *v.op_index({
            let v_1 = *d;
            *d = v_1.wrapping_add(1);
            v_1
        } as usize) = *string.offset(s as isize) as u16;
        s = s.wrapping_add(1);
    }
}

pub unsafe fn WriteEscapedRegExpSource_u8_SeqOneByteString(
    source: DirectHandle<String_>,
    result: DirectHandle<SeqOneByteString>,
) -> DirectHandle<SeqOneByteString> {
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let src = String_::GetCharVector_u8(source.op_arrow().internal_op_arrow_const_e867b().op_arrow(), &raw const no_gc);
    let dst = base_Vector_02473::<u8>::new_T_usize(
        SeqOneByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
        String_::length(result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const String_) as usize,
    );
    let mut s: u32 = 0;
    let mut d: u32 = 0;
    let mut in_character_class = false;
    while (s as usize) < src.size() {
        let c = *src.op_index(s as usize);
        if c == 92 {
            if (s.wrapping_add(1) as usize) < src.size()
                && IsLineTerminator(*src.op_index(s.wrapping_add(1) as usize) as i32)
            {
                // This '\' is ignored since the next character itself will be escaped.
                s = s.wrapping_add(1);
                continue;
            } else {
                // Escape. Copy this and next character.
                *dst.op_index({
                    let v_1 = d;
                    d = v_1.wrapping_add(1);
                    v_1
                } as usize) = *src.op_index(s as usize);
                s = s.wrapping_add(1);
            }
            if s as usize == src.size() {
                break;
            }
        } else if c == b'/' && !in_character_class {
            // Not escaped forward-slash needs escape.
            let v_2 = d;
            d = v_2.wrapping_add(1);
            *dst.op_index(v_2 as usize) = 92;
        } else if c == b'[' {
            in_character_class = true;
        } else if c == b']' {
            in_character_class = false;
        } else if c == b'\n' {
            WriteStringToCharVector_u8(dst, &raw mut d, c"\\n".as_ptr());
            s = s.wrapping_add(1);
            continue;
        } else if c == 13 {
            WriteStringToCharVector_u8(dst, &raw mut d, c"\\r".as_ptr());
            s = s.wrapping_add(1);
            continue;
        } else if c as i32 == 0x2028 {
            WriteStringToCharVector_u8(dst, &raw mut d, c"\\u2028".as_ptr());
            s = s.wrapping_add(1);
            continue;
        } else if c as i32 == 0x2029 {
            WriteStringToCharVector_u8(dst, &raw mut d, c"\\u2029".as_ptr());
            s = s.wrapping_add(1);
            continue;
        }
        *dst.op_index({
            let v_3 = d;
            d = v_3.wrapping_add(1);
            v_3
        } as usize) = *src.op_index(s as usize);
        s = s.wrapping_add(1);
    }
    result
}

pub unsafe fn WriteEscapedRegExpSource_u16_SeqTwoByteString(
    source: DirectHandle<String_>,
    result: DirectHandle<SeqTwoByteString>,
) -> DirectHandle<SeqTwoByteString> {
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let src =
        String_::GetCharVector_u16(source.op_arrow().internal_op_arrow_const_e867b().op_arrow(), &raw const no_gc);
    let dst = base_Vector_02473::<u16>::new_T_usize(
        SeqTwoByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
        String_::length(result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const String_) as usize,
    );
    let mut s: u32 = 0;
    let mut d: u32 = 0;
    let mut in_character_class = false;
    while (s as usize) < src.size() {
        let c = *src.op_index(s as usize);
        if c == 92 {
            if (s.wrapping_add(1) as usize) < src.size()
                && IsLineTerminator(*src.op_index(s.wrapping_add(1) as usize) as i32)
            {
                // This '\' is ignored since the next character itself will be escaped.
                s = s.wrapping_add(1);
                continue;
            } else {
                // Escape. Copy this and next character.
                *dst.op_index({
                    let v_1 = d;
                    d = v_1.wrapping_add(1);
                    v_1
                } as usize) = *src.op_index(s as usize);
                s = s.wrapping_add(1);
            }
            if s as usize == src.size() {
                break;
            }
        } else if c == b'/' as u16 && !in_character_class {
            // Not escaped forward-slash needs escape.
            let v_2 = d;
            d = v_2.wrapping_add(1);
            *dst.op_index(v_2 as usize) = 92;
        } else if c == b'[' as u16 {
            in_character_class = true;
        } else if c == b']' as u16 {
            in_character_class = false;
        } else if c == b'\n' as u16 {
            WriteStringToCharVector_u16(dst, &raw mut d, c"\\n".as_ptr());
            s = s.wrapping_add(1);
            continue;
        } else if c == 13 {
            WriteStringToCharVector_u16(dst, &raw mut d, c"\\r".as_ptr());
            s = s.wrapping_add(1);
            continue;
        } else if c == 0x2028 {
            WriteStringToCharVector_u16(dst, &raw mut d, c"\\u2028".as_ptr());
            s = s.wrapping_add(1);
            continue;
        } else if c == 0x2029 {
            WriteStringToCharVector_u16(dst, &raw mut d, c"\\u2029".as_ptr());
            s = s.wrapping_add(1);
            continue;
        }
        *dst.op_index({
            let v_3 = d;
            d = v_3.wrapping_add(1);
            v_3
        } as usize) = *src.op_index(s as usize);
        s = s.wrapping_add(1);
    }
    result
}

pub unsafe fn EscapeRegExpSource(isolate: *mut Isolate, source: DirectHandle<String_>) -> MaybeDirectHandle<String_> {
    if String_::length(source.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
        return MaybeDirectHandle::<String_>::new_T_263::<InternalizedString>(
            FactoryBase::<Factory>::internal_query_colon_string_97e00(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    let one_byte = String_::IsOneByteRepresentationUnderneath(source.internal_op_deref_const_6bcd5());
    let mut needs_escapes = false;
    let additional_escape_chars: u32 = if one_byte {
        CountAdditionalEscapeChars_u8(source, &raw mut needs_escapes)
    } else {
        CountAdditionalEscapeChars_u16(source, &raw mut needs_escapes)
    };
    if !needs_escapes {
        return MaybeDirectHandle::<String_>::new_T_259::<String_>(source);
    }
    let original_length = String_::length(source.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let length = original_length.wrapping_add(additional_escape_chars);
    // The maximum |additional_escape_chars| is 5 * String::kMaxLength, so the
    // maximum |length| is 6 * String::kMaxLength.
    // It is guaranteed that 6 * String::kMaxLength doesn't overflow an uint32_t,
    // therefore (signed) |length| will never be both: positive and less than
    // |original_length|.
    // Note that |length| as signed integer can be negative. This case is handled
    // in the factory method and we raise an exception.
    const { assert!(String_::kMaxLength as usize * 6 < u32::MAX as usize) };
    if one_byte {
        let mut result = DirectHandle::<SeqOneByteString>::new();
        if !FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .internal_To_T_const_85_50569(&raw mut result)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<String_>::new_T_259::<SeqOneByteString>(WriteEscapedRegExpSource_u8_SeqOneByteString(
            source, result,
        ))
    } else {
        let mut result = DirectHandle::<SeqTwoByteString>::new();
        if !FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .internal_To_T_const_85_50569(&raw mut result)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<String_>::new_T_259::<SeqTwoByteString>(WriteEscapedRegExpSource_u16_SeqTwoByteString(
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
    pub unsafe fn Compile(
        isolate: *mut Isolate,
        re: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String_>,
        flags: Flags<i32>,
        backtrack_limit: u32,
    ) -> MaybeDirectHandle<Object> {
        // Caching is based only on the pattern and flags, but code also differs when
        // a backtrack limit is set. A present backtrack limit is very much *not* the
        // common case, so just skip the cache for these.
        let is_compilation_cache_enabled = backtrack_limit == JSRegExp::kNoBacktrackLimit;
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"Compile".as_ptr());
        let _zone = rt::guard(zone);
        let mut compilation_cache: *mut CompilationCache = std::ptr::null_mut::<CompilationCache>();
        if is_compilation_cache_enabled {
            compilation_cache = Isolate::compilation_cache(isolate);
            let maybe_cached =
                CompilationCache::LookupRegExp(compilation_cache, original_source, JSRegExp::AsJSRegExpFlags(flags));
            let mut cached = DirectHandle::<RegExpData>::new();
            if maybe_cached.internal_ToHandle_T_const_282_87837(&raw mut cached) {
                JSRegExp::set_data(
                    re.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    cached.internal_op_deref_const_6bcd5(),
                    UPDATE_WRITE_BARRIER,
                );
                return MaybeDirectHandle::<Object>::new_T_259::<JSRegExp>(re);
            }
        }
        rt::local!(postpone, PostponeInterruptsScope);
        PostponeInterruptsScope::ctor(postpone, isolate, StackGuard::ALL_INTERRUPTS);
        let _postpone = rt::guard(postpone);
        let mut parse_result = CompileData::new();
        if !Parser::ParseRegExpFromHeapString(isolate, zone, original_source, flags, &raw mut parse_result) {
            // Throw an exception if we fail to parse the pattern.
            return Self::ThrowRegExpException_Flags(isolate, flags, original_source, parse_result.error);
        }
        let mut has_been_compiled = false;
        let mut is_linear_executable = false;
        if (*v8_flags.p()).enable_experimental_regexp_engine.to_bool()
            || (*v8_flags.p()).enable_experimental_regexp_engine_on_excessive_backtracks.to_bool()
        {
            is_linear_executable =
                ExperimentalRegExp::CanBeHandled(parse_result.tree, original_source, flags, parse_result.capture_count);
        }
        let mut escaped_source = DirectHandle::<String_>::new();
        if !EscapeRegExpSource(isolate, original_source).internal_To_T_const_289_0bbc7(&raw mut escaped_source) {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if (*v8_flags.p()).default_to_experimental_regexp_engine.to_bool() && is_linear_executable {
            ExperimentalRegExp::Initialize(
                isolate,
                re,
                original_source,
                escaped_source,
                flags,
                parse_result.capture_count,
                parse_result.named_captures,
            );
            has_been_compiled = true;
        } else if (flags.to_i32() as u32 & JSRegExp::kLinear) != 0 {
            if !is_linear_executable {
                // TODO(mbid): The error could provide a reason for why the regexp can't
                // be executed in linear time (e.g. due to back references).
                return Self::ThrowRegExpException_Flags(isolate, flags, original_source, error::kNotLinear);
            }
            ExperimentalRegExp::Initialize(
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
            && !IsIgnoreCase(flags)
            && !IsSticky(flags)
            && !HasFewDifferentCharacters(original_source)
        {
            // Parse-tree is a single atom that is equal to the pattern.
            RegExpImpl::AtomCompile(isolate, re, original_source, escaped_source, flags, original_source);
            has_been_compiled = true;
        } else if ((**(parse_result.tree as *const *const Tree_vtable)).IsAtom)(parse_result.tree)
            && !IsSticky(flags)
            && parse_result.capture_count == 0
        {
            let atom: *mut Atom = ((**(parse_result.tree as *const *const Tree_vtable)).AsAtom)(parse_result.tree);
            // The pattern source might (?) contain escape sequences, but they're
            // resolved in atom_string.
            let atom_pattern = Atom::data(atom);
            let mut atom_string = DirectHandle::<String_>::new();
            if !Factory::NewStringFromTwoByte(Isolate::factory(isolate), atom_pattern, allocation_type::kYoung)
                .internal_To_T_const_85_50569(&raw mut atom_string)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if !IsIgnoreCase(flags) && !HasFewDifferentCharacters(atom_string) {
                RegExpImpl::AtomCompile(isolate, re, original_source, escaped_source, flags, atom_string);
                has_been_compiled = true;
            }
        }
        if !has_been_compiled {
            let can_be_zero_length =
                ((**(parse_result.tree as *const *const Tree_vtable)).min_match)(parse_result.tree) == 0;
            let bit_field = IrRegExpData_Bits::new()
                .with_can_be_zero_length(can_be_zero_length)
                .with_is_linear_executable(is_linear_executable);
            RegExpImpl::IrregexpInitialize(
                isolate,
                re,
                original_source,
                escaped_source,
                flags,
                parse_result.capture_count,
                backtrack_limit,
                bit_field.base.to_u32(),
                parse_result.named_captures,
            );
        }
        // Compilation succeeded so the data is set on the regexp
        // and we can store it in the cache.
        let data = DirectHandle::<RegExpData>::internal_new_T_Isolate_ptr_439a9(
            JSRegExp::data(
                re.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        if is_compilation_cache_enabled {
            CompilationCache::PutRegExp(compilation_cache, original_source, JSRegExp::AsJSRegExpFlags(flags), data);
        }
        MaybeDirectHandle::<Object>::new_T_259::<JSRegExp>(re)
    }

    /// Ensures that a regexp is fully compiled and ready to be executed on a
    /// subject string.  Returns true on success. Throw and return false on
    /// failure.
    pub unsafe fn EnsureFullyCompiled(
        isolate: *mut Isolate,
        re_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String_>,
    ) -> bool {
        match RegExpData::type_tag(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            reg_exp_data_type::ATOM => return true,
            reg_exp_data_type::IRREGEXP => {
                if RegExpImpl::IrregexpPrepare(
                    isolate,
                    internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                        re_data,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    subject,
                ) == -1
                {
                    return false;
                }
                return true;
            }
            reg_exp_data_type::EXPERIMENTAL => {
                if !ExperimentalRegExp::IsCompiled(
                    internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                        re_data,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ) && !ExperimentalRegExp::Compile(
                    isolate,
                    internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                        re_data,
                        SourceLocation::CurrentIfDebug(),
                    ),
                ) {
                    return false;
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ExperimentalOneshotExec(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String_>,
        index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: u32,
    ) -> __Cr_optional_15d95<i32> {
        ExperimentalRegExp::OneshotExec(
            isolate,
            SbxCast_IrRegExpData_3298(regexp_data, SourceLocation::CurrentIfDebug()),
            subject,
            index,
            result_offsets_vector,
            result_offsets_vector_length,
        )
    }

    pub unsafe fn Exec(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String_>,
        index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: u32,
    ) -> __Cr_optional_15d95<i32> {
        match RegExpData::type_tag(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            reg_exp_data_type::ATOM => {
                return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(RegExpImpl::AtomExec(
                    isolate,
                    internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, AtomRegExpData>(
                        regexp_data,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    subject,
                    index,
                    result_offsets_vector,
                    result_offsets_vector_length as i32,
                ));
            }
            reg_exp_data_type::IRREGEXP => {
                return RegExpImpl::IrregexpExec(
                    isolate,
                    internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                        regexp_data,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    subject,
                    index,
                    result_offsets_vector,
                    result_offsets_vector_length,
                );
            }
            reg_exp_data_type::EXPERIMENTAL => {
                return ExperimentalRegExp::Exec(
                    isolate,
                    internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                        regexp_data,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    subject,
                    index,
                    result_offsets_vector,
                    result_offsets_vector_length,
                );
            }
            _ => {}
        }
        // This UNREACHABLE() is necessary because we don't return a value here,
        // which causes the compiler to emit potentially unsafe code for the switch
        // above. See the commit message and b/326086002 for more details.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Exec_Single(
        isolate: *mut Isolate,
        regexp: DirectHandle<JSRegExp>,
        subject: DirectHandle<String_>,
        index: i32,
        last_match_info: DirectHandle<RegExpMatchInfo>,
    ) -> MaybeDirectHandle<Object> {
        rt::local!(stack_scope, StackScope);
        StackScope::ctor(stack_scope, isolate);
        let _stack_scope = rt::guard(stack_scope);
        let data = DirectHandle::<RegExpData>::internal_new_T_Isolate_ptr_439a9(
            JSRegExp::data(
                regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        let capture_count = RegExpData::capture_count(data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let result_offsets_vector_length = JSRegExp::RegistersForCaptureCount(capture_count);
        rt::local!(result_vector_scope, ResultVectorScope);
        ResultVectorScope::ctor_i32(result_vector_scope, isolate, result_offsets_vector_length);
        let _result_vector_scope = rt::guard(result_vector_scope);
        let mut result = Self::Exec(
            isolate,
            data,
            subject,
            index,
            ResultVectorScope::value(result_vector_scope),
            result_offsets_vector_length as u32,
        );
        if !result.__Cr_to_bool_const_b2e93() {
            return MaybeDirectHandle::<Object>::new();
        }
        if *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut result) == 0 {
            return MaybeDirectHandle::<Object>::new_T_263::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        MaybeDirectHandle::<Object>::new_T_259::<RegExpMatchInfo>(Self::SetLastMatchInfo(
            isolate,
            last_match_info,
            subject,
            capture_count,
            ResultVectorScope::value(result_vector_scope),
        ))
    }

    pub unsafe fn AtomExecRaw(
        isolate: *mut Isolate,
        data_address: usize,
        subject_address: usize,
        index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: i32,
    ) -> isize {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let data = SbxCast_AtomRegExpData_e5e5(
            internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<TrustedObject>(
                Tagged_Object::new_usize(data_address),
                SourceLocation::CurrentIfDebug(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let subject = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            Tagged_Object::new_usize(subject_address),
            SourceLocation::CurrentIfDebug(),
        );
        let pattern = AtomRegExpData::pattern(data.op_arrow());
        let flags = JSRegExp::AsRegExpFlags(RegExpData::flags(data.op_arrow() as *const RegExpData));
        let mut pattern_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut pattern_content, pattern.op_arrow(), &raw const no_gc);
        let mut subject_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut subject_content, subject.op_arrow(), &raw const no_gc);
        RegExpImpl::AtomExecRaw_FlatContent_ref(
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
    pub unsafe fn call(self, lhs: *const Capture, rhs: *const Capture) -> bool {
        Capture::index(lhs) < Capture::index(rhs)
    }
}

impl RegExp {
    pub unsafe fn CreateCaptureNameMap(
        isolate: *mut Isolate,
        named_captures: *mut ZoneVector<*mut Capture>,
    ) -> DirectHandle<TrustedFixedArray> {
        if named_captures.is_null() {
            return DirectHandle::<TrustedFixedArray>::new();
        }
        // Named captures are sorted by name (because the set is used to ensure
        // name uniqueness). But the capture name map must to be sorted by index.

        sort_Capture_ptr_ptr_CaptureIndexLess(
            ZoneVector::<*mut Capture>::begin(named_captures),
            ZoneVector::<*mut Capture>::end(named_captures),
            CaptureIndexLess { _empty: 0 },
        );
        let len = (ZoneVector::<*mut Capture>::size(named_captures) as i32).wrapping_mul(2);
        let array = DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                len as u32,
                allocation_type::kTrusted,
            ),
        );
        let mut i: i32 = 0;
        for at_1 in
            rt::each(ZoneVector::<*mut Capture>::begin(named_captures), ZoneVector::<*mut Capture>::end(named_captures))
        {
            let capture = *at_1 as *const Capture;
            let capture_name = base_Vector_d161b::<u16>::new_T_usize(
                ZoneVector::<u16>::data_const(Capture::name(capture)),
                ZoneVector::<u16>::size(Capture::name(capture)),
            );
            // CSA code in ConstructNewResultFromMatchInfo requires these strings to be
            // internalized so they can be used as property names in the 'exec' results.
            let name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_InternalizeString_Vector_const_u16_10de3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    capture_name,
                ),
            );
            TaggedArrayBase_bb52::internal_set_u32_Tagged_Object_WriteBarrierMode_c304f(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_bb52,
                i.wrapping_mul(2) as u32,
                Tagged_Object::new_TaggedImpl_1_usize(name.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            TaggedArrayBase_bb52::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_3384f(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_bb52,
                i.wrapping_mul(2).wrapping_add(1) as u32,
                Smi::FromInt(Capture::index(capture)),
            );
            i = i.wrapping_add(1);
        }
        array
    }

    /// Set last match info.  If match is nullptr, then setting captures is
    /// omitted.
    pub unsafe fn SetLastMatchInfo(
        isolate: *mut Isolate,
        last_match_info: DirectHandle<RegExpMatchInfo>,
        subject: DirectHandle<String_>,
        capture_count: i32,
        match_: *mut i32,
    ) -> DirectHandle<RegExpMatchInfo> {
        let result = RegExpMatchInfo::ReserveCaptures(isolate, last_match_info, capture_count);
        if result
            .internal_op_deref_const_6bcd5()
            .base
            .base
            .op_ne::<1>(last_match_info.internal_op_deref_const_6bcd5().base.base)
        {
            if last_match_info
                .internal_op_deref_const_6bcd5()
                .base
                .base
                .op_eq::<1>(Isolate::regexp_last_match_info(isolate).internal_op_deref_const_a21ff().base.base)
            {
                // This inner condition is only needed for special situations like the
                // regexp fuzzer, where we pass our own custom RegExpMatchInfo to
                // regexp::RegExpImpl::Exec; there actually want to bypass the Isolate's
                // match info and execute the regexp without side effects.
                Context::set_regexp_last_match_info(
                    Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *mut Context,
                    result.internal_op_deref_const_6bcd5(),
                );
            }
        }
        let capture_register_count = JSRegExp::RegistersForCaptureCount(capture_count);
        if !match_.is_null() {
            let mut i: i32 = 0;
            while i < capture_register_count {
                RegExpMatchInfo::set_capture(
                    result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    i,
                    *match_.offset(i as isize),
                );
                RegExpMatchInfo::set_capture(
                    result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    i.wrapping_add(1),
                    *match_.offset(i.wrapping_add(1) as isize),
                );
                i = i.wrapping_add(2);
            }
        }
        RegExpMatchInfo::set_last_subject(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            subject.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        RegExpMatchInfo::set_last_input(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(subject.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        result
    }

    pub unsafe fn DotPrintForTesting(label: *const i8, node: *mut Node) {}

    pub unsafe fn CompileForTesting(
        isolate: *mut Isolate,
        zone: *mut Zone,
        data: *mut CompileData,
        flags: Flags<i32>,
        pattern: DirectHandle<String_>,
        sample_subject: DirectHandle<String_>,
        re_data: DirectHandle<IrRegExpData>,
        is_one_byte: bool,
    ) -> bool {
        RegExpImpl::Compile(isolate, zone, data, flags, sample_subject, re_data, is_one_byte)
    }
}

// RegExp Atom implementation: Simple string search using indexOf.

pub unsafe fn AtomExecRawImpl_u8_u8(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u8>,
    pattern: base_Vector_d161b<u8>,
    mut index: i32,
    flags: Flags<i32>,
    output: *mut i32,
    output_size: i32,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> i32 {
    let subject_length = subject.length();
    let pattern_length = pattern.length();
    let max_index = subject_length.wrapping_sub(pattern_length);
    let mut search = StringSearch::<u8, u8>::internal_new_Isolate_ptr_Vector_const_u8_65b61(isolate, pattern);
    let mut i: i32 = 0;
    while i < output_size {
        if index > max_index {
            // Return number of matches.
            return i / JSRegExp::kAtomRegisterCount;
        }
        index = StringSearch::<u8, u8>::Search(&raw mut search, subject, index);
        if index == -1 {
            // Return number of matches.
            return i / JSRegExp::kAtomRegisterCount;
        } else {
            *output.offset(i as isize) = index; // match start
            index = index.wrapping_add(pattern_length);
            *output.offset(i.wrapping_add(1) as isize) = index; // match end
        }
        i = i.wrapping_add(JSRegExp::kAtomRegisterCount);
    }
    output_size / JSRegExp::kAtomRegisterCount
}

pub unsafe fn AtomExecRawImpl_u8_u16(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u8>,
    pattern: base_Vector_d161b<u16>,
    mut index: i32,
    flags: Flags<i32>,
    output: *mut i32,
    output_size: i32,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> i32 {
    let subject_length = subject.length();
    let pattern_length = pattern.length();
    let max_index = subject_length.wrapping_sub(pattern_length);
    let mut search = StringSearch::<u16, u8>::internal_new_Isolate_ptr_Vector_const_u16_12b32(isolate, pattern);
    let mut i: i32 = 0;
    while i < output_size {
        if index > max_index {
            // Return number of matches.
            return i / JSRegExp::kAtomRegisterCount;
        }
        index = StringSearch::<u16, u8>::Search(&raw mut search, subject, index);
        if index == -1 {
            // Return number of matches.
            return i / JSRegExp::kAtomRegisterCount;
        } else {
            *output.offset(i as isize) = index; // match start
            index = index.wrapping_add(pattern_length);
            *output.offset(i.wrapping_add(1) as isize) = index; // match end
        }
        i = i.wrapping_add(JSRegExp::kAtomRegisterCount);
    }
    output_size / JSRegExp::kAtomRegisterCount
}

pub unsafe fn AtomExecRawImpl_u16_u8(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u16>,
    pattern: base_Vector_d161b<u8>,
    mut index: i32,
    flags: Flags<i32>,
    output: *mut i32,
    output_size: i32,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> i32 {
    let subject_length = subject.length();
    let pattern_length = pattern.length();
    let max_index = subject_length.wrapping_sub(pattern_length);
    let mut search = StringSearch::<u8, u16>::internal_new_Isolate_ptr_Vector_const_u8_6f7ab(isolate, pattern);
    let mut i: i32 = 0;
    while i < output_size {
        if index > 0 && index < subject_length && ShouldOptionallyStepBackToLeadSurrogate(flags) {
            // See https://github.com/tc39/ecma262/issues/128 and
            // https://codereview.chromium.org/1608693003.
            if Utf16::IsTrailSurrogate(*subject.op_index(index as usize) as i32)
                && Utf16::IsLeadSurrogate(*subject.op_index(index.wrapping_sub(1) as usize) as i32)
            {
                index = index.wrapping_sub(1);
            }
        }
        if index > max_index {
            // Return number of matches.
            return i / JSRegExp::kAtomRegisterCount;
        }
        index = StringSearch::<u8, u16>::Search(&raw mut search, subject, index);
        if index == -1 {
            // Return number of matches.
            return i / JSRegExp::kAtomRegisterCount;
        } else {
            *output.offset(i as isize) = index; // match start
            index = index.wrapping_add(pattern_length);
            *output.offset(i.wrapping_add(1) as isize) = index; // match end
        }
        i = i.wrapping_add(JSRegExp::kAtomRegisterCount);
    }
    output_size / JSRegExp::kAtomRegisterCount
}

pub unsafe fn AtomExecRawImpl_u16_u16(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u16>,
    pattern: base_Vector_d161b<u16>,
    mut index: i32,
    flags: Flags<i32>,
    output: *mut i32,
    output_size: i32,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> i32 {
    let subject_length = subject.length();
    let pattern_length = pattern.length();
    let max_index = subject_length.wrapping_sub(pattern_length);
    let mut search = StringSearch::<u16, u16>::internal_new_Isolate_ptr_Vector_const_u16_054a8(isolate, pattern);
    let mut i: i32 = 0;
    while i < output_size {
        if index > 0 && index < subject_length && ShouldOptionallyStepBackToLeadSurrogate(flags) {
            // See https://github.com/tc39/ecma262/issues/128 and
            // https://codereview.chromium.org/1608693003.
            if Utf16::IsTrailSurrogate(*subject.op_index(index as usize) as i32)
                && Utf16::IsLeadSurrogate(*subject.op_index(index.wrapping_sub(1) as usize) as i32)
            {
                index = index.wrapping_sub(1);
            }
        }
        if index > max_index {
            // Return number of matches.
            return i / JSRegExp::kAtomRegisterCount;
        }
        index = StringSearch::<u16, u16>::Search(&raw mut search, subject, index);
        if index == -1 {
            // Return number of matches.
            return i / JSRegExp::kAtomRegisterCount;
        } else {
            *output.offset(i as isize) = index; // match start
            index = index.wrapping_add(pattern_length);
            *output.offset(i.wrapping_add(1) as isize) = index; // match end
        }
        i = i.wrapping_add(JSRegExp::kAtomRegisterCount);
    }
    output_size / JSRegExp::kAtomRegisterCount
}

impl RegExpImpl {
    pub unsafe fn AtomCompile(
        isolate: *mut Isolate,
        re: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String_>,
        escaped_source: DirectHandle<String_>,
        flags: Flags<i32>,
        match_pattern: DirectHandle<String_>,
    ) {
        Factory::SetRegExpAtomData(
            Isolate::factory(isolate),
            re,
            original_source,
            escaped_source,
            JSRegExp::AsJSRegExpFlags(flags),
            match_pattern,
        );
    }

    pub unsafe fn AtomExecRaw(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<AtomRegExpData>,
        mut subject: DirectHandle<String_>,
        index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: i32,
    ) -> i32 {
        subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let needle = AtomRegExpData::pattern(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let flags = JSRegExp::AsRegExpFlags(RegExpData::flags(
            regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const RegExpData,
        ));
        let mut needle_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut needle_content, needle.op_arrow(), &raw const no_gc);
        let mut subject_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut subject_content,
            subject.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        Self::AtomExecRaw_FlatContent_ref(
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

    pub unsafe fn AtomExecRaw_FlatContent_ref(
        isolate: *mut Isolate,
        pattern: *const String__FlatContent,
        subject: *const String__FlatContent,
        index: i32,
        flags: Flags<i32>,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: i32,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> i32 {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(result_offsets_vector_length % JSRegExp::kAtomRegisterCount, 0);
        rt::check!(_cmp, V8_Fatal, c"result_offsets_vector_length % JSRegExp::kAtomRegisterCount == 0");
        if String__FlatContent::IsOneByte(pattern) {
            if String__FlatContent::IsOneByte(subject) {
                AtomExecRawImpl_u8_u8(
                    isolate,
                    String__FlatContent::ToOneByteVector(subject),
                    String__FlatContent::ToOneByteVector(pattern),
                    index,
                    flags,
                    result_offsets_vector,
                    result_offsets_vector_length,
                    *no_gc,
                )
            } else {
                AtomExecRawImpl_u16_u8(
                    isolate,
                    String__FlatContent::ToUC16Vector(subject),
                    String__FlatContent::ToOneByteVector(pattern),
                    index,
                    flags,
                    result_offsets_vector,
                    result_offsets_vector_length,
                    *no_gc,
                )
            }
        } else if String__FlatContent::IsOneByte(subject) {
            AtomExecRawImpl_u8_u16(
                isolate,
                String__FlatContent::ToOneByteVector(subject),
                String__FlatContent::ToUC16Vector(pattern),
                index,
                flags,
                result_offsets_vector,
                result_offsets_vector_length,
                *no_gc,
            )
        } else {
            AtomExecRawImpl_u16_u16(
                isolate,
                String__FlatContent::ToUC16Vector(subject),
                String__FlatContent::ToUC16Vector(pattern),
                index,
                flags,
                result_offsets_vector,
                result_offsets_vector_length,
                *no_gc,
            )
        }
    }

    pub unsafe fn AtomExec(
        isolate: *mut Isolate,
        re_data: DirectHandle<AtomRegExpData>,
        subject: DirectHandle<String_>,
        index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: i32,
    ) -> i32 {
        let res =
            Self::AtomExecRaw(isolate, re_data, subject, index, result_offsets_vector, result_offsets_vector_length);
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
    pub unsafe fn EnsureCompiledIrregexp(
        isolate: *mut Isolate,
        re_data: DirectHandle<IrRegExpData>,
        sample_subject: DirectHandle<String_>,
        is_one_byte: bool,
    ) -> bool {
        let has_bytecode =
            IrRegExpData::has_bytecode(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(), is_one_byte);
        let needs_initial_compilation =
            !IrRegExpData::has_code(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(), is_one_byte);
        // Recompile is needed when we're dealing with the first execution of the
        // regexp after the decision to tier up has been made. If the tiering up
        // strategy is not in use, this value is always false.
        // The has_bytecode check detects post-tier-up state: after successful
        // tier-up, bytecode is cleared, so MarkedForTierUp() && !has_bytecode &&
        // has_code means tier-up already completed. With tier_up_ticks=0 however,
        // tier-up is requested immediately before any compilation, so !has_bytecode
        // && needs_initial_compilation means we need to compile bytecode first.
        let needs_tier_up_compilation =
            IrRegExpData::MarkedForTierUp(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                && (has_bytecode || needs_initial_compilation);
        if !needs_initial_compilation && !needs_tier_up_compilation {
            return true;
        }
        if (*v8_flags.p()).regexp_assemble_from_bytecode.to_bool() && needs_tier_up_compilation {
            if Self::CompileIrregexpFromBytecode(isolate, re_data, sample_subject, is_one_byte) {
                return true;
            }
            // CompileIrregexpFromBytecode() itself doesn't throw exceptions, but in
            // case of eager tier-ups we call CompileIrregexpFromSource() which might
            // throw.
            if Isolate::has_exception(isolate) {
                return false;
            }
            // If Assembling from bytecode wasn't successful, we fall-through to the
            // old pipeline compiling everything from scratch.
            if FlagValues::trace_regexp_assembler.to_bool() {
                PrintF(c"JSRegExp object (data: %p) has unsupported bytecodes for assembling from bytecode. Falling back to re-compilation.\n".as_ptr(), rt::va!(HeapObject::ptr(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject) as *mut rt::c_void));
            }
        }
        // The compilation target is a kBytecode if we're interpreting all regexp
        // objects, or if we're using the tier-up strategy but the tier-up hasn't
        // happened yet. The compilation target is a kNative if we're using the
        // tier-up strategy and we need to recompile to tier-up, or if we're producing
        // native code for all regexp objects.
        let compilation_target: CompilationTarget =
            if IrRegExpData::ShouldProduceBytecode(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                compilation_target::kBytecode
            } else {
                compilation_target::kNative
            };
        Self::CompileIrregexpFromSource(isolate, re_data, sample_subject, is_one_byte, compilation_target)
    }

    pub unsafe fn CompileIrregexpFromSource(
        isolate: *mut Isolate,
        re_data: DirectHandle<IrRegExpData>,
        sample_subject: DirectHandle<String_>,
        is_one_byte: bool,
        compilation_target: CompilationTarget,
    ) -> bool {
        // Since we can't abort gracefully during compilation, check for sufficient
        // stack space (including the additional gap as used for Turbofan
        // compilation) here in advance.
        let check = StackLimitCheck::new(isolate);
        if StackLimitCheck::JsHasOverflowed(&raw const check, (kStackSpaceRequiredForCompilation * KB) as usize) {
            RegExp::ThrowRegExpException(
                isolate,
                DirectHandle::<RegExpData>::new_T_669::<IrRegExpData>(re_data),
                error::kAnalysisStackOverflow,
            );
            return false;
        }
        // Compile the RegExp.
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"CompileIrregexpFromSource".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(postpone, PostponeInterruptsScope);
        PostponeInterruptsScope::ctor(postpone, isolate, StackGuard::ALL_INTERRUPTS);
        let _postpone = rt::guard(postpone);
        let flags = JSRegExp::AsRegExpFlags(RegExpData::flags(
            re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const RegExpData,
        ));
        let mut original_source = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            RegExpData::original_source(
                re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const RegExpData
            ),
            isolate,
        );
        DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            RegExpData::escaped_source(
                re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const RegExpData
            ),
            isolate,
        );
        original_source = String_::Flatten_String__DirectHandle(isolate, original_source, allocation_type::kYoung);
        let mut compile_data = CompileData::new();
        if !Parser::ParseRegExpFromHeapString(isolate, zone, original_source, flags, &raw mut compile_data) {
            // Throw an exception if we fail to parse the pattern.
            // THIS SHOULD NOT HAPPEN. We already pre-parsed it successfully once.
            RegExp::ThrowRegExpException(
                isolate,
                DirectHandle::<RegExpData>::new_T_669::<IrRegExpData>(re_data),
                compile_data.error,
            );
            return false;
        }
        // The capture_count cannot change in any valid scenario. Prevent corrupted
        // pattern strings from generating invalid regexp code.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            compile_data.capture_count,
            IrRegExpData::capture_count(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"compile_data.capture_count == re_data->capture_count()");
        let can_be_zero_length =
            ((**(compile_data.tree as *const *const Tree_vtable)).min_match)(compile_data.tree) == 0;
        IrRegExpData::set_can_be_zero_length(
            re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            can_be_zero_length,
        );
        compile_data.compilation_target = compilation_target;
        let compilation_succeeded =
            Self::Compile(isolate, zone, &raw mut compile_data, flags, sample_subject, re_data, is_one_byte);
        if !compilation_succeeded {
            RegExp::ThrowRegExpException(
                isolate,
                DirectHandle::<RegExpData>::new_T_669::<IrRegExpData>(re_data),
                compile_data.error,
            );
            return false;
        }
        if compile_data.compilation_target == compilation_target::kNative {
            IrRegExpData::set_code(
                re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                is_one_byte,
                SbxCast_Code_TrustedObject_Tagged(
                    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<TrustedObject>(
                        compile_data.code.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            // Reset bytecode to uninitialized. In case we use tier-up we know that
            // tier-up has happened this way.
            IrRegExpData::clear_bytecode(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(), is_one_byte);
        } else {
            // Store code generated by compiler in bytecode and trampoline to
            // interpreter in code.
            IrRegExpData::set_bytecode(
                re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                is_one_byte,
                SbxCast_TrustedByteArray_7475(
                    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<TrustedObject>(
                        compile_data.code.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            let trampoline = DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::RegExpInterpreterTrampoline,
            ));
            IrRegExpData::set_code(
                re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                is_one_byte,
                trampoline.internal_op_deref_const_6bcd5(),
            );
        }
        let register_max =
            IrRegExpData::max_register_count(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if compile_data.register_count > register_max {
            IrRegExpData::set_max_register_count(
                re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                compile_data.register_count,
            );
        }
        true
    }
}

/// Create the correct assembler for the architecture.
pub unsafe fn CreateNativeMacroAssembler(
    isolate: *mut Isolate,
    zone: *mut Zone,
    is_one_byte: bool,
    output_register_count: i32,
) -> unique_ptr_RegExpMacroAssembler {
    let mut macro_assembler = unique_ptr_RegExpMacroAssembler::new_157();
    let _macro_assembler = rt::guard(&raw mut macro_assembler);
    let mode: RegExpMacroAssembler_Mode =
        if is_one_byte { RegExpMacroAssembler::LATIN1 } else { RegExpMacroAssembler::UC16 };
    let p_1 = rt::operator_new(size_of::<RegExpMacroAssemblerX64>()) as *mut RegExpMacroAssemblerX64;
    RegExpMacroAssemblerX64::ctor(p_1, isolate, zone, mode, output_register_count);
    unique_ptr_RegExpMacroAssembler::reset_RegExpMacroAssembler_ptr(
        &raw mut macro_assembler,
        p_1 as *mut RegExpMacroAssembler,
    );
    core::mem::forget(_macro_assembler);
    macro_assembler
}

pub unsafe fn SetBacktrackAndExperimentalFallback(
    macro_assembler: *mut RegExpMacroAssembler,
    re_data: DirectHandle<IrRegExpData>,
) {
    let mut backtrack_limit =
        IrRegExpData::backtrack_limit(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32;
    if (*v8_flags.p()).enable_experimental_regexp_engine_on_excessive_backtracks.to_bool()
        && IrRegExpData::is_linear_executable(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        if backtrack_limit == JSRegExp::kNoBacktrackLimit {
            backtrack_limit = (*v8_flags.p()).regexp_backtracks_before_fallback.to_u32();
        } else {
            backtrack_limit = backtrack_limit.min((*v8_flags.p()).regexp_backtracks_before_fallback.value());
        }
        IrRegExpData::set_backtrack_limit(
            re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            backtrack_limit as i32,
        );
        RegExpMacroAssembler::set_backtrack_limit(macro_assembler, backtrack_limit);
        RegExpMacroAssembler::set_can_fallback(macro_assembler, true);
    } else {
        RegExpMacroAssembler::set_backtrack_limit(macro_assembler, backtrack_limit);
        RegExpMacroAssembler::set_can_fallback(macro_assembler, false);
    }
}

impl RegExpImpl {
    pub unsafe fn CompileIrregexpFromBytecode(
        isolate: *mut Isolate,
        re_data: DirectHandle<IrRegExpData>,
        sample_subject: DirectHandle<String_>,
        is_one_byte: bool,
    ) -> bool {
        if !IrRegExpData::has_bytecode(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(), is_one_byte) {
            // This can only happen if we decided to immediately tier-up for long
            // subject strings or global mode. For this case we create bytecode and
            // immediately assemble JIT code from it.
            if !Self::CompileIrregexpFromSource(
                isolate,
                re_data,
                sample_subject,
                is_one_byte,
                compilation_target::kBytecode,
            ) {
                return false;
            }
        }
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"CompileIrregexpFromBytecode".as_ptr());
        let _zone = rt::guard(zone);
        let bytecode = DirectHandle::<TrustedByteArray>::internal_new_T_Isolate_ptr_439a9(
            IrRegExpData::bytecode(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(), is_one_byte),
            isolate,
        );
        let flags = JSRegExp::AsRegExpFlags(RegExpData::flags(
            re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const RegExpData,
        ));
        let output_register_count = JSRegExp::RegistersForCaptureCount(IrRegExpData::capture_count(
            re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let mut macro_assembler = CreateNativeMacroAssembler(isolate, zone, is_one_byte, output_register_count);
        let _macro_assembler = rt::guard(&raw mut macro_assembler);
        if IsGlobal(flags) {
            let mut mode = RegExpMacroAssembler::GLOBAL;
            if !IrRegExpData::can_be_zero_length(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                mode = RegExpMacroAssembler::GLOBAL_NO_ZERO_LENGTH_CHECK;
            } else if IsEitherUnicode(flags) {
                mode = RegExpMacroAssembler::GLOBAL_UNICODE;
            }
            let this_1 = macro_assembler.op_arrow();
            RegExpMacroAssembler::set_global_mode(this_1, mode);
        }
        SetBacktrackAndExperimentalFallback(macro_assembler.get(), re_data);
        rt::local!(code_gen, CodeGenerator);
        CodeGenerator::ctor(code_gen, isolate, macro_assembler.get(), bytecode);
        let _code_gen = rt::guard(code_gen);
        let result =
            CodeGenerator::Assemble(code_gen, DirectHandle::<RegExpData>::new_T_669::<IrRegExpData>(re_data), flags);
        if !result.Succeeded() {
            // We only expect unsupported bytecodes here if assembling failed.
            // This is an internal error, so we won't raise an exception.
            return false;
        }
        IrRegExpData::set_code(
            re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            is_one_byte,
            result.code().internal_op_deref_const_6bcd5(),
        );
        // Reset bytecode to uninitialized. In case we use tier-up we know that
        // tier-up has happened this way.
        IrRegExpData::clear_bytecode(re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(), is_one_byte);
        true
    }

    /// Prepares a JSRegExp object with Irregexp-specific data.
    pub unsafe fn IrregexpInitialize(
        isolate: *mut Isolate,
        re: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String_>,
        escaped_source: DirectHandle<String_>,
        flags: Flags<i32>,
        capture_count: i32,
        backtrack_limit: u32,
        bit_field: u32,
        named_captures: *mut ZoneVector<*mut Capture>,
    ) {
        let capture_name_map = RegExp::CreateCaptureNameMap(isolate, named_captures);
        // Initialize compiled code entries to null.
        Factory::SetRegExpIrregexpData(
            Isolate::factory(isolate),
            re,
            original_source,
            escaped_source,
            JSRegExp::AsJSRegExpFlags(flags),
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
    pub unsafe fn IrregexpPrepare(
        isolate: *mut Isolate,
        re_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String_>,
    ) -> i32 {
        // Check representation of the underlying storage.
        let is_one_byte = String_::IsOneByteRepresentationUnderneath(subject.internal_op_deref_const_6bcd5());
        if !Self::EnsureCompiledIrregexp(isolate, re_data, subject, is_one_byte) {
            return -1;
        }
        // Only reserve room for output captures. Internal registers are allocated by
        // the engine.
        JSRegExp::RegistersForCaptureCount(IrRegExpData::capture_count(
            re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ))
    }

    /// Execute a regular expression on the subject, starting from index.
    /// If matching succeeds, return the number of matches.  This can be larger
    /// than one in the case of global regular expressions.
    /// The captures and subcaptures are stored into the registers vector.
    /// If matching fails, returns RE_FAILURE.
    /// If execution fails, sets an exception and returns RE_EXCEPTION.
    pub unsafe fn IrregexpExecRaw(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<IrRegExpData>,
        subject: DirectHandle<String_>,
        index: i32,
        output: *mut i32,
        output_size: i32,
    ) -> i32 {
        let mut is_one_byte = String_::IsOneByteRepresentationUnderneath(subject.internal_op_deref_const_6bcd5());
        if !IrRegExpData::ShouldProduceBytecode(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            loop {
                Self::EnsureCompiledIrregexp(isolate, regexp_data, subject, is_one_byte);
                SynchronizationPointSupport::BlockIfRequested(
                    SynchronizationPointSupport::Get(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"IrregexpExecRaw_JIT".as_ptr(),
                        __size_: 19,
                        _of: std::marker::PhantomData,
                    },
                );
                // The stack is used to allocate registers for the compiled regexp code.
                // This means that in case of failure, the output registers array is left
                // untouched and contains the capture results from the previous successful
                // match.  We can use that to set the last match info lazily.
                let res = NativeRegExpMacroAssembler::Match(
                    regexp_data,
                    subject,
                    is_one_byte,
                    output,
                    output_size,
                    index,
                    isolate,
                );
                if res != NativeRegExpMacroAssembler::RETRY {
                    const { assert!(NativeRegExpMacroAssembler::SUCCESS == RegExp::RE_SUCCESS) };
                    const { assert!(NativeRegExpMacroAssembler::FAILURE == RegExp::RE_FAILURE) };
                    const { assert!(NativeRegExpMacroAssembler::EXCEPTION == RegExp::RE_EXCEPTION) };
                    return res;
                }
                // If result is RETRY, the string has changed representation, and we
                // must restart from scratch.
                // In this case, it means we must make sure we are prepared to handle
                // the, potentially, different subject (the string can switch between
                // being internal and external, and even between being Latin1 and
                // UC16, but the characters are always the same).
                is_one_byte = String_::IsOneByteRepresentationUnderneath(subject.internal_op_deref_const_6bcd5());
            }
        } else {
            loop {
                let result = IrregexpInterpreter::MatchForCallFromRuntime(
                    isolate,
                    regexp_data,
                    subject,
                    output,
                    output_size,
                    index,
                );
                const { assert!(IrregexpInterpreter::FAILURE == 0) };
                const { assert!(IrregexpInterpreter::SUCCESS == 1) };
                const { assert!(IrregexpInterpreter::FALLBACK_TO_EXPERIMENTAL < 0) };
                const { assert!(IrregexpInterpreter::EXCEPTION < 0) };
                const { assert!(IrregexpInterpreter::RETRY < 0) };
                if result >= IrregexpInterpreter::FAILURE {
                    return result;
                }
                if result == IrregexpInterpreter::RETRY {
                    // The string has changed representation, and we must restart the
                    // match. We need to reset the tier up to start over with compilation.
                    if (*v8_flags.p()).regexp_tier_up.to_bool() {
                        IrRegExpData::ResetLastTierUpTick(
                            regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        );
                    }
                    is_one_byte = String_::IsOneByteRepresentationUnderneath(subject.internal_op_deref_const_6bcd5());
                    Self::EnsureCompiledIrregexp(isolate, regexp_data, subject, is_one_byte);
                } else {
                    return result;
                }
            }
        }
    }

    /// Execute an Irregexp bytecode pattern. Returns the number of matches, or an
    /// empty handle in case of an exception.
    pub unsafe fn IrregexpExec(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<IrRegExpData>,
        mut subject: DirectHandle<String_>,
        previous_index: i32,
        result_offsets_vector: *mut i32,
        result_offsets_vector_length: u32,
    ) -> __Cr_optional_15d95<i32> {
        subject = String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung);
        let original_register_count = JSRegExp::RegistersForCaptureCount(IrRegExpData::capture_count(
            regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        // Maybe force early tier up:
        if (*v8_flags.p()).regexp_tier_up.to_bool() {
            if String_::length(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                >= JSRegExp::kTierUpForSubjectLengthValue as u32
            {
                // For very long subject strings, the regexp interpreter is currently much
                // slower than the jitted code execution. If the tier-up strategy is
                // turned on, we want to avoid this performance penalty so we eagerly
                // tier-up if the subject string length is equal or greater than the given
                // heuristic value.
                IrRegExpData::MarkTierUpForNextExec(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            } else if (original_register_count as u32) < result_offsets_vector_length {
                // Tier up because the interpreter doesn't do global execution.
                IrRegExpData::MarkTierUpForNextExec(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            }
        }
        let is_one_byte = String_::IsOneByteRepresentationUnderneath(subject.internal_op_deref_const_6bcd5());
        let had_code =
            IrRegExpData::has_code(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(), is_one_byte);
        let output_register_count = Self::IrregexpPrepare(isolate, regexp_data, subject);
        if output_register_count < 0 {
            return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        }
        // The call above is what fills in the filters, so this exec already passed
        // the builtin's check while they were still empty.  Check it here instead,
        // so that the exec which compiles rejects like every later one.
        if !had_code
            && IrRegExpData::has_code(regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(), is_one_byte)
        {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let mut content = rt::room!(String__FlatContent);
            String_::GetFlatContent(
                &raw mut content,
                subject.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw const no_gc,
            );
            if String__FlatContent::IsOneByte(&raw const content)
                && RegExpData::QuickCheckRejects(
                    regexp_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const RegExpData,
                    String__FlatContent::ToOneByteVector(&raw const content),
                    previous_index,
                )
            {
                return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(0);
            }
        }
        // TODO(jgruber): Consider changing these into DCHECKs once we're convinced
        // the conditions hold.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(original_register_count, output_register_count);
        rt::check!(_cmp, V8_Fatal, c"original_register_count == output_register_count");
        let _cmp = CmpLEImpl_u32_u32(output_register_count as u32, result_offsets_vector_length);
        rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(output_register_count) <= result_offsets_vector_length");
        rt::local!(stack_scope, StackScope);
        StackScope::ctor(stack_scope, isolate);
        let _stack_scope = rt::guard(stack_scope);
        let res = Self::IrregexpExecRaw(
            isolate,
            regexp_data,
            subject,
            previous_index,
            result_offsets_vector,
            result_offsets_vector_length as i32,
        );
        if res >= RegExp::RE_SUCCESS {
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(res)
        } else if res == RegExp::RE_FALLBACK_TO_EXPERIMENTAL {
            ExperimentalRegExp::OneshotExec(
                isolate,
                regexp_data,
                subject,
                previous_index,
                result_offsets_vector,
                result_offsets_vector_length,
            )
        } else if res == RegExp::RE_EXCEPTION {
            __Cr_optional_15d95::<i32>::__Cr_new_fc009()
        } else {
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(0)
        }
    }

    /// Returns true on success, false on failure.
    pub unsafe fn Compile(
        isolate: *mut Isolate,
        zone: *mut Zone,
        data: *mut CompileData,
        flags: Flags<i32>,
        mut sample_subject: DirectHandle<String_>,
        re_data: DirectHandle<IrRegExpData>,
        is_one_byte: bool,
    ) -> bool {
        if JSRegExp::RegistersForCaptureCount((*data).capture_count) > RegExpMacroAssembler::kMaxRegisterCount {
            (*data).error = error::kTooLarge;
            return false;
        }
        rt::local!(compiler, Compiler);
        Compiler::ctor(compiler, isolate, zone, (*data).capture_count, flags, is_one_byte);
        if Compiler::optimize(compiler) {
            Compiler::set_optimize(
                compiler,
                String_::length(
                    RegExpData::original_source(
                        re_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const RegExpData
                    )
                    .op_arrow(),
                ) <= RegExp::kMaxOptimizedPatternLength as u32,
            );
        }
        // Sample some characters from the middle of the string.
        sample_subject = String_::Flatten_String__DirectHandle(isolate, sample_subject, allocation_type::kYoung);
        let start: u32;
        let end: u32;
        if String_::length(sample_subject.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            > RegExpImpl_Compile_kSampleSize as u32
        {
            start = String_::length(sample_subject.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .wrapping_sub(RegExpImpl_Compile_kSampleSize as u32)
                / 2;
            end = start.wrapping_add(RegExpImpl_Compile_kSampleSize as u32);
        } else {
            start = 0;
            end = String_::length(sample_subject.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        }
        for i in start..end {
            FrequencyCollator::CountCharacter(
                Compiler::frequency_collator(compiler),
                String_::Get(sample_subject.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i) as i32,
            );
        }
        (*data).node = Compiler::PreprocessRegExp(compiler, data, is_one_byte);
        if (*data).error != error::kNone {
            return false;
        }
        (*data).error = AnalyzeRegExp(isolate, is_one_byte, (*data).node);
        if (*data).error != error::kNone {
            return false;
        }
        let mut macro_assembler = unique_ptr_RegExpMacroAssembler::new_157();
        let _macro_assembler = rt::guard(&raw mut macro_assembler);
        if (*data).compilation_target == compilation_target::kNative {
            // Native regexp implementation.
            let output_register_count = JSRegExp::RegistersForCaptureCount((*data).capture_count);
            unique_ptr_RegExpMacroAssembler::op_assign_unique_ptr_RegExpMacroAssembler_ref(
                &raw mut macro_assembler,
                &mut rt::scoped(CreateNativeMacroAssembler(isolate, zone, is_one_byte, output_register_count)).0,
            );
        } else {
            // Interpreted regexp implementation.
            let p_1 = rt::operator_new(size_of::<BytecodeGenerator>()) as *mut BytecodeGenerator;
            BytecodeGenerator::ctor(
                p_1,
                isolate,
                zone,
                if is_one_byte { RegExpMacroAssembler::LATIN1 } else { RegExpMacroAssembler::UC16 },
            );
            unique_ptr_RegExpMacroAssembler::reset_RegExpMacroAssembler_ptr(
                &raw mut macro_assembler,
                p_1 as *mut RegExpMacroAssembler,
            );
        }
        SetBacktrackAndExperimentalFallback(macro_assembler.get(), re_data);
        // Inserted here, instead of in Assembler, because it depends on information
        // in the AST that isn't replicated in the Node structure.
        let is_end_anchored: bool = ((**((*data).tree as *const *const Tree_vtable)).IsCertainlyAnchoredAtEnd)(
            (*data).tree,
            Node::kRecursionBudget,
        );
        let is_start_anchored: bool = ((**((*data).tree as *const *const Tree_vtable)).IsCertainlyAnchoredAtStart)(
            (*data).tree,
            Node::kRecursionBudget,
        );
        let max_length: i32 = ((**((*data).tree as *const *const Tree_vtable)).max_match)((*data).tree);
        if is_end_anchored
            && !is_start_anchored
            && !IsSticky(flags)
            && max_length < RegExpImpl_Compile_kMaxBacksearchLimit
        {
            let this_2 = macro_assembler.op_arrow();
            ((**(this_2 as *const *const RegExpMacroAssembler_vtable)).SetCurrentPositionFromEnd)(this_2, max_length);
        }
        if IsGlobal(flags) {
            let mut mode = RegExpMacroAssembler::GLOBAL;
            if ((**((*data).tree as *const *const Tree_vtable)).min_match)((*data).tree) > 0 {
                mode = RegExpMacroAssembler::GLOBAL_NO_ZERO_LENGTH_CHECK;
            } else if IsEitherUnicode(flags) {
                mode = RegExpMacroAssembler::GLOBAL_UNICODE;
            }
            let this_3 = macro_assembler.op_arrow();
            RegExpMacroAssembler::set_global_mode(this_3, mode);
        }
        let result = Compiler::Assemble(
            compiler,
            isolate,
            macro_assembler.get(),
            (*data).node,
            (*data).capture_count,
            DirectHandle::<RegExpData>::new_T_669::<IrRegExpData>(re_data),
        );
        // Code / bytecode printing.
        if result.error != error::kNone {
            (*data).error = result.error;
        }
        (*data).code = result.code;
        (*data).register_count = result.num_registers;
        Compiler_CompilationResult::Succeeded(&raw const result)
    }
}

/// Sample some characters from the middle of the string.
pub const RegExpImpl_Compile_kSampleSize: i32 = 128;

pub const RegExpImpl_Compile_kMaxBacksearchLimit: i32 = 1024;

impl GlobalExecRunner {
    pub unsafe fn ctor(
        this: *mut Self,
        regexp_data: DirectHandle<RegExpData>,
        subject: DirectHandle<String_>,
        isolate: *mut Isolate,
    ) {
        ResultVectorScope::ctor(&raw mut (*this).result_vector_scope_, isolate);
        (*this).num_matches_ = 0;
        (*this).current_match_index_ = 0;
        (*this).registers_per_match_ = 0;
        (*this).register_array_ = std::ptr::null_mut::<i32>();
        (*this).register_array_size_ = 0;
        (*this).regexp_data_ = regexp_data;
        (*this).subject_ = subject;
        (*this).isolate_ = isolate;
        match RegExpData::type_tag((*this).regexp_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            reg_exp_data_type::ATOM => {
                (*this).registers_per_match_ = JSRegExp::kAtomRegisterCount;
                (*this).register_array_size_ = Isolate::kJSRegexpStaticOffsetsVectorSize;
            }
            reg_exp_data_type::IRREGEXP => {
                (*this).registers_per_match_ = RegExpImpl::IrregexpPrepare(
                    (*this).isolate_,
                    internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                        (*this).regexp_data_,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).subject_,
                );
                if (*this).registers_per_match_ < 0 {
                    (*this).num_matches_ = -1; // Signal exception.
                    return;
                }
                if IrRegExpData::ShouldProduceBytecode(
                    internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                        (*this).regexp_data_,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                ) {
                    // Global loop in interpreted regexp is not implemented.  We choose the
                    // size of the offsets vector so that it can only store one match.
                    (*this).register_array_size_ = (*this).registers_per_match_;
                } else {
                    (*this).register_array_size_ =
                        (*this).registers_per_match_.max(Isolate::kJSRegexpStaticOffsetsVectorSize);
                }
            }
            reg_exp_data_type::EXPERIMENTAL => {
                if !ExperimentalRegExp::IsCompiled(
                    internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                        (*this).regexp_data_,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                ) && !ExperimentalRegExp::Compile(
                    (*this).isolate_,
                    internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                        (*this).regexp_data_,
                        SourceLocation::CurrentIfDebug(),
                    ),
                ) {
                    (*this).num_matches_ = -1; // Signal exception.
                    return;
                }
                (*this).registers_per_match_ = JSRegExp::RegistersForCaptureCount(IrRegExpData::capture_count(
                    internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                        (*this).regexp_data_,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                ));
                (*this).register_array_size_ =
                    (*this).registers_per_match_.max(Isolate::kJSRegexpStaticOffsetsVectorSize);
            }
            _ => {}
        }
        // Cache the result vector location.

        (*this).register_array_ =
            ResultVectorScope::Initialize(&raw mut (*this).result_vector_scope_, (*this).register_array_size_);
        // Set state so that fetching the results the first time triggers a call
        // to the compiled regexp.
        (*this).current_match_index_ = Self::max_matches(this).wrapping_sub(1);
        (*this).num_matches_ = Self::max_matches(this);
        let last_match = (*this)
            .register_array_
            .offset((*this).current_match_index_.wrapping_mul((*this).registers_per_match_) as isize);
        *last_match.add(0) = -1;
        *last_match.add(1) = 0;
    }

    pub unsafe fn AdvanceZeroLength(this: *const Self, last_index: i32) -> i32 {
        if IsEitherUnicode(JSRegExp::AsRegExpFlags(RegExpData::flags(
            (*this).regexp_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ))) && (last_index.wrapping_add(1) as u32)
            < String_::length((*this).subject_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && Utf16::IsLeadSurrogate(String_::Get(
                (*this).subject_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                last_index as u32,
            ) as i32)
            && Utf16::IsTrailSurrogate(String_::Get(
                (*this).subject_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
    pub unsafe fn FetchNext(this: *mut Self) -> *mut i32 {
        (*this).current_match_index_ = (*this).current_match_index_.wrapping_add(1);
        if (*this).current_match_index_ >= (*this).num_matches_ {
            // Current batch of results exhausted.
            // Fail if last batch was not even fully filled.
            if (*this).num_matches_ < Self::max_matches(this) {
                (*this).num_matches_ = 0; // Signal failed match.
                return std::ptr::null_mut::<i32>();
            }
            let last_match =
                (*this)
                    .register_array_
                    .offset((*this).current_match_index_.wrapping_sub(1).wrapping_mul((*this).registers_per_match_)
                        as isize);
            let mut last_end_index = *last_match.add(1);
            match RegExpData::type_tag((*this).regexp_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                reg_exp_data_type::ATOM => {
                    (*this).num_matches_ = RegExpImpl::AtomExecRaw(
                        (*this).isolate_,
                        internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, AtomRegExpData>(
                            (*this).regexp_data_,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        (*this).subject_,
                        last_end_index,
                        (*this).register_array_,
                        (*this).register_array_size_,
                    );
                }
                reg_exp_data_type::EXPERIMENTAL => {
                    (*this).num_matches_ = ExperimentalRegExp::ExecRaw(
                        (*this).isolate_,
                        RegExp::kFromRuntime,
                        internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                            (*this).regexp_data_,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .internal_op_deref_const_6bcd5(),
                        (*this).subject_.internal_op_deref_const_6bcd5(),
                        (*this).register_array_,
                        (*this).register_array_size_,
                        last_end_index,
                    );
                }
                reg_exp_data_type::IRREGEXP => {
                    let last_start_index = *last_match.add(0);
                    if last_start_index == last_end_index {
                        // Zero-length match. Advance by one code point.
                        last_end_index = Self::AdvanceZeroLength(this, last_end_index);
                    }
                    if last_end_index as u32
                        > String_::length((*this).subject_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    {
                        (*this).num_matches_ = 0; // Signal failed match.
                        return std::ptr::null_mut::<i32>();
                    }
                    (*this).num_matches_ = RegExpImpl::IrregexpExecRaw(
                        (*this).isolate_,
                        internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                            (*this).regexp_data_,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        (*this).subject_,
                        last_end_index,
                        (*this).register_array_,
                        (*this).register_array_size_,
                    );
                }
                _ => {}
            }
            // Fall back to experimental engine if needed and possible.
            if (*this).num_matches_ == RegExp::kInternalRegExpFallbackToExperimental {
                (*this).num_matches_ = ExperimentalRegExp::OneshotExecRaw(
                    (*this).isolate_,
                    internal_TrustedCast_T_SourceLocation_390_5e17d::<RegExpData, IrRegExpData>(
                        (*this).regexp_data_,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).subject_,
                    (*this).register_array_,
                    (*this).register_array_size_,
                    last_end_index,
                );
            }
            if (*this).num_matches_ <= 0 {
                return std::ptr::null_mut::<i32>();
            }
            // Number of matches can't exceed maximum matches.
            // This check is enough to prevent OOB accesses to register_array_ in the
            // else branch below, since current_match_index < num_matches_ in this
            // branch, it follows that current_match_index < max_matches(). And since
            // max_matches() = register_array_size_ / registers_per_match it follows
            // that current_match_index * registers_per_match_ < register_array_size_.
            let _cmp = CmpLEImpl_i32_i32((*this).num_matches_, Self::max_matches(this));
            rt::check!(_cmp, V8_Fatal, c"num_matches_ <= max_matches()");
            (*this).current_match_index_ = 0;
            (*this).register_array_
        } else {
            (*this)
                .register_array_
                .offset((*this).current_match_index_.wrapping_mul((*this).registers_per_match_) as isize)
        }
    }

    pub unsafe fn LastSuccessfulMatch(this: *const Self) -> *mut i32 {
        let mut index = (*this).current_match_index_.wrapping_mul((*this).registers_per_match_);
        if (*this).num_matches_ == 0 {
            // After a failed match we shift back by one result.
            index = index.wrapping_sub((*this).registers_per_match_);
        }
        (*this).register_array_.offset(index as isize)
    }
}

/// The split cache is by far the largest of the regexp caches, so it is
/// allocated on first use rather than deserialized into every isolate. Enter is
/// the only place that has to materialize it: a lookup cannot hit before
/// something was entered, so it just misses.
pub unsafe fn EnsureRegExpSplitCache(isolate: *mut Isolate) -> DirectHandle<FixedArray> {
    let mut cache =
        DirectHandle::<FixedArray>::internal_new_T_674_f08ef(Factory::regexp_split_cache(Isolate::factory(isolate)));
    if cache
        .internal_op_deref_const_6bcd5()
        .base
        .base
        .op_ne::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array().base.base.base)
    {
        return cache;
    }
    cache = FactoryBase::<Factory>::internal_NewFixedArrayWithZeroes_u32_AllocationType_5042a(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ResultsCache::kRegExpSplitResultsCacheSize as u32,
        allocation_type::kOld,
    );
    Heap::SetRegExpSplitCache(Isolate::heap(isolate), cache.internal_op_deref_const_6bcd5());
    cache
}

impl ResultsCache {
    /// Attempt to retrieve a cached result.  On failure, 0 is returned as a Smi.
    /// On success, the returned result is guaranteed to be a COW-array.
    pub unsafe fn Lookup(
        heap: *mut Heap,
        key_string: internal_Tagged_c3d49<String_>,
        key_pattern: Tagged_Object,
        last_match_cache: *mut internal_Tagged_c3d49<FixedArray>,
        type_: ResultsCache_ResultsCacheType,
    ) -> Tagged_Object {
        if !(*v8_flags.p()).regexp_results_cache.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
        let mut cache = <internal_Tagged_c3d49<FixedArray>>::new();
        if !IsInternalizedString_Tagged_HeapObject(key_string.base) {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
        match type_ {
            Self::STRING_SPLIT_SUBSTRINGS => {
                if !IsInternalizedString(key_pattern) {
                    return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
                }
                cache = Heap::string_split_cache(heap);
            }
            Self::REGEXP_SPLIT_SUBSTRINGS => {
                cache = Heap::regexp_split_cache(heap);
                if cache.base.base.op_eq::<1>(ReadOnlyRoots::new(heap).empty_fixed_array().base.base.base) {
                    return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
                }
            }
            Self::REGEXP_MULTIPLE_INDICES => {
                cache = Heap::regexp_multiple_cache(heap);
            }
            _ => {}
        }
        let cache_size = Self::SizeForType(type_);
        let hash = Name::hash(key_string.op_arrow() as *const Name);
        let mut index = (hash as i32 & cache_size.wrapping_sub(1) & !(Self::kArrayEntriesPerCacheEntry - 1)) as u32;
        if <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            cache.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            index.wrapping_add(Self::kStringOffset as u32),
        )
        .base
        .op_ne::<1>(key_string.base.base)
            || <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                cache.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(Self::kPatternOffset as u32),
            )
            .base
            .op_ne::<1>(key_pattern.base)
        {
            index = ((index as i32).wrapping_add(Self::kArrayEntriesPerCacheEntry) & cache_size.wrapping_sub(1)) as u32;
            if <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                cache.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(Self::kStringOffset as u32),
            )
            .base
            .op_ne::<1>(key_string.base.base)
                || <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    cache.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    index.wrapping_add(Self::kPatternOffset as u32),
                )
                .base
                .op_ne::<1>(key_pattern.base)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
            }
        }
        *last_match_cache = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                cache.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(Self::kLastMatchOffset as u32),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            cache.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            index.wrapping_add(Self::kArrayOffset as u32),
        )
    }

    /// Attempt to add value_array to the cache specified by type.  On success,
    /// value_array is turned into a COW-array.
    pub unsafe fn Enter(
        isolate: *mut Isolate,
        key_string: DirectHandle<String_>,
        key_pattern: DirectHandle<Object>,
        value_array: DirectHandle<FixedArray>,
        last_match_cache: DirectHandle<FixedArray>,
        type_: ResultsCache_ResultsCacheType,
    ) {
        if !(*v8_flags.p()).regexp_results_cache.to_bool() {
            return;
        }
        let factory = Isolate::factory(isolate);
        let mut cache = DirectHandle::<FixedArray>::new();
        if !IsInternalizedString_Tagged_HeapObject(key_string.internal_op_deref_const_6bcd5().base) {
            return;
        }
        match type_ {
            Self::STRING_SPLIT_SUBSTRINGS => {
                if !IsInternalizedString(key_pattern.internal_op_deref_const_1a7e3()) {
                    return;
                }
                cache = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(Factory::string_split_cache(factory));
            }
            Self::REGEXP_SPLIT_SUBSTRINGS => {
                cache = EnsureRegExpSplitCache(isolate);
            }
            Self::REGEXP_MULTIPLE_INDICES => {
                cache = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(Factory::regexp_multiple_cache(factory));
            }
            _ => {}
        }
        let cache_size = Self::SizeForType(type_);
        let hash = Name::hash(key_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name);
        let index = (hash as i32 & cache_size.wrapping_sub(1) & !(Self::kArrayEntriesPerCacheEntry - 1)) as u32;
        if <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            index.wrapping_add(Self::kStringOffset as u32),
        )
        .base
        .op_eq::<1>(Smi::zero().base)
        {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(Self::kStringOffset as u32),
                Tagged_Object::new_TaggedImpl_1_usize(key_string.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(Self::kPatternOffset as u32),
                key_pattern.internal_op_deref_const_1a7e3(),
                kDefaultMode,
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(Self::kArrayOffset as u32),
                Tagged_Object::new_TaggedImpl_1_usize(value_array.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(Self::kLastMatchOffset as u32),
                Tagged_Object::new_TaggedImpl_1_usize(last_match_cache.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
        } else {
            let index2 =
                ((index as i32).wrapping_add(Self::kArrayEntriesPerCacheEntry) & cache_size.wrapping_sub(1)) as u32;
            if <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                index2.wrapping_add(Self::kStringOffset as u32),
            )
            .base
            .op_eq::<1>(Smi::zero().base)
            {
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::kStringOffset as u32),
                    Tagged_Object::new_TaggedImpl_1_usize(key_string.internal_op_deref_const_6bcd5().base.base),
                    kDefaultMode,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::kPatternOffset as u32),
                    key_pattern.internal_op_deref_const_1a7e3(),
                    kDefaultMode,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::kArrayOffset as u32),
                    Tagged_Object::new_TaggedImpl_1_usize(value_array.internal_op_deref_const_6bcd5().base.base),
                    kDefaultMode,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::kLastMatchOffset as u32),
                    Tagged_Object::new_TaggedImpl_1_usize(last_match_cache.internal_op_deref_const_6bcd5().base.base),
                    kDefaultMode,
                );
            } else {
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::kStringOffset as u32),
                    Smi::zero(),
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::kPatternOffset as u32),
                    Smi::zero(),
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::kArrayOffset as u32),
                    Smi::zero(),
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    index2.wrapping_add(Self::kLastMatchOffset as u32),
                    Smi::zero(),
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    index.wrapping_add(Self::kStringOffset as u32),
                    Tagged_Object::new_TaggedImpl_1_usize(key_string.internal_op_deref_const_6bcd5().base.base),
                    kDefaultMode,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    index.wrapping_add(Self::kPatternOffset as u32),
                    key_pattern.internal_op_deref_const_1a7e3(),
                    kDefaultMode,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    index.wrapping_add(Self::kArrayOffset as u32),
                    Tagged_Object::new_TaggedImpl_1_usize(value_array.internal_op_deref_const_6bcd5().base.base),
                    kDefaultMode,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    index.wrapping_add(Self::kLastMatchOffset as u32),
                    Tagged_Object::new_TaggedImpl_1_usize(last_match_cache.internal_op_deref_const_6bcd5().base.base),
                    kDefaultMode,
                );
            }
        }
        // If the array is a reasonably short list of substrings, convert it into a
        // list of internalized strings.
        let value_array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            value_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        if type_ == Self::STRING_SPLIT_SUBSTRINGS && value_array_len < 100 {
            for i in 0..value_array_len {
                let str_ = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                            value_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase<FixedArray, Object>,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                let internalized_str = Factory::InternalizeString_String__DirectHandle_String_(factory, str_);
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    value_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    Tagged_Object::new_TaggedImpl_1_usize(internalized_str.internal_op_deref_const_6bcd5().base.base),
                    kDefaultMode,
                );
            }
        }
        // Convert backing store to a copy-on-write array.
        HeapObject::set_map_no_write_barrier(
            value_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            isolate,
            <internal_Tagged_c3d49<Map>>::internal_new_T_768_ad19d::<Map>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map(),
            ),
            kRelaxedStore,
        );
    }

    /// Enter, for generated code. {raw_pattern} is a JSRegExp, keyed on its
    /// RegExpData wrapper; {raw_value_array} a JSArray, cached by its elements.
    /// Does not allocate.
    pub unsafe fn EnterRaw(
        isolate: *mut Isolate,
        raw_key_string: usize,
        raw_pattern: usize,
        raw_value_array: usize,
        raw_last_match_cache: usize,
    ) -> usize {
        // Entering may allocate the cache, and allocation is allowed in a fast C
        // call, so every argument has to be handlified before that can happen.
        let _scope = rt::scoped(HandleScope::new(isolate));
        let key_string = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                Tagged_Object::new_usize(raw_key_string),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let pattern = DirectHandle::<JSRegExp>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSRegExp>(
                Tagged_Object::new_usize(raw_pattern),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let value_array = DirectHandle::<JSArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSArray>(
                Tagged_Object::new_usize(raw_value_array),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let last_match_cache = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                Tagged_Object::new_usize(raw_last_match_cache),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        // The elements are cached as-is, so they must hold exactly the split parts.
        // ToJSArray has already shrunk to fit, so no trimming is needed here.
        let elements = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                JSObject::elements(value_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        Self::Enter(
            isolate,
            key_string,
            DirectHandle::<Object>::new_T_669::<RegExpDataWrapper>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
                RegExpDataWrapper,
            >(
                RegExpData::wrapper(
                    JSRegExp::data(
                        pattern.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    )
                    .op_arrow(),
                ),
                isolate,
            )),
            elements,
            last_match_cache,
            Self::REGEXP_SPLIT_SUBSTRINGS,
        );
        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base.ptr()
    }

    pub unsafe fn Clear(cache: internal_Tagged_c3d49<FixedArray>) {
        let mut i: i32 = 0;
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            cache.op_arrow() as *const FixedArrayBase,
        )) as i32;
        while i < length {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                cache.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                Smi::zero(),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl ResultsCache_MatchGlobalAtom {
    pub unsafe fn TryInsert(
        isolate: *mut Isolate,
        subject: internal_Tagged_c3d49<String_>,
        pattern: internal_Tagged_c3d49<String_>,
        number_of_matches: u32,
        last_match_index: i32,
    ) {
        if !IsSlicedString_Tagged_HeapObject(subject.base) {
            return;
        }
        let cache = Heap::regexp_match_global_atom_cache(Isolate::heap(isolate));
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            cache.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::kSubjectIndex as u32,
            Tagged_Object::new_TaggedImpl_1_usize(subject.base.base),
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            cache.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::kPatternIndex as u32,
            Tagged_Object::new_TaggedImpl_1_usize(pattern.base.base),
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            cache.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::kNumberOfMatchesIndex as u32,
            Smi::FromUInt(number_of_matches),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            cache.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::kLastMatchIndexIndex as u32,
            Smi::FromInt(last_match_index),
        );
    }

    pub unsafe fn TryGet(
        isolate: *mut Isolate,
        subject: internal_Tagged_c3d49<String_>,
        pattern: internal_Tagged_c3d49<String_>,
        number_of_matches_out: *mut u32,
        last_match_index_out: *mut i32,
    ) -> bool {
        let cache = Heap::regexp_match_global_atom_cache(Isolate::heap(isolate));
        if !IsSlicedString_Tagged_HeapObject(subject.base) {
            return false;
        }
        if pattern.base.base.op_ne::<1>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                cache.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                Self::kPatternIndex as u32,
            )
            .base,
        ) {
            return false;
        }
        // Here we are looking for a subject slice that 1. starts at the same point
        // and 2. is of equal length or longer than the cached subject slice.
        let sliced_subject = internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
            subject,
            SourceLocation::CurrentIfDebug(),
        );
        let cached_subject_object = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            cache.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            Self::kSubjectIndex as u32,
        );
        if !Is_SlicedString_Object(cached_subject_object) {
            // Note while we insert only sliced strings, they may be converted into
            // other kinds, e.g. during GC or internalization.
            Self::Clear(Isolate::heap(isolate));
            return false;
        }
        let cached_subject = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SlicedString>(
            cached_subject_object,
            SourceLocation::CurrentIfDebug(),
        );
        if SlicedString::parent(cached_subject.op_arrow())
            .base
            .base
            .op_ne::<1>(SlicedString::parent(sliced_subject.op_arrow()).base.base)
        {
            return false;
        }
        if SlicedString::offset(cached_subject.op_arrow()) != SlicedString::offset(sliced_subject.op_arrow()) {
            return false;
        }
        if String_::length(cached_subject.op_arrow() as *const String_)
            > String_::length(sliced_subject.op_arrow() as *const String_)
        {
            return false;
        }
        *number_of_matches_out = Smi::ToUInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            cache.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            Self::kNumberOfMatchesIndex as u32,
        ));
        *last_match_index_out = Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            cache.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            Self::kLastMatchIndexIndex as u32,
        ));
        true
    }

    pub unsafe fn Clear(heap: *mut Heap) {
        Relaxed_MemsetTagged_CompressedObjectSlot(
            <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfFirstElement_const_04709(
                Heap::regexp_match_global_atom_cache(heap).op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            )
            .base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            Self::kSize as usize,
        );
    }
}

// clang-format on

pub unsafe fn op_shl(os: *mut ostream, flags: Flags<i32>) -> *mut ostream {
    if base_op_and_T_T_10d27(flags, flag::kHasIndices).to_i32() != 0 {
        op_shl_char_traits_i8(os, b'd' as i8);
    }
    if base_op_and_T_T_10d27(flags, flag::kGlobal).to_i32() != 0 {
        op_shl_char_traits_i8(os, b'g' as i8);
    }
    if base_op_and_T_T_10d27(flags, flag::kIgnoreCase).to_i32() != 0 {
        op_shl_char_traits_i8(os, b'i' as i8);
    }
    if base_op_and_T_T_10d27(flags, flag::kLinear).to_i32() != 0 {
        op_shl_char_traits_i8(os, b'l' as i8);
    }
    if base_op_and_T_T_10d27(flags, flag::kMultiline).to_i32() != 0 {
        op_shl_char_traits_i8(os, b'm' as i8);
    }
    if base_op_and_T_T_10d27(flags, flag::kDotAll).to_i32() != 0 {
        op_shl_char_traits_i8(os, b's' as i8);
    }
    if base_op_and_T_T_10d27(flags, flag::kUnicode).to_i32() != 0 {
        op_shl_char_traits_i8(os, b'u' as i8);
    }
    if base_op_and_T_T_10d27(flags, flag::kUnicodeSets).to_i32() != 0 {
        op_shl_char_traits_i8(os, b'v' as i8);
    }
    if base_op_and_T_T_10d27(flags, flag::kSticky).to_i32() != 0 {
        op_shl_char_traits_i8(os, b'y' as i8);
    }
    os
}

pub type CompilationTarget = i32;
pub mod compilation_target {
    pub const kBytecode: i32 = 0;
    pub const kNative: i32 = 1;
}

/// TODO(jgruber): Do not expose in regexp.h.
/// TODO(jgruber): Consider splitting between ParseData and CompileData.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileData {
    /// The parsed AST as produced by the Parser.
    pub tree: *mut Tree,
    /// The compiled Node graph as produced by Tree::ToNode methods.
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
            tree: std::ptr::null_mut::<Tree>(),
            node: std::ptr::null_mut::<Node>(),
            code: DirectHandle::<Object>::new(),
            simple: true,
            contains_anchor: false,
            named_captures: std::ptr::null_mut::<ZoneVector<*mut Capture>>(),
            error: error::kNone,
            error_pos: 0,
            capture_count: 0,
            register_count: 0,
            compilation_target: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExp {
    pub _empty: u8,
}

pub type RegExp_CallOrigin = i32;
impl RegExp {
    pub const kFromRuntime: RegExp_CallOrigin = 0;
    pub const kFromJs: RegExp_CallOrigin = 1;

    /// Integral return values used throughout regexp code layers.
    pub const kInternalRegExpFailure: i32 = 0;

    pub const kInternalRegExpSuccess: i32 = 1;

    pub const kInternalRegExpException: i32 = -1;

    pub const kInternalRegExpRetry: i32 = -2;

    pub const kInternalRegExpFallbackToExperimental: i32 = -3;

    pub const kInternalRegExpSmallestResult: i32 = -3;
}

pub type RegExp_IrregexpResult = i32;
impl RegExp {
    pub const RE_FAILURE: RegExp_IrregexpResult = Self::kInternalRegExpFailure;
    pub const RE_SUCCESS: RegExp_IrregexpResult = Self::kInternalRegExpSuccess;
    pub const RE_EXCEPTION: RegExp_IrregexpResult = Self::kInternalRegExpException;
    pub const RE_RETRY: RegExp_IrregexpResult = Self::kInternalRegExpRetry;
    pub const RE_FALLBACK_TO_EXPERIMENTAL: RegExp_IrregexpResult = Self::kInternalRegExpFallbackToExperimental;

    pub const kMaxOptimizedPatternLength: i32 = 20 * KB;
}

/// Uses a special global mode of irregexp-generated code to perform a global
/// search and return multiple results at once. As such, this is essentially an
/// iterator over multiple results (retrieved batch-wise in advance).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalExecRunner {
    pub result_vector_scope_: ResultVectorScope,
    pub num_matches_: i32,
    pub current_match_index_: i32,
    pub registers_per_match_: i32,
    /// Pointer to the last set of captures.
    pub register_array_: *mut i32,
    pub register_array_size_: i32,
    pub regexp_data_: DirectHandle<RegExpData>,
    pub subject_: DirectHandle<String_>,
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for GlobalExecRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalExecRunner) { GlobalExecRunner::dtor(this) }
}

impl GlobalExecRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ResultVectorScope::dtor(&raw mut (*this).result_vector_scope_); }

    #[inline]
    pub unsafe fn HasException(this: *const Self) -> bool { (*this).num_matches_ < 0 }

    #[inline]
    pub unsafe fn max_matches(this: *const Self) -> i32 {
        rt::div((*this).register_array_size_, (*this).registers_per_match_)
    }
}

/// Caches results for specific regexp queries on the isolate. At the time of
/// writing, this is used during global calls to RegExp.prototype.exec and
/// @@split.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResultsCache {
    pub _empty: u8,
}

pub type ResultsCache_ResultsCacheType = u32;
impl ResultsCache {
    pub const REGEXP_MULTIPLE_INDICES: ResultsCache_ResultsCacheType = 0;
    pub const STRING_SPLIT_SUBSTRINGS: ResultsCache_ResultsCacheType = 1;
    pub const REGEXP_SPLIT_SUBSTRINGS: ResultsCache_ResultsCacheType = 2;

    pub const kRegExpResultsCacheSize: i32 = 0x100;

    /// Splits reuse many more distinct (subject, pattern) pairs than the other
    /// cache types.
    pub const kRegExpSplitResultsCacheSize: i32 = 0x400;

    pub const kStringOffset: i32 = 0;

    pub const kPatternOffset: i32 = 1;

    pub const kArrayOffset: i32 = 2;

    pub const kLastMatchOffset: i32 = 3;

    pub const kArrayEntriesPerCacheEntry: i32 = 4;

    #[inline]
    pub unsafe fn SizeForType(type_: ResultsCache_ResultsCacheType) -> i32 {
        match type_ {
            Self::REGEXP_SPLIT_SUBSTRINGS => return Self::kRegExpSplitResultsCacheSize,
            Self::REGEXP_MULTIPLE_INDICES | Self::STRING_SPLIT_SUBSTRINGS => return Self::kRegExpResultsCacheSize,
            _ => {}
        }
        rt::unreachable()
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
pub struct ResultsCache_MatchGlobalAtom {
    pub _empty: u8,
}

impl ResultsCache_MatchGlobalAtom {
    /// SlicedString.
    pub const kSubjectIndex: i32 = 0;

    /// String.
    pub const kPatternIndex: i32 = 1;

    /// Smi.
    pub const kNumberOfMatchesIndex: i32 = 2;

    /// Smi.
    pub const kLastMatchIndexIndex: i32 = 3;

    pub const kEntrySize: i32 = 4;

    /// Single-entry cache.
    pub const kSize: i32 = Self::kEntrySize;
}
