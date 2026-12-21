// Copyright 2014 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From src/ast/ast-value-factory.cc, src/ast/ast-value-factory.h

use crate::imports::strncmp;
use crate::lib::algorithm::fill_n;
use crate::lib::forward_list::ForwardListAstRawString;
use crate::lib::memory::allocator;
use crate::src::ast::ast::AllocateFlat;
use crate::src::base::bit_field::{BIT_FIELD_MASK_2, BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::hashmap::{AstRawStringMap, DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy};
use crate::src::base::hashmap_entry::NoHashMapValue;
use crate::src::base::logging::check_not_null;
use crate::src::base::memory::read_little_endian_value;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, one_byte_vector};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::copies::base::small_vector::INLINE_SIZE_64;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle_2;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::name::Name;
use crate::src::objects::string::{
    FlatContent, InternalizedString, OneByteStringKey, SharedStringAccessGuardIfNeeded, String, TwoByteStringKey,
};
use crate::src::objects::tagged::Tagged;
use crate::src::roots::roots::get_read_only_roots;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::utils::memcopy::{copy_chars_u16_u16, copy_chars_u16_u8, copy_chars_u8_u16_2, copy_chars_u8_u8};
use crate::src::utils::utils::{
    compare_chars_equal_unsigned_u16_u16, compare_chars_equal_unsigned_u16_u8, compare_chars_equal_unsigned_u8_u16,
    compare_chars_equal_unsigned_u8_u8, compare_chars_unsigned_u16_u16, compare_chars_unsigned_u16_u8,
    compare_chars_unsigned_u8_u16, compare_chars_unsigned_u8_u8, string_to_index_one_byte_string_stream,
};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::base::thread_id::ThreadId};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstRawString {
    pub next: Ptr<AstRawString>,
    /// Memory owned by Zone.
    pub literal_bytes: Vector<u8>,
    pub raw_hash_field: u32,
    pub is_one_byte: bool,
}

impl AstRawString {
    #[inline(always)]
    pub unsafe fn string_value(&self) -> Ptr<Handle_2<InternalizedString>> {
        Ptr::new(&raw const self.next as *mut Handle_2<InternalizedString>)
    }
}

impl AstRawString {
    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.literal_bytes.length() == 0 }

    #[inline]
    pub unsafe fn length(&self) -> i32 {
        if self.is_one_byte() { self.literal_bytes.length() } else { self.literal_bytes.length() / 2 }
    }

    /// Access the physical representation:
    #[inline]
    pub unsafe fn is_one_byte(&self) -> bool { self.is_one_byte }

    #[inline]
    pub unsafe fn byte_length(&self) -> i32 { self.literal_bytes.length() }

    #[inline]
    pub unsafe fn raw_data(&self) -> Ptr<u8> { self.literal_bytes.begin() }

    #[inline]
    pub unsafe fn is_private_name(&self) -> bool { self.length() > 0 && self.first_character() == b'#' as u16 }

    /// For storing AstRawStrings in a hash map.
    #[inline]
    pub unsafe fn raw_hash_field(&self) -> u32 { self.raw_hash_field }

    #[inline]
    pub unsafe fn hash(&self) -> u32 {
        // Hash field must be computed.
        rt::dcheck!((self.raw_hash_field & Name::HASH_NOT_COMPUTED_MASK as u32) == 0);
        BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(self.raw_hash_field)
    }

    /// This function can be called after internalizing.
    #[inline(always)]
    // DCHECK(has_string);
    pub unsafe fn string(&self) -> Handle_2<InternalizedString> { *self.string_value() }

    /// Members accessed only by the AstValueFactory & related classes:
    #[inline]
    pub unsafe fn new(is_one_byte: bool, literal_bytes: Vector<u8>, raw_hash_field: u32) -> Self {
        Self { next: Ptr::null(), literal_bytes, raw_hash_field, is_one_byte }
    }

    #[inline]
    // DCHECK(!has_string);
    pub unsafe fn next(&self) -> Ptr<Self> { self.next }

    #[inline]
    // DCHECK(!has_string);
    pub unsafe fn next_location(&self) -> Ptr<Ptr<Self>> { self.next.p() }

    #[inline]
    pub unsafe fn set_string(&self, string: Handle_2<InternalizedString>) {
        rt::dcheck!(!string.base.is_null());
        // DCHECK(!has_string);
        *self.string_value().m() = string;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstConsString {
    pub string: Handle_2<String>,
    pub segment: AstConsStringSegment,
}

/// A linked list of AstRawStrings of the contents of this AstConsString.
/// This list has several properties:
///
///   * For empty strings the string pointer is null,
///   * Appended raw strings are added to the head of the list, so they are in
///     reverse order
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstConsStringSegment {
    pub string: Ptr<AstRawString>,
    pub next: Ptr<AstConsStringSegment>,
}

impl AstConsString {
    #[inline]
    pub unsafe fn add_string(&self, zone: Ptr<Zone>, s: Ptr<AstRawString>) -> Ptr<Self> {
        if s.is_empty() {
            return self.p();
        }
        if !self.is_empty() {
            // We're putting the new string to the head of the list, meaning
            // the string segments will be in reverse order.
            let tmp = zone.make(self.segment);
            self.m().segment.next = tmp;
        }
        self.m().segment.string = s;
        self.p()
    }

    #[inline]
    // DCHECK_IMPLIES(segment.string == nullptr, segment.next == nullptr);
    // DCHECK_IMPLIES(segment.string != nullptr, !segment.string->is_empty());
    pub unsafe fn is_empty(&self) -> bool { self.segment.string.is_null() }

    #[inline]
    pub unsafe fn get_string<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>) -> Handle_2<String>
    where
        Self: Allocate<IsolateT>,
    {
        if self.string.base.is_null() {
            self.m().string = <Self as Allocate<IsolateT>>::allocate(self, isolate);
        }
        self.string
    }

    #[inline]
    pub unsafe fn last(&self) -> Ptr<AstRawString> { self.segment.string }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { string: Handle_2::new(), segment: AstConsStringSegment { string: Ptr::null(), next: Ptr::null() } }
    }
}

pub trait Allocate<IsolateT>: Sized {
    unsafe fn allocate(&self, isolate: Ptr<IsolateT>) -> Handle_2<String>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstBigInt {
    pub bigint: Ptr<i8>,
}

impl AstBigInt {
    /// |bigint| must be a NUL-terminated string of ASCII characters
    /// representing a BigInt (suitable for passing to BigIntLiteral()
    /// from conversions.h).
    #[inline]
    pub unsafe fn new(bigint: Ptr<i8>) -> Self { Self { bigint } }

    #[inline]
    pub unsafe fn c_str(self) -> Ptr<i8> { self.bigint }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstRawStringMapMatcher {
    pub _empty: u8,
}

impl AstRawStringMapMatcher {
    #[inline]
    pub unsafe fn call(
        self,
        hash1: u32,
        hash2: u32,
        lookup_key: Ptr<AstRawString>,
        entry_key: Ptr<AstRawString>,
    ) -> bool {
        hash1 == hash2 && AstRawString::equal(lookup_key, entry_key)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstStringConstants {
    pub zone: Zone,
    pub string_table: AstRawStringMap,
    pub hash_seed: HashSeed,
    pub ascii_nul_string: Ptr<AstRawString>,
    pub ascii_soh_string: Ptr<AstRawString>,
    pub ascii_stx_string: Ptr<AstRawString>,
    pub ascii_etx_string: Ptr<AstRawString>,
    pub ascii_eot_string: Ptr<AstRawString>,
    pub ascii_enq_string: Ptr<AstRawString>,
    pub ascii_ack_string: Ptr<AstRawString>,
    pub ascii_bel_string: Ptr<AstRawString>,
    pub ascii_bs_string: Ptr<AstRawString>,
    pub ascii_ht_string: Ptr<AstRawString>,
    pub ascii_lf_string: Ptr<AstRawString>,
    pub ascii_vt_string: Ptr<AstRawString>,
    pub ascii_ff_string: Ptr<AstRawString>,
    pub ascii_cr_string: Ptr<AstRawString>,
    pub ascii_so_string: Ptr<AstRawString>,
    pub ascii_si_string: Ptr<AstRawString>,
    pub ascii_dle_string: Ptr<AstRawString>,
    pub ascii_dc1_string: Ptr<AstRawString>,
    pub ascii_dc2_string: Ptr<AstRawString>,
    pub ascii_dc3_string: Ptr<AstRawString>,
    pub ascii_dc4_string: Ptr<AstRawString>,
    pub ascii_nak_string: Ptr<AstRawString>,
    pub ascii_syn_string: Ptr<AstRawString>,
    pub ascii_etb_string: Ptr<AstRawString>,
    pub ascii_can_string: Ptr<AstRawString>,
    pub ascii_em_string: Ptr<AstRawString>,
    pub ascii_sub_string: Ptr<AstRawString>,
    pub ascii_esc_string: Ptr<AstRawString>,
    pub ascii_fs_string: Ptr<AstRawString>,
    pub ascii_gs_string: Ptr<AstRawString>,
    pub ascii_rs_string: Ptr<AstRawString>,
    pub ascii_us_string: Ptr<AstRawString>,
    pub space_string: Ptr<AstRawString>,
    pub exclamation_mark_string: Ptr<AstRawString>,
    pub double_quotes_string: Ptr<AstRawString>,
    pub hash_string: Ptr<AstRawString>,
    pub dollar_string: Ptr<AstRawString>,
    pub percent_sign_string: Ptr<AstRawString>,
    pub ampersand_string: Ptr<AstRawString>,
    pub single_quote_string: Ptr<AstRawString>,
    pub open_parenthesis_string: Ptr<AstRawString>,
    pub close_parenthesis_string: Ptr<AstRawString>,
    pub asterisk_string: Ptr<AstRawString>,
    pub plus_string: Ptr<AstRawString>,
    pub comma_string: Ptr<AstRawString>,
    pub minus_string: Ptr<AstRawString>,
    pub dot_string: Ptr<AstRawString>,
    pub slash_string: Ptr<AstRawString>,
    pub zero_string: Ptr<AstRawString>,
    pub one_string: Ptr<AstRawString>,
    pub two_string: Ptr<AstRawString>,
    pub three_string: Ptr<AstRawString>,
    pub four_string: Ptr<AstRawString>,
    pub five_string: Ptr<AstRawString>,
    pub six_string: Ptr<AstRawString>,
    pub seven_string: Ptr<AstRawString>,
    pub eight_string: Ptr<AstRawString>,
    pub nine_string: Ptr<AstRawString>,
    pub colon_string: Ptr<AstRawString>,
    pub semicolon_string: Ptr<AstRawString>,
    pub less_than_string: Ptr<AstRawString>,
    pub equals_string: Ptr<AstRawString>,
    pub greater_than_string: Ptr<AstRawString>,
    pub question_mark_string: Ptr<AstRawString>,
    pub at_sign_string: Ptr<AstRawString>,
    pub a_string: Ptr<AstRawString>,
    pub b_string: Ptr<AstRawString>,
    pub c_string: Ptr<AstRawString>,
    pub d_string: Ptr<AstRawString>,
    pub e_string: Ptr<AstRawString>,
    pub f_string: Ptr<AstRawString>,
    pub g_string: Ptr<AstRawString>,
    pub h_string: Ptr<AstRawString>,
    pub i_string: Ptr<AstRawString>,
    pub j_string: Ptr<AstRawString>,
    pub k_string: Ptr<AstRawString>,
    pub l_string: Ptr<AstRawString>,
    pub m_string: Ptr<AstRawString>,
    pub n_string: Ptr<AstRawString>,
    pub o_string: Ptr<AstRawString>,
    pub p_string: Ptr<AstRawString>,
    pub q_string: Ptr<AstRawString>,
    pub r_string: Ptr<AstRawString>,
    pub s_string: Ptr<AstRawString>,
    pub t_string: Ptr<AstRawString>,
    pub u_string: Ptr<AstRawString>,
    pub v_string: Ptr<AstRawString>,
    pub w_string: Ptr<AstRawString>,
    pub x_string: Ptr<AstRawString>,
    pub y_string: Ptr<AstRawString>,
    pub z_string: Ptr<AstRawString>,
    pub open_bracket_string: Ptr<AstRawString>,
    pub backslash_string: Ptr<AstRawString>,
    pub close_bracket_string: Ptr<AstRawString>,
    pub caret_string: Ptr<AstRawString>,
    pub underscore_string: Ptr<AstRawString>,
    pub backtick_string: Ptr<AstRawString>,
    pub a_string_: Ptr<AstRawString>,
    pub b_string_: Ptr<AstRawString>,
    pub c_string_: Ptr<AstRawString>,
    pub d_string_: Ptr<AstRawString>,
    pub e_string_: Ptr<AstRawString>,
    pub f_string_: Ptr<AstRawString>,
    pub g_string_: Ptr<AstRawString>,
    pub h_string_: Ptr<AstRawString>,
    pub i_string_: Ptr<AstRawString>,
    pub j_string_: Ptr<AstRawString>,
    pub k_string_: Ptr<AstRawString>,
    pub l_string_: Ptr<AstRawString>,
    pub m_string_: Ptr<AstRawString>,
    pub n_string_: Ptr<AstRawString>,
    pub o_string_: Ptr<AstRawString>,
    pub p_string_: Ptr<AstRawString>,
    pub q_string_: Ptr<AstRawString>,
    pub r_string_: Ptr<AstRawString>,
    pub s_string_: Ptr<AstRawString>,
    pub t_string_: Ptr<AstRawString>,
    pub u_string_: Ptr<AstRawString>,
    pub v_string_: Ptr<AstRawString>,
    pub w_string_: Ptr<AstRawString>,
    pub x_string_: Ptr<AstRawString>,
    pub y_string_: Ptr<AstRawString>,
    pub z_string_: Ptr<AstRawString>,
    pub open_brace_string: Ptr<AstRawString>,
    pub pipe_string: Ptr<AstRawString>,
    pub close_brace_string: Ptr<AstRawString>,
    pub tilde_string: Ptr<AstRawString>,
    pub ascii_del_string: Ptr<AstRawString>,
    pub anonymous_string: Ptr<AstRawString>,
    pub arguments_string: Ptr<AstRawString>,
    pub as_string: Ptr<AstRawString>,
    pub assert_string: Ptr<AstRawString>,
    pub async_string: Ptr<AstRawString>,
    pub bigint_string: Ptr<AstRawString>,
    pub boolean_string: Ptr<AstRawString>,
    pub computed_string: Ptr<AstRawString>,
    pub constructor_string: Ptr<AstRawString>,
    pub default_string: Ptr<AstRawString>,
    pub defer_string: Ptr<AstRawString>,
    pub done_string: Ptr<AstRawString>,
    pub dot_brand_string: Ptr<AstRawString>,
    pub dot_catch_string: Ptr<AstRawString>,
    pub dot_default_string: Ptr<AstRawString>,
    pub dot_for_string: Ptr<AstRawString>,
    pub dot_generator_object_string: Ptr<AstRawString>,
    pub dot_home_object_string: Ptr<AstRawString>,
    pub dot_new_target_string: Ptr<AstRawString>,
    pub dot_repl_result_string: Ptr<AstRawString>,
    pub dot_result_string: Ptr<AstRawString>,
    pub dot_static_home_object_string: Ptr<AstRawString>,
    pub dot_switch_tag_string: Ptr<AstRawString>,
    pub dot_this_function_string: Ptr<AstRawString>,
    pub empty_string: Ptr<AstRawString>,
    pub eval_string: Ptr<AstRawString>,
    pub from_string: Ptr<AstRawString>,
    pub function_string: Ptr<AstRawString>,
    pub get_space_string: Ptr<AstRawString>,
    pub length_string: Ptr<AstRawString>,
    pub let_string: Ptr<AstRawString>,
    pub meta_string: Ptr<AstRawString>,
    pub native_string: Ptr<AstRawString>,
    pub next_string: Ptr<AstRawString>,
    pub number_string: Ptr<AstRawString>,
    pub object_string: Ptr<AstRawString>,
    pub private_constructor_string: Ptr<AstRawString>,
    pub proto_string: Ptr<AstRawString>,
    pub prototype_string: Ptr<AstRawString>,
    pub return_string: Ptr<AstRawString>,
    pub set_space_string: Ptr<AstRawString>,
    pub source_string: Ptr<AstRawString>,
    pub string_string: Ptr<AstRawString>,
    pub symbol_string: Ptr<AstRawString>,
    pub target_string: Ptr<AstRawString>,
    pub this_string: Ptr<AstRawString>,
    pub throw_string: Ptr<AstRawString>,
    pub undefined_string: Ptr<AstRawString>,
    pub value_string: Ptr<AstRawString>,
}

impl AstStringConstants {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.string_table.destroy();
        self.zone.destroy();
    }

    pub const MAX_ONE_CHAR_STRING_VALUE: i32 = 128;

    #[inline]
    pub unsafe fn anonymous_string(&self) -> Ptr<AstRawString> { self.anonymous_string }

    #[inline]
    pub unsafe fn arguments_string(&self) -> Ptr<AstRawString> { self.arguments_string }

    #[inline]
    pub unsafe fn as_string(&self) -> Ptr<AstRawString> { self.as_string }

    #[inline]
    pub unsafe fn bigint_string(&self) -> Ptr<AstRawString> { self.bigint_string }

    #[inline]
    pub unsafe fn boolean_string(&self) -> Ptr<AstRawString> { self.boolean_string }

    #[inline]
    pub unsafe fn computed_string(&self) -> Ptr<AstRawString> { self.computed_string }

    #[inline]
    pub unsafe fn constructor_string(&self) -> Ptr<AstRawString> { self.constructor_string }

    #[inline]
    pub unsafe fn default_string(&self) -> Ptr<AstRawString> { self.default_string }

    #[inline]
    pub unsafe fn defer_string(&self) -> Ptr<AstRawString> { self.defer_string }

    #[inline]
    pub unsafe fn done_string(&self) -> Ptr<AstRawString> { self.done_string }

    #[inline]
    pub unsafe fn dot_brand_string(&self) -> Ptr<AstRawString> { self.dot_brand_string }

    #[inline]
    pub unsafe fn dot_catch_string(&self) -> Ptr<AstRawString> { self.dot_catch_string }

    #[inline]
    pub unsafe fn dot_default_string(&self) -> Ptr<AstRawString> { self.dot_default_string }

    #[inline]
    pub unsafe fn dot_for_string(&self) -> Ptr<AstRawString> { self.dot_for_string }

    #[inline]
    pub unsafe fn dot_generator_object_string(&self) -> Ptr<AstRawString> { self.dot_generator_object_string }

    #[inline]
    pub unsafe fn dot_home_object_string(&self) -> Ptr<AstRawString> { self.dot_home_object_string }

    #[inline]
    pub unsafe fn dot_new_target_string(&self) -> Ptr<AstRawString> { self.dot_new_target_string }

    #[inline]
    pub unsafe fn dot_repl_result_string(&self) -> Ptr<AstRawString> { self.dot_repl_result_string }

    #[inline]
    pub unsafe fn dot_result_string(&self) -> Ptr<AstRawString> { self.dot_result_string }

    #[inline]
    pub unsafe fn dot_static_home_object_string(&self) -> Ptr<AstRawString> { self.dot_static_home_object_string }

    #[inline]
    pub unsafe fn dot_string(&self) -> Ptr<AstRawString> { self.dot_string }

    #[inline]
    pub unsafe fn dot_switch_tag_string(&self) -> Ptr<AstRawString> { self.dot_switch_tag_string }

    #[inline]
    pub unsafe fn dot_this_function_string(&self) -> Ptr<AstRawString> { self.dot_this_function_string }

    #[inline]
    pub unsafe fn empty_string(&self) -> Ptr<AstRawString> { self.empty_string }

    #[inline]
    pub unsafe fn eval_string(&self) -> Ptr<AstRawString> { self.eval_string }

    #[inline]
    pub unsafe fn from_string(&self) -> Ptr<AstRawString> { self.from_string }

    #[inline]
    pub unsafe fn function_string(&self) -> Ptr<AstRawString> { self.function_string }

    #[inline]
    pub unsafe fn get_space_string(&self) -> Ptr<AstRawString> { self.get_space_string }

    #[inline]
    pub unsafe fn length_string(&self) -> Ptr<AstRawString> { self.length_string }

    #[inline]
    pub unsafe fn let_string(&self) -> Ptr<AstRawString> { self.let_string }

    #[inline]
    pub unsafe fn meta_string(&self) -> Ptr<AstRawString> { self.meta_string }

    #[inline]
    pub unsafe fn native_string(&self) -> Ptr<AstRawString> { self.native_string }

    #[inline]
    pub unsafe fn next_string(&self) -> Ptr<AstRawString> { self.next_string }

    #[inline]
    pub unsafe fn number_string(&self) -> Ptr<AstRawString> { self.number_string }

    #[inline]
    pub unsafe fn object_string(&self) -> Ptr<AstRawString> { self.object_string }

    #[inline]
    pub unsafe fn private_constructor_string(&self) -> Ptr<AstRawString> { self.private_constructor_string }

    #[inline]
    pub unsafe fn proto_string(&self) -> Ptr<AstRawString> { self.proto_string }

    #[inline]
    pub unsafe fn prototype_string(&self) -> Ptr<AstRawString> { self.prototype_string }

    #[inline]
    pub unsafe fn return_string(&self) -> Ptr<AstRawString> { self.return_string }

    #[inline]
    pub unsafe fn set_space_string(&self) -> Ptr<AstRawString> { self.set_space_string }

    #[inline]
    pub unsafe fn source_string(&self) -> Ptr<AstRawString> { self.source_string }

    #[inline]
    pub unsafe fn string_string(&self) -> Ptr<AstRawString> { self.string_string }

    #[inline]
    pub unsafe fn symbol_string(&self) -> Ptr<AstRawString> { self.symbol_string }

    #[inline]
    pub unsafe fn target_string(&self) -> Ptr<AstRawString> { self.target_string }

    #[inline]
    pub unsafe fn this_string(&self) -> Ptr<AstRawString> { self.this_string }

    #[inline]
    pub unsafe fn throw_string(&self) -> Ptr<AstRawString> { self.throw_string }

    #[inline]
    pub unsafe fn undefined_string(&self) -> Ptr<AstRawString> { self.undefined_string }

    #[inline]
    pub unsafe fn value_string(&self) -> Ptr<AstRawString> { self.value_string }

    #[inline]
    pub unsafe fn string_table(&self) -> Ptr<AstRawStringMap> { self.string_table.p() }

    #[inline]
    // DCHECK_GE(c, 0);
    // DCHECK_LT(c, MAX_ONE_CHAR_STRING_VALUE);
    pub unsafe fn one_character_string(&self, c: i32) -> Ptr<AstRawString> {
        *self.ascii_nul_string.p().offset(c as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueFactory {
    /// All strings are copied here.
    pub string_table: AstRawStringMap,
    pub short_strings: Ptr<ShortString>,
    pub strings: Ptr<AstRawString>,
    pub strings_end: Ptr<Ptr<AstRawString>>,
    /// Holds constant string values which are shared across the isolate.
    pub string_constants: Ptr<AstStringConstants>,
    pub empty_cons_string: Ptr<AstConsString>,
    pub ast_raw_string_zone: Ptr<Zone>,
    pub single_parse_zone: Ptr<Zone>,
    pub hash_seed: HashSeed,
}

impl AstValueFactory {
    #[inline]
    pub unsafe fn destroy(&self) { self.string_table.destroy(); }
}

/// The strings that get_one_byte_string_from_buffer looked up last, by a hash of
/// their characters. This is much cheaper than the hash that they get, and
/// than to compare characters one by one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShortString {
    /// The characters and zeros after them, with the length in the last byte.
    pub low: usize,
    pub high: usize,
    pub string: Ptr<AstRawString>,
}

impl AstValueFactory {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, string_constants: Ptr<AstStringConstants>, hash_seed: HashSeed) {
        self.construct_with_single_parse_zone(zone, zone, string_constants, hash_seed);
    }

    #[inline]
    pub unsafe fn construct_with_single_parse_zone(
        &self,
        ast_raw_string_zone: Ptr<Zone>,
        single_parse_zone: Ptr<Zone>,
        string_constants: Ptr<AstStringConstants>,
        hash_seed: HashSeed,
    ) {
        self.string_table.construct(string_constants.string_table(), rt::zeroed!(DefaultAllocationPolicy));
        self.m().short_strings = Ptr::null();
        self.m().strings = Ptr::null();
        self.m().strings_end = self.strings.p();
        self.m().string_constants = string_constants;
        self.m().empty_cons_string = Ptr::null();
        self.m().ast_raw_string_zone = ast_raw_string_zone;
        self.m().single_parse_zone = single_parse_zone;
        self.m().hash_seed = hash_seed;
        rt::dcheck!(!self.ast_raw_string_zone.is_null());
        rt::dcheck!(!self.single_parse_zone.is_null());
        // DCHECK_EQ(hash_seed, string_constants->hash_seed());
        // Allocate the empty ConsString in the AstRawString Zone instead of the
        // single parse Zone like other ConsStrings, because unlike those it can be
        // reused across parses.
        self.m().empty_cons_string = self.ast_raw_string_zone.make(AstConsString::new());
    }

    #[inline]
    // DCHECK_NOT_NULL(ast_raw_string_zone);
    pub unsafe fn ast_raw_string_zone(&self) -> Ptr<Zone> { self.ast_raw_string_zone }

    #[inline]
    // DCHECK_NOT_NULL(single_parse_zone);
    pub unsafe fn single_parse_zone(&self) -> Ptr<Zone> { self.single_parse_zone }

    #[inline]
    pub unsafe fn get_one_byte_string(&self, literal: Vector<u8>) -> Ptr<AstRawString> {
        self.get_one_byte_string_internal(literal)
    }

    #[inline]
    pub unsafe fn get_one_byte_string_str(&self, string: Ptr<i8>) -> Ptr<AstRawString> {
        self.get_one_byte_string(one_byte_vector(string))
    }

    pub const SHORT_STRING_SIZE: usize = 16;

    #[inline]
    pub unsafe fn get_two_byte_string(&self, literal: Vector<u16>) -> Ptr<AstRawString> {
        self.get_two_byte_string_internal(literal)
    }

    /// The same string as one of another factory with the same hash seed, which
    /// may be in use by another thread.
    #[inline]
    pub unsafe fn copy(&self, string: Ptr<AstRawString>) -> Ptr<AstRawString> {
        self.get_string_u32(
            string.raw_hash_field(),
            string.is_one_byte(),
            Vector::with_data(string.raw_data(), string.byte_length() as usize),
        )
    }

    #[inline]
    pub unsafe fn arguments_string(&self) -> Ptr<AstRawString> { self.string_constants.arguments_string() }

    #[inline]
    pub unsafe fn as_string(&self) -> Ptr<AstRawString> { self.string_constants.as_string() }

    #[inline]
    pub unsafe fn computed_string(&self) -> Ptr<AstRawString> { self.string_constants.computed_string() }

    #[inline]
    pub unsafe fn constructor_string(&self) -> Ptr<AstRawString> { self.string_constants.constructor_string() }

    #[inline]
    pub unsafe fn default_string(&self) -> Ptr<AstRawString> { self.string_constants.default_string() }

    #[inline]
    pub unsafe fn defer_string(&self) -> Ptr<AstRawString> { self.string_constants.defer_string() }

    #[inline]
    pub unsafe fn dot_brand_string(&self) -> Ptr<AstRawString> { self.string_constants.dot_brand_string() }

    #[inline]
    pub unsafe fn dot_catch_string(&self) -> Ptr<AstRawString> { self.string_constants.dot_catch_string() }

    #[inline]
    pub unsafe fn dot_default_string(&self) -> Ptr<AstRawString> { self.string_constants.dot_default_string() }

    #[inline]
    pub unsafe fn dot_for_string(&self) -> Ptr<AstRawString> { self.string_constants.dot_for_string() }

    #[inline]
    pub unsafe fn dot_generator_object_string(&self) -> Ptr<AstRawString> {
        self.string_constants.dot_generator_object_string()
    }

    #[inline]
    pub unsafe fn dot_home_object_string(&self) -> Ptr<AstRawString> { self.string_constants.dot_home_object_string() }

    #[inline]
    pub unsafe fn dot_new_target_string(&self) -> Ptr<AstRawString> { self.string_constants.dot_new_target_string() }

    #[inline]
    pub unsafe fn dot_repl_result_string(&self) -> Ptr<AstRawString> { self.string_constants.dot_repl_result_string() }

    #[inline]
    pub unsafe fn dot_result_string(&self) -> Ptr<AstRawString> { self.string_constants.dot_result_string() }

    #[inline]
    pub unsafe fn dot_static_home_object_string(&self) -> Ptr<AstRawString> {
        self.string_constants.dot_static_home_object_string()
    }

    #[inline]
    pub unsafe fn dot_string(&self) -> Ptr<AstRawString> { self.string_constants.dot_string() }

    #[inline]
    pub unsafe fn dot_switch_tag_string(&self) -> Ptr<AstRawString> { self.string_constants.dot_switch_tag_string() }

    #[inline]
    pub unsafe fn dot_this_function_string(&self) -> Ptr<AstRawString> {
        self.string_constants.dot_this_function_string()
    }

    #[inline]
    pub unsafe fn empty_string(&self) -> Ptr<AstRawString> { self.string_constants.empty_string() }

    #[inline]
    pub unsafe fn eval_string(&self) -> Ptr<AstRawString> { self.string_constants.eval_string() }

    #[inline]
    pub unsafe fn from_string(&self) -> Ptr<AstRawString> { self.string_constants.from_string() }

    #[inline]
    pub unsafe fn get_space_string(&self) -> Ptr<AstRawString> { self.string_constants.get_space_string() }

    #[inline]
    pub unsafe fn let_string(&self) -> Ptr<AstRawString> { self.string_constants.let_string() }

    #[inline]
    pub unsafe fn meta_string(&self) -> Ptr<AstRawString> { self.string_constants.meta_string() }

    #[inline]
    pub unsafe fn native_string(&self) -> Ptr<AstRawString> { self.string_constants.native_string() }

    #[inline]
    pub unsafe fn private_constructor_string(&self) -> Ptr<AstRawString> {
        self.string_constants.private_constructor_string()
    }

    #[inline]
    pub unsafe fn proto_string(&self) -> Ptr<AstRawString> { self.string_constants.proto_string() }

    #[inline]
    pub unsafe fn prototype_string(&self) -> Ptr<AstRawString> { self.string_constants.prototype_string() }

    #[inline]
    pub unsafe fn set_space_string(&self) -> Ptr<AstRawString> { self.string_constants.set_space_string() }

    #[inline]
    pub unsafe fn source_string(&self) -> Ptr<AstRawString> { self.string_constants.source_string() }

    #[inline]
    pub unsafe fn target_string(&self) -> Ptr<AstRawString> { self.string_constants.target_string() }

    #[inline]
    pub unsafe fn this_string(&self) -> Ptr<AstRawString> { self.string_constants.this_string() }

    #[inline]
    pub unsafe fn empty_cons_string(&self) -> Ptr<AstConsString> { self.empty_cons_string }

    pub const SHORT_STRING_BITS: i32 = 8;

    /// Small functions don't pay for the memory.
    pub const MIN_STRINGS_FOR_SHORT_STRINGS: u32 = 64;

    #[inline]
    pub unsafe fn add_string(&self, string: Ptr<AstRawString>) -> Ptr<AstRawString> {
        *self.strings_end.m() = string;
        self.m().strings_end = string.next_location();
        string
    }

    #[inline]
    pub unsafe fn reset_strings(&self) {
        self.m().strings = Ptr::null();
        self.m().strings_end = self.strings.p();
    }
}

impl rt::Destroy for AstValueFactory {
    #[inline(always)]
    unsafe fn destroy(this: *mut AstValueFactory) { AstValueFactory::destroy(&*this) }
}

/// For using string_to_index.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteStringStream {
    pub literal_bytes: Vector<u8>,
    pub pos: i32,
}

impl OneByteStringStream {
    #[inline]
    pub unsafe fn new(lb: Vector<u8>) -> Self { Self { literal_bytes: lb, pos: 0 } }

    #[inline]
    pub unsafe fn has_more(&self) -> bool { self.pos < self.literal_bytes.length() }

    #[inline]
    pub unsafe fn get_next(&self) -> u16 {
        let v = self.pos;
        self.m().pos = v.wrapping_add(1);
        let a = v as usize;
        *self.literal_bytes.index(a) as u16
    }
}

impl AstRawString {
    pub unsafe fn internalize_isolate(&self, isolate: Ptr<Isolate>) {
        // DCHECK(!has_string);
        if self.literal_bytes.empty() {
            self.set_string(isolate.factory().empty_string());
        } else if self.is_one_byte() {
            let mut key = OneByteStringKey::new(self.raw_hash_field as i32, self.literal_bytes, false);
            self.set_string(isolate.factory().internalize_string_with_key::<OneByteStringKey>(key.p()));
        } else {
            let mut key =
                TwoByteStringKey::new(self.raw_hash_field as i32, Vector::cast_const(self.literal_bytes), false);
            self.set_string(isolate.factory().internalize_string_with_key::<TwoByteStringKey>(key.p()));
        }
    }

    pub unsafe fn internalize_local_isolate(&self, isolate: Ptr<LocalIsolate>) {
        // DCHECK(!has_string);
        if self.literal_bytes.empty() {
            self.set_string(isolate.factory().empty_string());
        } else if self.is_one_byte() {
            let mut key = OneByteStringKey::new(self.raw_hash_field as i32, self.literal_bytes, false);
            self.set_string(isolate.factory().internalize_string_with_key::<u8>(key.p()));
        } else {
            let mut key =
                TwoByteStringKey::new(self.raw_hash_field as i32, Vector::cast_const(self.literal_bytes), false);
            self.set_string(isolate.factory().internalize_string_with_key::<u16>(key.p()));
        }
    }
}

rt::forward!(AstRawString as Internalize<Isolate>: internalize(&self, isolate: Ptr<Isolate>) = Self::internalize_isolate);
rt::forward!(AstRawString as Internalize<LocalIsolate>: internalize(&self, isolate: Ptr<LocalIsolate>) = Self::internalize_local_isolate);

impl AstRawString {
    pub unsafe fn as_array_index(&self, index: Ptr<u32>) -> bool {
        // The StringHasher will set up the hash. Bail out early if we know it
        // can't be convertible to an array index.
        if !self.is_integer_index() {
            return false;
        }
        rt::dcheck!(self.is_one_byte());
        if self.length() <= Name::MAX_CACHED_ARRAY_INDEX_LENGTH {
            *index.m() = StringHasher::decode_array_index_from_hash_field_with_seed(
                self.raw_hash_field,
                HashSeed::from_read_only_roots(get_read_only_roots()),
            );
            return true;
        }
        // Might be an index, but too big to cache it. Do the slow conversion. This
        // might fail if the string is outside uint32_t (but within "safe integer")
        // range.
        let mut stream = OneByteStringStream::new(self.literal_bytes);
        string_to_index_one_byte_string_stream(stream.p(), index)
    }

    pub unsafe fn is_integer_index(&self) -> bool { Name::is_integer_index(self.raw_hash_field) }

    pub unsafe fn is_one_byte_equal_to(&self, data: Ptr<i8>) -> bool {
        if !self.is_one_byte() {
            return false;
        }
        let length = self.literal_bytes.size();
        if length != rt::strlen(data) {
            return false;
        }
        0 == strncmp(self.literal_bytes.begin().raw() as *const i8, data.raw(), length)
    }

    pub unsafe fn first_character(&self) -> u16 {
        if self.is_one_byte() {
            return *self.literal_bytes.index(0) as u16;
        }
        let c = self.literal_bytes.begin().cast::<u16>();
        *c
    }

    pub unsafe fn equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        rt::dcheck!(lhs.hash() == rhs.hash());
        if lhs.length() != rhs.length() {
            return false;
        }
        if lhs.length() == 0 {
            return true;
        }
        let l = lhs.raw_data();
        let r = rhs.raw_data();
        let length = rhs.length() as usize;
        if lhs.is_one_byte() {
            if rhs.is_one_byte() {
                compare_chars_equal_unsigned_u8_u8(l, r, length)
            } else {
                compare_chars_equal_unsigned_u8_u16(l, r.cast(), length)
            }
        } else if rhs.is_one_byte() {
            compare_chars_equal_unsigned_u16_u8(l.cast(), r, length)
        } else {
            compare_chars_equal_unsigned_u16_u16(l.cast(), r.cast(), length)
        }
    }

    /// Returns 0 if lhs is equal to rhs.
    /// Returns <0 if lhs is less than rhs in code point order.
    /// Returns >0 if lhs is greater than than rhs in code point order.
    pub unsafe fn compare(lhs: Ptr<Self>, rhs: Ptr<Self>) -> i32 {
        // Fast path for equal pointers.
        if lhs == rhs {
            return 0;
        }
        let lhs_data = lhs.raw_data();
        let rhs_data = rhs.raw_data();
        let length = lhs.length().min(rhs.length()) as usize;
        // Code point order by contents.
        if lhs.is_one_byte() {
            if rhs.is_one_byte() {
                let result = compare_chars_unsigned_u8_u8(lhs_data, rhs_data, length);
                if result != 0 {
                    return result;
                }
            } else {
                let result = compare_chars_unsigned_u8_u16(lhs_data, rhs_data.cast(), length);
                if result != 0 {
                    return result;
                }
            }
        } else if rhs.is_one_byte() {
            let result = compare_chars_unsigned_u16_u8(lhs_data.cast(), rhs_data, length);
            if result != 0 {
                return result;
            }
        } else {
            let result = compare_chars_unsigned_u16_u16(lhs_data.cast(), rhs_data.cast(), length);
            if result != 0 {
                return result;
            }
        }
        lhs.byte_length().wrapping_sub(rhs.byte_length())
    }
}

impl AstConsString {
    pub unsafe fn allocate_isolate(&self, isolate: Ptr<Isolate>) -> Handle_2<String> {
        // DCHECK(string.is_null());
        if self.is_empty() {
            return Handle_2::from_handle(isolate.factory().empty_string());
        }
        // AstRawStrings are internalized before AstConsStrings are allocated, so
        // AstRawString::string() will just work.
        let mut tmp = Handle_2::<String>::from_handle(self.segment.string.string());
        let mut current = self.segment.next;
        while !current.is_null() {
            tmp = isolate
                .factory()
                .new_cons_string(current.string.string(), tmp, AllocationType::Old)
                .to_handle_checked();
            current = current.next;
        }
        tmp
    }

    pub unsafe fn allocate_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> Handle_2<String> {
        // DCHECK(string.is_null());
        if self.is_empty() {
            return Handle_2::from_handle(isolate.factory().empty_string());
        }
        // AstRawStrings are internalized before AstConsStrings are allocated, so
        // AstRawString::string() will just work.
        let mut tmp = Handle_2::<String>::from_handle(self.segment.string.string());
        let mut current = self.segment.next;
        while !current.is_null() {
            tmp = isolate
                .factory()
                .new_cons_string(current.string.string(), tmp, AllocationType::Old)
                .to_handle_checked();
            current = current.next;
        }
        tmp
    }
}

rt::forward!(AstConsString as Allocate<Isolate>: allocate(&self, isolate: Ptr<Isolate>) -> Handle_2<String> = Self::allocate_isolate);
rt::forward!(AstConsString as Allocate<LocalIsolate>: allocate(&self, isolate: Ptr<LocalIsolate>) -> Handle_2<String> = Self::allocate_local_isolate);

impl AstConsString {
    pub unsafe fn allocate_flat_isolate(&self, isolate: Ptr<Isolate>) -> Handle_2<String> {
        if self.is_empty() {
            return Handle_2::from_handle(isolate.factory().empty_string());
        }
        if self.segment.next.is_null() {
            return Handle_2::from_handle(self.segment.string.string());
        }
        let mut result_length: i32 = 0;
        let mut is_one_byte = true;
        let mut current = self.segment.p();
        while !current.is_null() {
            result_length = result_length.wrapping_add(current.string.length());
            is_one_byte = is_one_byte && current.string.is_one_byte();
            current = current.next;
        }
        if is_one_byte {
            let result = isolate
                .factory()
                .new_raw_one_byte_string(result_length as u32, AllocationType::Old, AllocationHint::new())
                .to_handle_checked();
            let no_gc = DisallowGarbageCollection::new();
            let mut dest: Ptr<u8> = {
                let object = result.arrow().arrow();
                rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
                object.get_chars_with_access_guard(no_gc, t).offset(result_length as isize)
            };
            let mut current = self.segment.p();
            while !current.is_null() {
                let length = current.string.length();
                dest = dest.offset((length as isize).wrapping_neg());
                copy_chars_u8_u8(dest.raw(), current.string.raw_data().raw(), length as usize);
                current = current.next;
            }
            // DCHECK_EQ(dest, result->get_chars(no_gc, SharedStringAccessGuardIfNeeded::not_needed()));
            return Handle_2::from_handle(result);
        }
        let result = isolate
            .factory()
            .new_raw_two_byte_string(result_length as u32, AllocationType::Old, AllocationHint::new())
            .to_handle_checked();
        let no_gc = DisallowGarbageCollection::new();
        let mut dest: Ptr<u16> = {
            let object = result.arrow().arrow();
            rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
            object.get_chars_with_access_guard(no_gc, t).offset(result_length as isize)
        };
        let mut current = self.segment.p();
        while !current.is_null() {
            let length = current.string.length();
            dest = dest.offset((length as isize).wrapping_neg());
            if current.string.is_one_byte() {
                copy_chars_u8_u16_2(dest.raw(), current.string.raw_data().raw(), length as usize);
            } else {
                copy_chars_u16_u16(dest.raw(), current.string.raw_data().raw() as *const u16, length as usize);
            }
            current = current.next;
        }
        // DCHECK_EQ(dest, result->get_chars(no_gc, SharedStringAccessGuardIfNeeded::not_needed()));
        Handle_2::from_handle(result)
    }

    pub unsafe fn allocate_flat_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> Handle_2<String> {
        if self.is_empty() {
            return Handle_2::from_handle(isolate.factory().empty_string());
        }
        if self.segment.next.is_null() {
            return Handle_2::from_handle(self.segment.string.string());
        }
        let mut result_length: i32 = 0;
        let mut is_one_byte = true;
        let mut current = self.segment.p();
        while !current.is_null() {
            result_length = result_length.wrapping_add(current.string.length());
            is_one_byte = is_one_byte && current.string.is_one_byte();
            current = current.next;
        }
        if is_one_byte {
            let result = isolate
                .factory()
                .new_raw_one_byte_string(result_length as u32, AllocationType::Old, AllocationHint::new())
                .to_handle_checked();
            let no_gc = DisallowGarbageCollection::new();
            let mut dest: Ptr<u8> = {
                let object = result.arrow().arrow();
                rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
                object.get_chars_with_access_guard(no_gc, t).offset(result_length as isize)
            };
            let mut current = self.segment.p();
            while !current.is_null() {
                let length = current.string.length();
                dest = dest.offset((length as isize).wrapping_neg());
                copy_chars_u8_u8(dest.raw(), current.string.raw_data().raw(), length as usize);
                current = current.next;
            }
            // DCHECK_EQ(dest, result->get_chars(no_gc, SharedStringAccessGuardIfNeeded::not_needed()));
            return Handle_2::from_handle(result);
        }
        let result = isolate
            .factory()
            .new_raw_two_byte_string(result_length as u32, AllocationType::Old, AllocationHint::new())
            .to_handle_checked();
        let no_gc = DisallowGarbageCollection::new();
        let mut dest: Ptr<u16> = {
            let object = result.arrow().arrow();
            rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
            object.get_chars_with_access_guard(no_gc, t).offset(result_length as isize)
        };
        let mut current = self.segment.p();
        while !current.is_null() {
            let length = current.string.length();
            dest = dest.offset((length as isize).wrapping_neg());
            if current.string.is_one_byte() {
                copy_chars_u8_u16_2(dest.raw(), current.string.raw_data().raw(), length as usize);
            } else {
                copy_chars_u16_u16(dest.raw(), current.string.raw_data().raw() as *const u16, length as usize);
            }
            current = current.next;
        }
        // DCHECK_EQ(dest, result->get_chars(no_gc, SharedStringAccessGuardIfNeeded::not_needed()));
        Handle_2::from_handle(result)
    }
}

rt::forward!(AstConsString as AllocateFlat<Isolate>: allocate_flat(&self, isolate: Ptr<Isolate>) -> Handle_2<String> = Self::allocate_flat_isolate);
rt::forward!(AstConsString as AllocateFlat<LocalIsolate>: allocate_flat(&self, isolate: Ptr<LocalIsolate>) -> Handle_2<String> = Self::allocate_flat_local_isolate);

impl AstConsString {
    pub unsafe fn to_raw_strings(&self, ret: Ptr<ForwardListAstRawString>) {
        *ret.m() = ForwardListAstRawString::new();
        let _result = rt::guard(ret);
        if self.is_empty() {
            core::mem::forget(_result);
            return;
        }
        ret.emplace_front::<Ptr<Ptr<AstRawString>>>(self.segment.string.p());
        let mut current = self.segment.next;
        while !current.is_null() {
            ret.emplace_front::<Ptr<Ptr<AstRawString>>>(current.string.p());
            current = current.next;
        }
        core::mem::forget(_result);
    }
}

impl AstStringConstants {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, hash_seed: HashSeed) {
        self.zone.construct(isolate.allocator(), c"AstStringConstants".p());
        self.string_table.construct_with_initial_capacity(
            DEFAULT_HASH_MAP_CAPACITY,
            rt::zeroed!(AstRawStringMapMatcher),
            rt::zeroed!(DefaultAllocationPolicy),
        );
        self.m().hash_seed = hash_seed;
        rt::dcheck!(ThreadId::current().eq(isolate.thread_id()));
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_177.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_177.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_nul_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_nul_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_nul_string.set_string(handle);
        self.string_table.insert_new(self.ascii_nul_string.p(), self.ascii_nul_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_176.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_176.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_soh_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_soh_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_soh_string.set_string(handle);
        self.string_table.insert_new(self.ascii_soh_string.p(), self.ascii_soh_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_175.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_175.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_stx_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_stx_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_stx_string.set_string(handle);
        self.string_table.insert_new(self.ascii_stx_string.p(), self.ascii_stx_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_174.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_174.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_etx_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_etx_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_etx_string.set_string(handle);
        self.string_table.insert_new(self.ascii_etx_string.p(), self.ascii_etx_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_173.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_173.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_eot_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_eot_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_eot_string.set_string(handle);
        self.string_table.insert_new(self.ascii_eot_string.p(), self.ascii_eot_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_172.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_172.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_enq_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_enq_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_enq_string.set_string(handle);
        self.string_table.insert_new(self.ascii_enq_string.p(), self.ascii_enq_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_171.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_171.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_ack_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_ack_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_ack_string.set_string(handle);
        self.string_table.insert_new(self.ascii_ack_string.p(), self.ascii_ack_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_170.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_170.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_bel_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_bel_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_bel_string.set_string(handle);
        self.string_table.insert_new(self.ascii_bel_string.p(), self.ascii_bel_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_169.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_169.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_bs_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_bs_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_bs_string.set_string(handle);
        self.string_table.insert_new(self.ascii_bs_string.p(), self.ascii_bs_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_168.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_168.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_ht_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_ht_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_ht_string.set_string(handle);
        self.string_table.insert_new(self.ascii_ht_string.p(), self.ascii_ht_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_167.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_167.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_lf_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_lf_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_lf_string.set_string(handle);
        self.string_table.insert_new(self.ascii_lf_string.p(), self.ascii_lf_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_166.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_166.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_vt_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_vt_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_vt_string.set_string(handle);
        self.string_table.insert_new(self.ascii_vt_string.p(), self.ascii_vt_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_165.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_165.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_ff_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_ff_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_ff_string.set_string(handle);
        self.string_table.insert_new(self.ascii_ff_string.p(), self.ascii_ff_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_164.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_164.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_cr_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_cr_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_cr_string.set_string(handle);
        self.string_table.insert_new(self.ascii_cr_string.p(), self.ascii_cr_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_163.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_163.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_so_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_so_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_so_string.set_string(handle);
        self.string_table.insert_new(self.ascii_so_string.p(), self.ascii_so_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_162.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_162.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_si_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_si_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_si_string.set_string(handle);
        self.string_table.insert_new(self.ascii_si_string.p(), self.ascii_si_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_161.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_161.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_dle_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_dle_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_dle_string.set_string(handle);
        self.string_table.insert_new(self.ascii_dle_string.p(), self.ascii_dle_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_160.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_160.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_dc1_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_dc1_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_dc1_string.set_string(handle);
        self.string_table.insert_new(self.ascii_dc1_string.p(), self.ascii_dc1_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_159.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_159.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_dc2_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_dc2_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_dc2_string.set_string(handle);
        self.string_table.insert_new(self.ascii_dc2_string.p(), self.ascii_dc2_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_158.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_158.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_dc3_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_dc3_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_dc3_string.set_string(handle);
        self.string_table.insert_new(self.ascii_dc3_string.p(), self.ascii_dc3_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_157.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_157.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_dc4_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_dc4_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_dc4_string.set_string(handle);
        self.string_table.insert_new(self.ascii_dc4_string.p(), self.ascii_dc4_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_156.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_156.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_nak_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_nak_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_nak_string.set_string(handle);
        self.string_table.insert_new(self.ascii_nak_string.p(), self.ascii_nak_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_155.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_155.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_syn_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_syn_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_syn_string.set_string(handle);
        self.string_table.insert_new(self.ascii_syn_string.p(), self.ascii_syn_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_154.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_154.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_etb_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_etb_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_etb_string.set_string(handle);
        self.string_table.insert_new(self.ascii_etb_string.p(), self.ascii_etb_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_153.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_153.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_can_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_can_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_can_string.set_string(handle);
        self.string_table.insert_new(self.ascii_can_string.p(), self.ascii_can_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_152.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_152.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_em_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_em_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_em_string.set_string(handle);
        self.string_table.insert_new(self.ascii_em_string.p(), self.ascii_em_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_151.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_151.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_sub_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_sub_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_sub_string.set_string(handle);
        self.string_table.insert_new(self.ascii_sub_string.p(), self.ascii_sub_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_150.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_150.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_esc_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_esc_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_esc_string.set_string(handle);
        self.string_table.insert_new(self.ascii_esc_string.p(), self.ascii_esc_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_149.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_149.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_fs_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_fs_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_fs_string.set_string(handle);
        self.string_table.insert_new(self.ascii_fs_string.p(), self.ascii_fs_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_148.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_148.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_gs_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_gs_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_gs_string.set_string(handle);
        self.string_table.insert_new(self.ascii_gs_string.p(), self.ascii_gs_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_147.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_147.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_rs_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_rs_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_rs_string.set_string(handle);
        self.string_table.insert_new(self.ascii_rs_string.p(), self.ascii_rs_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_146.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_146.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_us_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_us_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_us_string.set_string(handle);
        self.string_table.insert_new(self.ascii_us_string.p(), self.ascii_us_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_145.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_145.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().space_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().space_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.space_string.set_string(handle);
        self.string_table.insert_new(self.space_string.p(), self.space_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_144.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_144.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().exclamation_mark_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().exclamation_mark_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.exclamation_mark_string.set_string(handle);
        self.string_table.insert_new(self.exclamation_mark_string.p(), self.exclamation_mark_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_143.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_143.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().double_quotes_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().double_quotes_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.double_quotes_string.set_string(handle);
        self.string_table.insert_new(self.double_quotes_string.p(), self.double_quotes_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_142.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_142.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().hash_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().hash_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.hash_string.set_string(handle);
        self.string_table.insert_new(self.hash_string.p(), self.hash_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_141.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_141.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dollar_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dollar_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dollar_string.set_string(handle);
        self.string_table.insert_new(self.dollar_string.p(), self.dollar_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_140.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_140.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().percent_sign_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().percent_sign_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.percent_sign_string.set_string(handle);
        self.string_table.insert_new(self.percent_sign_string.p(), self.percent_sign_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_139.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_139.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ampersand_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ampersand_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ampersand_string.set_string(handle);
        self.string_table.insert_new(self.ampersand_string.p(), self.ampersand_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_138.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_138.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().single_quote_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().single_quote_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.single_quote_string.set_string(handle);
        self.string_table.insert_new(self.single_quote_string.p(), self.single_quote_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_137.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_137.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().open_parenthesis_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().open_parenthesis_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.open_parenthesis_string.set_string(handle);
        self.string_table.insert_new(self.open_parenthesis_string.p(), self.open_parenthesis_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_136.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_136.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().close_parenthesis_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().close_parenthesis_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.close_parenthesis_string.set_string(handle);
        self.string_table.insert_new(self.close_parenthesis_string.p(), self.close_parenthesis_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_135.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_135.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().asterisk_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().asterisk_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.asterisk_string.set_string(handle);
        self.string_table.insert_new(self.asterisk_string.p(), self.asterisk_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_134.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_134.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().plus_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().plus_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.plus_string.set_string(handle);
        self.string_table.insert_new(self.plus_string.p(), self.plus_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_133.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_133.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().comma_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().comma_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.comma_string.set_string(handle);
        self.string_table.insert_new(self.comma_string.p(), self.comma_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_132.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_132.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().minus_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().minus_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.minus_string.set_string(handle);
        self.string_table.insert_new(self.minus_string.p(), self.minus_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_131.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_131.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dot_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dot_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dot_string.set_string(handle);
        self.string_table.insert_new(self.dot_string.p(), self.dot_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_130.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_130.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().slash_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().slash_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.slash_string.set_string(handle);
        self.string_table.insert_new(self.slash_string.p(), self.slash_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_129.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_129.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().zero_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().zero_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.zero_string.set_string(handle);
        self.string_table.insert_new(self.zero_string.p(), self.zero_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_128.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_128.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().one_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().one_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.one_string.set_string(handle);
        self.string_table.insert_new(self.one_string.p(), self.one_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_127.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_127.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().two_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().two_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.two_string.set_string(handle);
        self.string_table.insert_new(self.two_string.p(), self.two_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_126.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_126.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().three_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().three_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.three_string.set_string(handle);
        self.string_table.insert_new(self.three_string.p(), self.three_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_125.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_125.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().four_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().four_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.four_string.set_string(handle);
        self.string_table.insert_new(self.four_string.p(), self.four_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_124.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_124.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().five_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().five_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.five_string.set_string(handle);
        self.string_table.insert_new(self.five_string.p(), self.five_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_123.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_123.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().six_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().six_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.six_string.set_string(handle);
        self.string_table.insert_new(self.six_string.p(), self.six_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_122.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_122.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().seven_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().seven_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.seven_string.set_string(handle);
        self.string_table.insert_new(self.seven_string.p(), self.seven_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_121.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_121.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().eight_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().eight_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.eight_string.set_string(handle);
        self.string_table.insert_new(self.eight_string.p(), self.eight_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_120.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_120.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().nine_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().nine_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.nine_string.set_string(handle);
        self.string_table.insert_new(self.nine_string.p(), self.nine_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_119.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_119.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().colon_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().colon_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.colon_string.set_string(handle);
        self.string_table.insert_new(self.colon_string.p(), self.colon_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_118.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_118.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().semicolon_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().semicolon_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.semicolon_string.set_string(handle);
        self.string_table.insert_new(self.semicolon_string.p(), self.semicolon_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_117.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_117.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().less_than_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().less_than_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.less_than_string.set_string(handle);
        self.string_table.insert_new(self.less_than_string.p(), self.less_than_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_116.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_116.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().equals_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().equals_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.equals_string.set_string(handle);
        self.string_table.insert_new(self.equals_string.p(), self.equals_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_115.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_115.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().greater_than_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().greater_than_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.greater_than_string.set_string(handle);
        self.string_table.insert_new(self.greater_than_string.p(), self.greater_than_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_114.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_114.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().question_mark_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().question_mark_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.question_mark_string.set_string(handle);
        self.string_table.insert_new(self.question_mark_string.p(), self.question_mark_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_113.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_113.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().at_sign_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().at_sign_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.at_sign_string.set_string(handle);
        self.string_table.insert_new(self.at_sign_string.p(), self.at_sign_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_112.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_112.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().a_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().a_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.a_string.set_string(handle);
        self.string_table.insert_new(self.a_string.p(), self.a_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_111.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_111.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().b_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().b_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.b_string.set_string(handle);
        self.string_table.insert_new(self.b_string.p(), self.b_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_110.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_110.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().c_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().c_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.c_string.set_string(handle);
        self.string_table.insert_new(self.c_string.p(), self.c_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_109.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_109.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().d_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().d_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.d_string.set_string(handle);
        self.string_table.insert_new(self.d_string.p(), self.d_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_108.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_108.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().e_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().e_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.e_string.set_string(handle);
        self.string_table.insert_new(self.e_string.p(), self.e_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_107.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_107.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().f_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().f_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.f_string.set_string(handle);
        self.string_table.insert_new(self.f_string.p(), self.f_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_106.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_106.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().g_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().g_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.g_string.set_string(handle);
        self.string_table.insert_new(self.g_string.p(), self.g_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_105.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_105.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().h_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().h_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.h_string.set_string(handle);
        self.string_table.insert_new(self.h_string.p(), self.h_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_104.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_104.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().i_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().i_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.i_string.set_string(handle);
        self.string_table.insert_new(self.i_string.p(), self.i_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_103.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_103.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().j_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().j_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.j_string.set_string(handle);
        self.string_table.insert_new(self.j_string.p(), self.j_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_102.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_102.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().k_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().k_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.k_string.set_string(handle);
        self.string_table.insert_new(self.k_string.p(), self.k_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_101.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_101.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().l_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().l_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.l_string.set_string(handle);
        self.string_table.insert_new(self.l_string.p(), self.l_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_100.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_100.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().m_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().m_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.m_string.set_string(handle);
        self.string_table.insert_new(self.m_string.p(), self.m_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_99.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_99.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().n_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().n_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.n_string.set_string(handle);
        self.string_table.insert_new(self.n_string.p(), self.n_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_98.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_98.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().o_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().o_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.o_string.set_string(handle);
        self.string_table.insert_new(self.o_string.p(), self.o_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_97.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_97.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().p_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().p_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.p_string.set_string(handle);
        self.string_table.insert_new(self.p_string.p(), self.p_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_96.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_96.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().q_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().q_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.q_string.set_string(handle);
        self.string_table.insert_new(self.q_string.p(), self.q_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_95.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_95.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().r_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().r_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.r_string.set_string(handle);
        self.string_table.insert_new(self.r_string.p(), self.r_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_94.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_94.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().s_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().s_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.s_string.set_string(handle);
        self.string_table.insert_new(self.s_string.p(), self.s_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_93.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_93.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().t_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().t_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.t_string.set_string(handle);
        self.string_table.insert_new(self.t_string.p(), self.t_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_92.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_92.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().u_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().u_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.u_string.set_string(handle);
        self.string_table.insert_new(self.u_string.p(), self.u_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_91.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_91.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().v_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().v_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.v_string.set_string(handle);
        self.string_table.insert_new(self.v_string.p(), self.v_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_90.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_90.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().w_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().w_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.w_string.set_string(handle);
        self.string_table.insert_new(self.w_string.p(), self.w_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_89.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_89.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().x_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().x_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.x_string.set_string(handle);
        self.string_table.insert_new(self.x_string.p(), self.x_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_88.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_88.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().y_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().y_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.y_string.set_string(handle);
        self.string_table.insert_new(self.y_string.p(), self.y_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_87.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_87.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().z_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().z_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.z_string.set_string(handle);
        self.string_table.insert_new(self.z_string.p(), self.z_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_86.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_86.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().open_bracket_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().open_bracket_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.open_bracket_string.set_string(handle);
        self.string_table.insert_new(self.open_bracket_string.p(), self.open_bracket_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_85.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_85.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().backslash_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().backslash_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.backslash_string.set_string(handle);
        self.string_table.insert_new(self.backslash_string.p(), self.backslash_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_84.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_84.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().close_bracket_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().close_bracket_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.close_bracket_string.set_string(handle);
        self.string_table.insert_new(self.close_bracket_string.p(), self.close_bracket_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_83.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_83.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().caret_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().caret_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.caret_string.set_string(handle);
        self.string_table.insert_new(self.caret_string.p(), self.caret_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_82.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_82.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().underscore_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().underscore_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.underscore_string.set_string(handle);
        self.string_table.insert_new(self.underscore_string.p(), self.underscore_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_81.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_81.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().backtick_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().backtick_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.backtick_string.set_string(handle);
        self.string_table.insert_new(self.backtick_string.p(), self.backtick_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_80.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_80.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().a_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().a_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.a_string_.set_string(handle);
        self.string_table.insert_new(self.a_string_.p(), self.a_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_79.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_79.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().b_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().b_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.b_string_.set_string(handle);
        self.string_table.insert_new(self.b_string_.p(), self.b_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_78.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_78.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().c_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().c_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.c_string_.set_string(handle);
        self.string_table.insert_new(self.c_string_.p(), self.c_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_77.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_77.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().d_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().d_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.d_string_.set_string(handle);
        self.string_table.insert_new(self.d_string_.p(), self.d_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_76.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_76.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().e_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().e_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.e_string_.set_string(handle);
        self.string_table.insert_new(self.e_string_.p(), self.e_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_75.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_75.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().f_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().f_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.f_string_.set_string(handle);
        self.string_table.insert_new(self.f_string_.p(), self.f_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_74.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_74.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().g_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().g_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.g_string_.set_string(handle);
        self.string_table.insert_new(self.g_string_.p(), self.g_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_73.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_73.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().h_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().h_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.h_string_.set_string(handle);
        self.string_table.insert_new(self.h_string_.p(), self.h_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_72.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_72.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().i_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().i_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.i_string_.set_string(handle);
        self.string_table.insert_new(self.i_string_.p(), self.i_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_71.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_71.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().j_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().j_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.j_string_.set_string(handle);
        self.string_table.insert_new(self.j_string_.p(), self.j_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_70.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_70.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().k_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().k_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.k_string_.set_string(handle);
        self.string_table.insert_new(self.k_string_.p(), self.k_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_69.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_69.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().l_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().l_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.l_string_.set_string(handle);
        self.string_table.insert_new(self.l_string_.p(), self.l_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_68.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_68.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().m_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().m_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.m_string_.set_string(handle);
        self.string_table.insert_new(self.m_string_.p(), self.m_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_67.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_67.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().n_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().n_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.n_string_.set_string(handle);
        self.string_table.insert_new(self.n_string_.p(), self.n_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_66.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_66.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().o_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().o_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.o_string_.set_string(handle);
        self.string_table.insert_new(self.o_string_.p(), self.o_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_65.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_65.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().p_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().p_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.p_string_.set_string(handle);
        self.string_table.insert_new(self.p_string_.p(), self.p_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_64.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_64.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().q_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().q_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.q_string_.set_string(handle);
        self.string_table.insert_new(self.q_string_.p(), self.q_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_63.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_63.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().r_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().r_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.r_string_.set_string(handle);
        self.string_table.insert_new(self.r_string_.p(), self.r_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_62.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_62.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().s_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().s_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.s_string_.set_string(handle);
        self.string_table.insert_new(self.s_string_.p(), self.s_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_61.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_61.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().t_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().t_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.t_string_.set_string(handle);
        self.string_table.insert_new(self.t_string_.p(), self.t_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_60.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_60.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().u_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().u_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.u_string_.set_string(handle);
        self.string_table.insert_new(self.u_string_.p(), self.u_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_59.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_59.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().v_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().v_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.v_string_.set_string(handle);
        self.string_table.insert_new(self.v_string_.p(), self.v_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_58.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_58.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().w_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().w_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.w_string_.set_string(handle);
        self.string_table.insert_new(self.w_string_.p(), self.w_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_57.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_57.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().x_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().x_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.x_string_.set_string(handle);
        self.string_table.insert_new(self.x_string_.p(), self.x_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_56.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_56.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().y_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().y_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.y_string_.set_string(handle);
        self.string_table.insert_new(self.y_string_.p(), self.y_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_55.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_55.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().z_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().z_string_ = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.z_string_.set_string(handle);
        self.string_table.insert_new(self.z_string_.p(), self.z_string_.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_54.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_54.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().open_brace_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().open_brace_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.open_brace_string.set_string(handle);
        self.string_table.insert_new(self.open_brace_string.p(), self.open_brace_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_53.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_53.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().pipe_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().pipe_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.pipe_string.set_string(handle);
        self.string_table.insert_new(self.pipe_string.p(), self.pipe_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_52.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_52.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().close_brace_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().close_brace_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.close_brace_string.set_string(handle);
        self.string_table.insert_new(self.close_brace_string.p(), self.close_brace_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_51.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_51.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().tilde_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().tilde_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.tilde_string.set_string(handle);
        self.string_table.insert_new(self.tilde_string.p(), self.tilde_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_50.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_50.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().ascii_del_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().ascii_del_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.ascii_del_string.set_string(handle);
        self.string_table.insert_new(self.ascii_del_string.p(), self.ascii_del_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_49.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_49.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().anonymous_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().anonymous_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.anonymous_string.set_string(handle);
        self.string_table.insert_new(self.anonymous_string.p(), self.anonymous_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_48.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_48.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().arguments_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().arguments_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.arguments_string.set_string(handle);
        self.string_table.insert_new(self.arguments_string.p(), self.arguments_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_47.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_47.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().as_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().as_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.as_string.set_string(handle);
        self.string_table.insert_new(self.as_string.p(), self.as_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_46.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_46.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().assert_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().assert_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.assert_string.set_string(handle);
        self.string_table.insert_new(self.assert_string.p(), self.assert_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_45.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_45.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().async_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().async_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.async_string.set_string(handle);
        self.string_table.insert_new(self.async_string.p(), self.async_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_44.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_44.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().bigint_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().bigint_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.bigint_string.set_string(handle);
        self.string_table.insert_new(self.bigint_string.p(), self.bigint_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_43.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_43.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().boolean_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().boolean_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.boolean_string.set_string(handle);
        self.string_table.insert_new(self.boolean_string.p(), self.boolean_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_42.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_42.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().computed_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().computed_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.computed_string.set_string(handle);
        self.string_table.insert_new(self.computed_string.p(), self.computed_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_41.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_41.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().constructor_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().constructor_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.constructor_string.set_string(handle);
        self.string_table.insert_new(self.constructor_string.p(), self.constructor_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_40.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_40.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().default_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().default_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.default_string.set_string(handle);
        self.string_table.insert_new(self.default_string.p(), self.default_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_39.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_39.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().defer_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().defer_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.defer_string.set_string(handle);
        self.string_table.insert_new(self.defer_string.p(), self.defer_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_38.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_38.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().done_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().done_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.done_string.set_string(handle);
        self.string_table.insert_new(self.done_string.p(), self.done_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_37.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_37.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dot_brand_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dot_brand_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dot_brand_string.set_string(handle);
        self.string_table.insert_new(self.dot_brand_string.p(), self.dot_brand_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_36.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_36.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dot_catch_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dot_catch_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dot_catch_string.set_string(handle);
        self.string_table.insert_new(self.dot_catch_string.p(), self.dot_catch_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_35.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_35.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dot_default_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dot_default_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dot_default_string.set_string(handle);
        self.string_table.insert_new(self.dot_default_string.p(), self.dot_default_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_34.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_34.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dot_for_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dot_for_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dot_for_string.set_string(handle);
        self.string_table.insert_new(self.dot_for_string.p(), self.dot_for_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_33.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_33.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dot_generator_object_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dot_generator_object_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dot_generator_object_string.set_string(handle);
        self.string_table.insert_new(self.dot_generator_object_string.p(), self.dot_generator_object_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_32.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_32.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dot_home_object_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dot_home_object_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dot_home_object_string.set_string(handle);
        self.string_table.insert_new(self.dot_home_object_string.p(), self.dot_home_object_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_31.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_31.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dot_new_target_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dot_new_target_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dot_new_target_string.set_string(handle);
        self.string_table.insert_new(self.dot_new_target_string.p(), self.dot_new_target_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_30.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_30.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dot_repl_result_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dot_repl_result_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dot_repl_result_string.set_string(handle);
        self.string_table.insert_new(self.dot_repl_result_string.p(), self.dot_repl_result_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_29.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_29.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dot_result_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dot_result_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dot_result_string.set_string(handle);
        self.string_table.insert_new(self.dot_result_string.p(), self.dot_result_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_28.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_28.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dot_static_home_object_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dot_static_home_object_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dot_static_home_object_string.set_string(handle);
        self.string_table.insert_new(self.dot_static_home_object_string.p(), self.dot_static_home_object_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_27.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_27.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dot_switch_tag_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dot_switch_tag_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dot_switch_tag_string.set_string(handle);
        self.string_table.insert_new(self.dot_switch_tag_string.p(), self.dot_switch_tag_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_26.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_26.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().dot_this_function_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().dot_this_function_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.dot_this_function_string.set_string(handle);
        self.string_table.insert_new(self.dot_this_function_string.p(), self.dot_this_function_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_25.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_25.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().empty_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().empty_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.empty_string.set_string(handle);
        self.string_table.insert_new(self.empty_string.p(), self.empty_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_24.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_24.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().eval_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().eval_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.eval_string.set_string(handle);
        self.string_table.insert_new(self.eval_string.p(), self.eval_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_23.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_23.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().from_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().from_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.from_string.set_string(handle);
        self.string_table.insert_new(self.from_string.p(), self.from_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_22.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_22.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().function_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().function_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.function_string.set_string(handle);
        self.string_table.insert_new(self.function_string.p(), self.function_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_21.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_21.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().get_space_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().get_space_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.get_space_string.set_string(handle);
        self.string_table.insert_new(self.get_space_string.p(), self.get_space_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_20.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_20.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().length_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().length_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.length_string.set_string(handle);
        self.string_table.insert_new(self.length_string.p(), self.length_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_19.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_19.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().let_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().let_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.let_string.set_string(handle);
        self.string_table.insert_new(self.let_string.p(), self.let_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_18.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_18.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().meta_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().meta_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.meta_string.set_string(handle);
        self.string_table.insert_new(self.meta_string.p(), self.meta_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_17.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_17.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().native_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().native_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.native_string.set_string(handle);
        self.string_table.insert_new(self.native_string.p(), self.native_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_16.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_16.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().next_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().next_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.next_string.set_string(handle);
        self.string_table.insert_new(self.next_string.p(), self.next_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_15.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_15.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().number_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().number_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.number_string.set_string(handle);
        self.string_table.insert_new(self.number_string.p(), self.number_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_14.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_14.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().object_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().object_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.object_string.set_string(handle);
        self.string_table.insert_new(self.object_string.p(), self.object_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_13.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_13.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().private_constructor_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().private_constructor_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.private_constructor_string.set_string(handle);
        self.string_table.insert_new(self.private_constructor_string.p(), self.private_constructor_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_12.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_12.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().proto_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().proto_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.proto_string.set_string(handle);
        self.string_table.insert_new(self.proto_string.p(), self.proto_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_11.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_11.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().prototype_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().prototype_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.prototype_string.set_string(handle);
        self.string_table.insert_new(self.prototype_string.p(), self.prototype_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_10.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_10.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().return_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().return_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.return_string.set_string(handle);
        self.string_table.insert_new(self.return_string.p(), self.return_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_9.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_9.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().set_space_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().set_space_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.set_space_string.set_string(handle);
        self.string_table.insert_new(self.set_space_string.p(), self.set_space_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_8.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_8.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().source_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().source_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.source_string.set_string(handle);
        self.string_table.insert_new(self.source_string.p(), self.source_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_7.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_7.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().string_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().string_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.string_string.set_string(handle);
        self.string_table.insert_new(self.string_string.p(), self.string_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_6.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_6.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().symbol_string_2();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().symbol_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.symbol_string.set_string(handle);
        self.string_table.insert_new(self.symbol_string.p(), self.symbol_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_5.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_5.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().target_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().target_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.target_string.set_string(handle);
        self.string_table.insert_new(self.target_string.p(), self.target_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_4.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_4.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().this_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().this_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.this_string.set_string(handle);
        self.string_table.insert_new(self.this_string.p(), self.this_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_3.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_3.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().throw_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().throw_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.throw_string.set_string(handle);
        self.string_table.insert_new(self.throw_string.p(), self.throw_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA_2.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA_2.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().undefined_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().undefined_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.undefined_string.set_string(handle);
        self.string_table.insert_new(self.undefined_string.p(), self.undefined_string.hash());
        let literal = Vector::<u8>::with_data(
            AST_STRING_CONSTANTS_DATA.p().cast(),
            (rt::len(AST_STRING_CONSTANTS_DATA.p()) - 1) as i32 as usize,
        );
        let handle = isolate.factory().value_string();
        let raw_hash_field = handle.raw_hash_field();
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        self.m().value_string = self.zone.make(AstRawString::new(true, literal, raw_hash_field));
        self.value_string.set_string(handle);
        self.string_table.insert_new(self.value_string.p(), self.value_string.hash());
    }
}

pub static AST_STRING_CONSTANTS_DATA_12: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"__proto__"));

pub static AST_STRING_CONSTANTS_DATA_49: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"anonymous"));

pub static AST_STRING_CONSTANTS_DATA_48: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"arguments"));

pub static AST_STRING_CONSTANTS_DATA_11: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"prototype"));

pub static AST_STRING_CONSTANTS_DATA_2: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"undefined"));

pub static AST_STRING_CONSTANTS_DATA_42: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"<computed>"));

pub static AST_STRING_CONSTANTS_DATA_31: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b".new.target"));

pub static AST_STRING_CONSTANTS_DATA_27: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b".switch_tag"));

pub static AST_STRING_CONSTANTS_DATA_41: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"constructor"));

pub static AST_STRING_CONSTANTS_DATA_13: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"#constructor"));

pub static AST_STRING_CONSTANTS_DATA_32: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b".home_object"));

pub static AST_STRING_CONSTANTS_DATA_30: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b".repl_result"));

pub static AST_STRING_CONSTANTS_DATA_26: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b".this_function"));

pub static AST_STRING_CONSTANTS_DATA_33: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b".generator_object"));

pub static AST_STRING_CONSTANTS_DATA_25: rt::Const<[i8; 1]> = rt::Const::new(rt::zeroed());

pub static AST_STRING_CONSTANTS_DATA_28: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b".static_home_object"));

pub static AST_STRING_CONSTANTS_DATA_176: rt::Const<[i8; 2]> = rt::Const::new([1, 0]);

pub static AST_STRING_CONSTANTS_DATA_166: rt::Const<[i8; 2]> = rt::Const::new([11, 0]);

pub static AST_STRING_CONSTANTS_DATA_165: rt::Const<[i8; 2]> = rt::Const::new([12, 0]);

pub static AST_STRING_CONSTANTS_DATA_50: rt::Const<[i8; 2]> = rt::Const::new([127, 0]);

pub static AST_STRING_CONSTANTS_DATA_164: rt::Const<[i8; 2]> = rt::Const::new([13, 0]);

pub static AST_STRING_CONSTANTS_DATA_163: rt::Const<[i8; 2]> = rt::Const::new([14, 0]);

pub static AST_STRING_CONSTANTS_DATA_162: rt::Const<[i8; 2]> = rt::Const::new([15, 0]);

pub static AST_STRING_CONSTANTS_DATA_161: rt::Const<[i8; 2]> = rt::Const::new([16, 0]);

pub static AST_STRING_CONSTANTS_DATA_160: rt::Const<[i8; 2]> = rt::Const::new([17, 0]);

pub static AST_STRING_CONSTANTS_DATA_159: rt::Const<[i8; 2]> = rt::Const::new([18, 0]);

pub static AST_STRING_CONSTANTS_DATA_158: rt::Const<[i8; 2]> = rt::Const::new([19, 0]);

pub static AST_STRING_CONSTANTS_DATA_175: rt::Const<[i8; 2]> = rt::Const::new([2, 0]);

pub static AST_STRING_CONSTANTS_DATA_157: rt::Const<[i8; 2]> = rt::Const::new([20, 0]);

pub static AST_STRING_CONSTANTS_DATA_156: rt::Const<[i8; 2]> = rt::Const::new([21, 0]);

pub static AST_STRING_CONSTANTS_DATA_155: rt::Const<[i8; 2]> = rt::Const::new([22, 0]);

pub static AST_STRING_CONSTANTS_DATA_154: rt::Const<[i8; 2]> = rt::Const::new([23, 0]);

pub static AST_STRING_CONSTANTS_DATA_153: rt::Const<[i8; 2]> = rt::Const::new([24, 0]);

pub static AST_STRING_CONSTANTS_DATA_152: rt::Const<[i8; 2]> = rt::Const::new([25, 0]);

pub static AST_STRING_CONSTANTS_DATA_151: rt::Const<[i8; 2]> = rt::Const::new([26, 0]);

pub static AST_STRING_CONSTANTS_DATA_150: rt::Const<[i8; 2]> = rt::Const::new([27, 0]);

pub static AST_STRING_CONSTANTS_DATA_149: rt::Const<[i8; 2]> = rt::Const::new([28, 0]);

pub static AST_STRING_CONSTANTS_DATA_148: rt::Const<[i8; 2]> = rt::Const::new([29, 0]);

pub static AST_STRING_CONSTANTS_DATA_174: rt::Const<[i8; 2]> = rt::Const::new([3, 0]);

pub static AST_STRING_CONSTANTS_DATA_147: rt::Const<[i8; 2]> = rt::Const::new([30, 0]);

pub static AST_STRING_CONSTANTS_DATA_146: rt::Const<[i8; 2]> = rt::Const::new([31, 0]);

pub static AST_STRING_CONSTANTS_DATA_173: rt::Const<[i8; 2]> = rt::Const::new([4, 0]);

pub static AST_STRING_CONSTANTS_DATA_172: rt::Const<[i8; 2]> = rt::Const::new([5, 0]);

pub static AST_STRING_CONSTANTS_DATA_171: rt::Const<[i8; 2]> = rt::Const::new([6, 0]);

pub static AST_STRING_CONSTANTS_DATA_170: rt::Const<[i8; 2]> = rt::Const::new([7, 0]);

pub static AST_STRING_CONSTANTS_DATA_169: rt::Const<[i8; 2]> = rt::Const::new([8, 0]);

pub static AST_STRING_CONSTANTS_DATA_145: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b" "));

pub static AST_STRING_CONSTANTS_DATA_144: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"!"));

pub static AST_STRING_CONSTANTS_DATA_142: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"#"));

pub static AST_STRING_CONSTANTS_DATA_141: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"$"));

pub static AST_STRING_CONSTANTS_DATA_140: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"%"));

pub static AST_STRING_CONSTANTS_DATA_139: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"&"));

pub static AST_STRING_CONSTANTS_DATA_138: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"'"));

pub static AST_STRING_CONSTANTS_DATA_137: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"("));

pub static AST_STRING_CONSTANTS_DATA_136: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b")"));

pub static AST_STRING_CONSTANTS_DATA_135: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"*"));

pub static AST_STRING_CONSTANTS_DATA_134: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"+"));

pub static AST_STRING_CONSTANTS_DATA_133: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b","));

pub static AST_STRING_CONSTANTS_DATA_132: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"-"));

pub static AST_STRING_CONSTANTS_DATA_131: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"."));

pub static AST_STRING_CONSTANTS_DATA_130: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"/"));

pub static AST_STRING_CONSTANTS_DATA_129: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"0"));

pub static AST_STRING_CONSTANTS_DATA_128: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"1"));

pub static AST_STRING_CONSTANTS_DATA_127: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"2"));

pub static AST_STRING_CONSTANTS_DATA_126: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"3"));

pub static AST_STRING_CONSTANTS_DATA_125: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"4"));

pub static AST_STRING_CONSTANTS_DATA_124: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"5"));

pub static AST_STRING_CONSTANTS_DATA_123: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"6"));

pub static AST_STRING_CONSTANTS_DATA_122: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"7"));

pub static AST_STRING_CONSTANTS_DATA_121: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"8"));

pub static AST_STRING_CONSTANTS_DATA_120: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"9"));

pub static AST_STRING_CONSTANTS_DATA_119: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b":"));

pub static AST_STRING_CONSTANTS_DATA_118: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b";"));

pub static AST_STRING_CONSTANTS_DATA_117: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"<"));

pub static AST_STRING_CONSTANTS_DATA_116: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"="));

pub static AST_STRING_CONSTANTS_DATA_115: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b">"));

pub static AST_STRING_CONSTANTS_DATA_114: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"?"));

pub static AST_STRING_CONSTANTS_DATA_113: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"@"));

pub static AST_STRING_CONSTANTS_DATA_112: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"A"));

pub static AST_STRING_CONSTANTS_DATA_111: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"B"));

pub static AST_STRING_CONSTANTS_DATA_110: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"C"));

pub static AST_STRING_CONSTANTS_DATA_109: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"D"));

pub static AST_STRING_CONSTANTS_DATA_108: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"E"));

pub static AST_STRING_CONSTANTS_DATA_107: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"F"));

pub static AST_STRING_CONSTANTS_DATA_106: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"G"));

pub static AST_STRING_CONSTANTS_DATA_105: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"H"));

pub static AST_STRING_CONSTANTS_DATA_104: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"I"));

pub static AST_STRING_CONSTANTS_DATA_103: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"J"));

pub static AST_STRING_CONSTANTS_DATA_102: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"K"));

pub static AST_STRING_CONSTANTS_DATA_101: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"L"));

pub static AST_STRING_CONSTANTS_DATA_100: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"M"));

pub static AST_STRING_CONSTANTS_DATA_99: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"N"));

pub static AST_STRING_CONSTANTS_DATA_98: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"O"));

pub static AST_STRING_CONSTANTS_DATA_97: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"P"));

pub static AST_STRING_CONSTANTS_DATA_96: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"Q"));

pub static AST_STRING_CONSTANTS_DATA_95: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"R"));

pub static AST_STRING_CONSTANTS_DATA_94: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"S"));

pub static AST_STRING_CONSTANTS_DATA_93: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"T"));

pub static AST_STRING_CONSTANTS_DATA_92: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"U"));

pub static AST_STRING_CONSTANTS_DATA_91: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"V"));

pub static AST_STRING_CONSTANTS_DATA_90: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"W"));

pub static AST_STRING_CONSTANTS_DATA_89: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"X"));

pub static AST_STRING_CONSTANTS_DATA_88: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"Y"));

pub static AST_STRING_CONSTANTS_DATA_87: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"Z"));

pub static AST_STRING_CONSTANTS_DATA_86: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"["));

pub static AST_STRING_CONSTANTS_DATA_143: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"\""));

pub static AST_STRING_CONSTANTS_DATA_85: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"\\"));

pub static AST_STRING_CONSTANTS_DATA_167: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"\n"));

pub static AST_STRING_CONSTANTS_DATA_168: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"\t"));

pub static AST_STRING_CONSTANTS_DATA_84: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"]"));

pub static AST_STRING_CONSTANTS_DATA_83: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"^"));

pub static AST_STRING_CONSTANTS_DATA_82: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"_"));

pub static AST_STRING_CONSTANTS_DATA_81: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"`"));

pub static AST_STRING_CONSTANTS_DATA_80: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"a"));

pub static AST_STRING_CONSTANTS_DATA_79: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"b"));

pub static AST_STRING_CONSTANTS_DATA_78: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"c"));

pub static AST_STRING_CONSTANTS_DATA_77: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"d"));

pub static AST_STRING_CONSTANTS_DATA_76: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"e"));

pub static AST_STRING_CONSTANTS_DATA_75: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"f"));

pub static AST_STRING_CONSTANTS_DATA_74: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"g"));

pub static AST_STRING_CONSTANTS_DATA_73: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"h"));

pub static AST_STRING_CONSTANTS_DATA_72: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"i"));

pub static AST_STRING_CONSTANTS_DATA_71: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"j"));

pub static AST_STRING_CONSTANTS_DATA_70: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"k"));

pub static AST_STRING_CONSTANTS_DATA_69: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"l"));

pub static AST_STRING_CONSTANTS_DATA_68: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"m"));

pub static AST_STRING_CONSTANTS_DATA_67: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"n"));

pub static AST_STRING_CONSTANTS_DATA_66: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"o"));

pub static AST_STRING_CONSTANTS_DATA_65: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"p"));

pub static AST_STRING_CONSTANTS_DATA_64: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"q"));

pub static AST_STRING_CONSTANTS_DATA_63: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"r"));

pub static AST_STRING_CONSTANTS_DATA_62: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"s"));

pub static AST_STRING_CONSTANTS_DATA_61: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"t"));

pub static AST_STRING_CONSTANTS_DATA_60: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"u"));

pub static AST_STRING_CONSTANTS_DATA_59: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"v"));

pub static AST_STRING_CONSTANTS_DATA_58: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"w"));

pub static AST_STRING_CONSTANTS_DATA_57: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"x"));

pub static AST_STRING_CONSTANTS_DATA_56: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"y"));

pub static AST_STRING_CONSTANTS_DATA_55: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"z"));

pub static AST_STRING_CONSTANTS_DATA_54: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"{"));

pub static AST_STRING_CONSTANTS_DATA_53: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"|"));

pub static AST_STRING_CONSTANTS_DATA_52: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"}"));

pub static AST_STRING_CONSTANTS_DATA_51: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"~"));

pub static AST_STRING_CONSTANTS_DATA_177: rt::Const<[i8; 2]> = rt::Const::new(rt::zeroed());

pub static AST_STRING_CONSTANTS_DATA_47: rt::Const<[i8; 3]> = rt::Const::new(rt::chars(b"as"));

pub static AST_STRING_CONSTANTS_DATA_19: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"let"));

pub static AST_STRING_CONSTANTS_DATA_34: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b".for"));

pub static AST_STRING_CONSTANTS_DATA_38: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"done"));

pub static AST_STRING_CONSTANTS_DATA_24: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"eval"));

pub static AST_STRING_CONSTANTS_DATA_23: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"from"));

pub static AST_STRING_CONSTANTS_DATA_21: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"get "));

pub static AST_STRING_CONSTANTS_DATA_18: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"meta"));

pub static AST_STRING_CONSTANTS_DATA_16: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"next"));

pub static AST_STRING_CONSTANTS_DATA_9: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"set "));

pub static AST_STRING_CONSTANTS_DATA_4: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"this"));

pub static AST_STRING_CONSTANTS_DATA_45: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"async"));

pub static AST_STRING_CONSTANTS_DATA_39: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"defer"));

pub static AST_STRING_CONSTANTS_DATA_3: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"throw"));

pub static AST_STRING_CONSTANTS_DATA: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"value"));

pub static AST_STRING_CONSTANTS_DATA_37: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b".brand"));

pub static AST_STRING_CONSTANTS_DATA_36: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b".catch"));

pub static AST_STRING_CONSTANTS_DATA_46: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"assert"));

pub static AST_STRING_CONSTANTS_DATA_44: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"bigint"));

pub static AST_STRING_CONSTANTS_DATA_20: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"length"));

pub static AST_STRING_CONSTANTS_DATA_17: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"native"));

pub static AST_STRING_CONSTANTS_DATA_15: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"number"));

pub static AST_STRING_CONSTANTS_DATA_14: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"object"));

pub static AST_STRING_CONSTANTS_DATA_10: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"return"));

pub static AST_STRING_CONSTANTS_DATA_8: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"source"));

pub static AST_STRING_CONSTANTS_DATA_7: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"string"));

pub static AST_STRING_CONSTANTS_DATA_6: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"symbol"));

pub static AST_STRING_CONSTANTS_DATA_5: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"target"));

pub static AST_STRING_CONSTANTS_DATA_29: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b".result"));

pub static AST_STRING_CONSTANTS_DATA_43: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"boolean"));

pub static AST_STRING_CONSTANTS_DATA_40: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"default"));

pub static AST_STRING_CONSTANTS_DATA_35: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b".default"));

pub static AST_STRING_CONSTANTS_DATA_22: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"function"));

impl AstValueFactory {
    #[inline(never)]
    pub unsafe fn get_one_byte_string_internal(&self, literal: Vector<u8>) -> Ptr<AstRawString> {
        if literal.length() == 1 {
            let key = *literal.index(0);
            if (key as i32) < AstStringConstants::MAX_ONE_CHAR_STRING_VALUE {
                return self.string_constants.one_character_string(key as i32);
            }
        }
        let raw_hash_field =
            StringHasher::hash_sequential_string(literal.begin(), literal.length() as u32, self.hash_seed, Ptr::null());
        self.get_string_u32(raw_hash_field, true, literal)
    }

    pub unsafe fn get_one_byte_string_from_buffer(&self, literal: Vector<u8>) -> Ptr<AstRawString> {
        let length = literal.size();
        if length <= 1 || length >= Self::SHORT_STRING_SIZE {
            return self.get_one_byte_string_internal(literal);
        }
        if self.short_strings.is_null() {
            if self.string_table.occupancy()
                < self.string_constants.string_table().occupancy().wrapping_add(Self::MIN_STRINGS_FOR_SHORT_STRINGS)
            {
                return self.get_one_byte_string_internal(literal);
            }
            let count: usize = 1 << Self::SHORT_STRING_BITS;
            self.m().short_strings = self.ast_raw_string_zone().allocate_array::<ShortString>(count);
            fill_n(self.short_strings, count, Ptr::to(&mut ShortString { low: 0, high: 0, string: Ptr::null() }));
        }
        let mask = GET_ONE_BYTE_STRING_FROM_BUFFER_MASK
            .p()
            .cast::<u8>()
            .add(Self::SHORT_STRING_SIZE)
            .offset((length as isize).wrapping_neg());
        let load = |bytes: Ptr<u8>| read_little_endian_value::<usize>(bytes.raw() as usize);
        let low: usize = load(literal.begin()) & load(mask);
        let high: usize = (load(literal.begin().add(8)) & load(mask.add(8))) | (length << 56);
        let hash = low.wrapping_add(high.wrapping_mul(0x9E3779B97F4A7C15)).wrapping_mul(0xD6E8FEB86659FD93);
        let entry = self.short_strings.add(hash.wrapping_shr((64 - Self::SHORT_STRING_BITS) as u32));
        if entry.low != low || entry.high != high {
            *entry.m() = ShortString { low, high, string: self.get_one_byte_string_internal(literal) };
        }
        entry.string
    }
}

pub static GET_ONE_BYTE_STRING_FROM_BUFFER_MASK: rt::Const<[u8; 32]> = rt::Const::new(rt::filled(
    [0xFFu8, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
    0u8,
));

impl AstValueFactory {
    pub unsafe fn get_two_byte_string_internal(&self, literal: Vector<u16>) -> Ptr<AstRawString> {
        // DCHECK(!String::is_one_byte(literal.begin(), literal.length()));
        let raw_hash_field =
            StringHasher::hash_sequential_string(literal.begin(), literal.length() as u32, self.hash_seed, Ptr::null());
        self.get_string_u32(raw_hash_field, false, Vector::cast(literal))
    }

    pub unsafe fn get_string(
        &self,
        literal: Tagged<String>,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> Ptr<AstRawString> {
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut content = literal.get_flat_content_with_access_guard(no_gc.p(), access_guard));
        if content.is_one_byte() {
            return self.get_one_byte_string_internal(content.to_one_byte_vector());
        }
        rt::dcheck!(content.is_two_byte());
        let vector = content.to_uc16_vector();
        if String::is_one_byte(vector.begin(), vector.length() as u32) {
            rt::object!(SmallVector<u8, 64>, one_byte = <SmallVector<u8, 64>>::construct_with_size::<{ INLINE_SIZE_64 }>(vector.length() as usize, rt::zeroed!(allocator<u8>)));
            copy_chars_u16_u8(one_byte.data_mut().raw(), vector.begin().raw(), vector.length() as usize);
            return self.get_one_byte_string_internal(Vector::with_data(one_byte.data_mut(), vector.length() as usize));
        }
        self.get_two_byte_string_internal(vector)
    }

    pub unsafe fn new_cons_string(&self) -> Ptr<AstConsString> { self.single_parse_zone().make(AstConsString::new()) }

    pub unsafe fn new_cons_string_with_str(&self, str_: Ptr<AstRawString>) -> Ptr<AstConsString> {
        self.new_cons_string().add_string(self.single_parse_zone(), str_)
    }

    pub unsafe fn new_cons_string_with_str1(
        &self,
        str1: Ptr<AstRawString>,
        str2: Ptr<AstRawString>,
    ) -> Ptr<AstConsString> {
        self.new_cons_string().add_string(self.single_parse_zone(), str1).add_string(self.single_parse_zone(), str2)
    }
}

pub trait Internalize<IsolateT>: Sized {
    unsafe fn internalize(&self, isolate: Ptr<IsolateT>);
}

impl AstValueFactory {
    /// Internalize all the strings in the factory, and prevent any more from being
    /// allocated. Multiple calls to Internalize are allowed, for simplicity, where
    /// subsequent calls are a no-op.
    pub unsafe fn internalize<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>)
    where
        AstRawString: Internalize<IsolateT>,
    {
        // Strings need to be internalized before values, because values refer to
        // strings.
        let mut current = self.strings;
        while !current.is_null() {
            let next = current.next();
            <AstRawString as Internalize<IsolateT>>::internalize(&current, isolate);
            current = next;
        }
        self.reset_strings();
    }

    pub unsafe fn get_string_u32(
        &self,
        raw_hash_field: u32,
        is_one_byte: bool,
        literal_bytes: Vector<u8>,
    ) -> Ptr<AstRawString> {
        // literal_bytes here points to whatever the user passed, and this is OK
        // because we use vector_compare (which checks the contents) to compare
        // against the AstRawStrings which are in the string_table. We should not
        // return this AstRawString.
        let mut key = AstRawString::new(is_one_byte, literal_bytes, raw_hash_field);
        let entry = self.string_table.lookup_or_insert_with_key_func(
            Ptr::to(&mut key.p()),
            key.hash(),
            move || -> Ptr<AstRawString> {
                // Copy literal contents for later comparison.
                let length = literal_bytes.length();
                let new_literal_bytes = self.ast_raw_string_zone().allocate_array::<u8>(length as usize);
                rt::memcpy(
                    new_literal_bytes.cast::<rt::c_void>(),
                    literal_bytes.begin().cast::<rt::c_void>(),
                    length as usize,
                );
                let new_string = self.ast_raw_string_zone().make(AstRawString::new(
                    is_one_byte,
                    Vector::with_data(new_literal_bytes, length as usize),
                    raw_hash_field,
                ));
                check_not_null!(new_string, c"(new_string) != nullptr");
                self.add_string(new_string);
                new_string
            },
            || -> NoHashMapValue { rt::zeroed!(NoHashMapValue) },
        );
        entry.key
    }
}
