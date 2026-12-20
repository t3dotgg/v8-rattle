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

use std::ptr;
use crate::imports::strncmp;
use crate::include::v8_maybe::Dtor;
use crate::lib::forward_list::ForwardListAstRawString;
use crate::lib::memory::allocator;
use crate::src::ast::{ast, modules};
use crate::src::base::bit_field::{BIT_FIELD_MASK_2, BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::hashmap::{AstRawStringMap, DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy};
use crate::src::base::hashmap_entry::NoHashMapValue;
use crate::src::base::logging::check_not_null;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{ConstVector, one_byte_vector};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType, PtrComprCageBase};
use crate::src::copies::base::small_vector::INLINE_SIZE_64;
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory;
use crate::src::heap::factory_base::{
    AllocateRawWithImmortalMap, AllocationTypeForInPlaceInternalizableString, CanAllocateInReadOnlySpace, FactoryBase,
    IndirectHandle, Isolate, NewConsString, NewRawStringWithMap, ReadOnlyRoots, StringTable,
};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::intl_objects::IsEqualTo;
use crate::src::objects::name::Name;
use crate::src::objects::off_heap_hash_table::New;
use crate::src::objects::string::{
    EqualityType, FlatContent, InternalizedString, OneByteStringKey, SeqOneByteString, SeqTwoByteString,
    SharedStringAccessGuardIfNeeded, String, TwoByteStringKey,
};
use crate::src::objects::tagged::Tagged;
use crate::src::roots::roots::get_read_only_roots;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::utils::memcopy::{copy_chars_u16_u16, copy_chars_u16_u8, copy_chars_u8_u16_2, copy_chars_u8_u8};
use crate::src::utils::utils::{
    GetNext, HasMore, compare_chars_equal_unsigned_u16_u16, compare_chars_equal_unsigned_u16_u8,
    compare_chars_equal_unsigned_u8_u16, compare_chars_equal_unsigned_u8_u8, compare_chars_unsigned_u16_u16,
    compare_chars_unsigned_u16_u8, compare_chars_unsigned_u8_u16, compare_chars_unsigned_u8_u8, string_to_index,
};
use crate::src::zone::zone::Zone;
#[cfg(feature = "dchecks")]
use crate::{src::base::thread_id::ThreadId};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstRawString {
    pub next: *mut AstRawString,
    /// Memory owned by Zone.
    pub literal_bytes: ConstVector<u8>,
    pub raw_hash_field: u32,
    pub is_one_byte: bool,
}

impl AstRawString {
    #[inline(always)]
    pub unsafe fn string_value(&self) -> *mut Handle<InternalizedString> {
        &raw const self.next as *mut Handle<InternalizedString>
    }
}

impl AstRawString {
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).literal_bytes.length() == 0 }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        if Self::is_one_byte(this) { (*this).literal_bytes.length() } else { (*this).literal_bytes.length() / 2 }
    }

    /// Access the physical representation:
    #[inline]
    pub unsafe fn is_one_byte(this: *const Self) -> bool { (*this).is_one_byte }

    #[inline]
    pub unsafe fn byte_length(this: *const Self) -> i32 { (*this).literal_bytes.length() }

    #[inline]
    pub unsafe fn raw_data(this: *const Self) -> *const u8 { (*this).literal_bytes.begin() }

    #[inline]
    pub unsafe fn is_private_name(this: *const Self) -> bool {
        Self::length(this) > 0 && Self::first_character(this) == b'#' as u16
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> u32 {
        // Hash field must be computed.
        rt::dcheck!(((*this).raw_hash_field & Name::HASH_NOT_COMPUTED_MASK as u32) == 0);
        BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>((*this).raw_hash_field)
    }

    /// This function can be called after internalizing.
    #[inline(always)]
    // DCHECK(has_string);
    pub unsafe fn string(this: *const Self) -> Handle<InternalizedString> { *(*this).string_value() }

    /// Members accessed only by the AstValueFactory & related classes:
    #[inline]
    pub unsafe fn new(is_one_byte: bool, literal_bytes: ConstVector<u8>, raw_hash_field: u32) -> Self {
        Self { next: ptr::null_mut(), literal_bytes, raw_hash_field, is_one_byte }
    }

    #[inline]
    // DCHECK(!has_string);
    pub unsafe fn next(this: *mut Self) -> *mut Self { (*this).next }

    #[inline]
    // DCHECK(!has_string);
    pub unsafe fn next_location(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next }

    #[inline]
    pub unsafe fn set_string(this: *mut Self, string: Handle<InternalizedString>) {
        rt::dcheck!(!string.base.is_null());
        // DCHECK(!has_string);
        *(*this).string_value() = string;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstConsString {
    pub string: Handle<String>,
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
    pub string: *const AstRawString,
    pub next: *mut AstConsStringSegment,
}

impl AstConsString {
    #[inline]
    pub unsafe fn add_string(this: *mut Self, zone: *mut Zone, s: *const AstRawString) -> *mut Self {
        if AstRawString::is_empty(s) {
            return this;
        }
        if !Self::is_empty(this) {
            // We're putting the new string to the head of the list, meaning
            // the string segments will be in reverse order.
            let tmp = Zone::make(zone, (*this).segment);
            (*this).segment.next = tmp;
        }
        (*this).segment.string = s;
        this
    }

    #[inline]
    // DCHECK_IMPLIES(segment.string == nullptr, segment.next == nullptr);
    // DCHECK_IMPLIES(segment.string != nullptr, !segment.string->IsEmpty());
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).segment.string.is_null() }

    #[inline]
    pub unsafe fn get_string<IsolateT: Copy, T: Copy>(this: *mut Self, isolate: *mut IsolateT) -> Handle<String>
    where
        FactoryBase<T>: EmptyString + NewConsString,
        IsolateT: Factory<T>,
    {
        if (*this).string.base.is_null() {
            (*this).string = Self::allocate::<_, T>(this, isolate);
        }
        (*this).string
    }

    pub unsafe fn allocate<IsolateT: Copy, T: Copy>(this: *const Self, isolate: *mut IsolateT) -> Handle<String>
    where
        FactoryBase<T>: EmptyString + NewConsString,
        IsolateT: Factory<T>,
    {
        // DCHECK(string.is_null());
        if Self::is_empty(this) {
            return Handle::from_handle(<FactoryBase<T> as EmptyString>::empty_string(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            ));
        }
        // AstRawStrings are internalized before AstConsStrings are allocated, so
        // AstRawString::string() will just work.
        let mut tmp = Handle::<String>::from_handle(AstRawString::string((*this).segment.string));
        let mut current = (*this).segment.next;
        while !current.is_null() {
            tmp = FactoryBase::<T>::new_cons_string(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                AstRawString::string((*current).string),
                tmp,
                AllocationType::Old,
            )
            .to_handle_checked();
            current = (*current).next;
        }
        tmp
    }

    pub unsafe fn allocate_flat<IsolateT: Copy, T: Copy>(this: *const Self, isolate: *mut IsolateT) -> Handle<String>
    where
        FactoryBase<T>:
            EmptyString + ReadOnlyRoots + NewRawStringWithMap<SeqOneByteString> + NewRawStringWithMap<SeqTwoByteString>,
        IsolateT: Factory<T>,
        T: AllocationTypeForInPlaceInternalizableString,
    {
        if Self::is_empty(this) {
            return Handle::from_handle(<FactoryBase<T> as EmptyString>::empty_string(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            ));
        }
        if (*this).segment.next.is_null() {
            return Handle::from_handle(AstRawString::string((*this).segment.string));
        }
        let mut result_length: i32 = 0;
        let mut is_one_byte = true;
        let mut current = &raw const (*this).segment;
        while !current.is_null() {
            result_length = result_length.wrapping_add(AstRawString::length((*current).string));
            is_one_byte = is_one_byte && AstRawString::is_one_byte((*current).string);
            current = (*current).next;
        }
        if is_one_byte {
            let result = FactoryBase::<T>::new_raw_one_byte_string(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                result_length as u32,
                AllocationType::Old,
                AllocationHint::new(),
            )
            .to_handle_checked();
            let no_gc = DisallowGarbageCollection::new();
            let mut dest: *mut u8 = {
                rt::temp!(t, SharedStringAccessGuardIfNeeded);
                let object = result.arrow().arrow();
                SharedStringAccessGuardIfNeeded::not_needed(t.p());
                SeqOneByteString::get_chars_with_access_guard(object, no_gc, t.live()).offset(result_length as isize)
            };
            let mut current = &raw const (*this).segment;
            while !current.is_null() {
                let length = AstRawString::length((*current).string);
                dest = dest.offset((length as isize).wrapping_neg());
                copy_chars_u8_u8(dest, AstRawString::raw_data((*current).string), length as usize);
                current = (*current).next;
            }
            // DCHECK_EQ(dest, result->GetChars(no_gc, SharedStringAccessGuardIfNeeded::not_needed()));
            return Handle::from_handle(result);
        }
        let result = FactoryBase::<T>::new_raw_two_byte_string(
            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            result_length as u32,
            AllocationType::Old,
            AllocationHint::new(),
        )
        .to_handle_checked();
        let no_gc = DisallowGarbageCollection::new();
        let mut dest: *mut u16 = {
            rt::temp!(t, SharedStringAccessGuardIfNeeded);
            let object = result.arrow().arrow();
            SharedStringAccessGuardIfNeeded::not_needed(t.p());
            SeqTwoByteString::get_chars_with_access_guard(object, no_gc, t.live()).offset(result_length as isize)
        };
        let mut current = &raw const (*this).segment;
        while !current.is_null() {
            let length = AstRawString::length((*current).string);
            dest = dest.offset((length as isize).wrapping_neg());
            if AstRawString::is_one_byte((*current).string) {
                copy_chars_u8_u16_2(dest, AstRawString::raw_data((*current).string), length as usize);
            } else {
                copy_chars_u16_u16(dest, AstRawString::raw_data((*current).string) as *const u16, length as usize);
            }
            current = (*current).next;
        }
        // DCHECK_EQ(dest, result->GetChars(no_gc, SharedStringAccessGuardIfNeeded::not_needed()));
        Handle::from_handle(result)
    }

    #[inline]
    pub unsafe fn last(this: *const Self) -> *const AstRawString { (*this).segment.string }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { string: Handle::new(), segment: AstConsStringSegment { string: ptr::null(), next: ptr::null_mut() } }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstBigInt {
    pub bigint: *const i8,
}

impl AstBigInt {
    /// |bigint| must be a NUL-terminated string of ASCII characters
    /// representing a BigInt (suitable for passing to BigIntLiteral()
    /// from conversions.h).
    #[inline]
    pub unsafe fn new(bigint: *const i8) -> Self { Self { bigint } }

    #[inline]
    pub unsafe fn c_str(self) -> *const i8 { self.bigint }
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
        lookup_key: *const AstRawString,
        entry_key: *const AstRawString,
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
    pub ascii_nul_string: *mut AstRawString,
    pub ascii_soh_string: *mut AstRawString,
    pub ascii_stx_string: *mut AstRawString,
    pub ascii_etx_string: *mut AstRawString,
    pub ascii_eot_string: *mut AstRawString,
    pub ascii_enq_string: *mut AstRawString,
    pub ascii_ack_string: *mut AstRawString,
    pub ascii_bel_string: *mut AstRawString,
    pub ascii_bs_string: *mut AstRawString,
    pub ascii_ht_string: *mut AstRawString,
    pub ascii_lf_string: *mut AstRawString,
    pub ascii_vt_string: *mut AstRawString,
    pub ascii_ff_string: *mut AstRawString,
    pub ascii_cr_string: *mut AstRawString,
    pub ascii_so_string: *mut AstRawString,
    pub ascii_si_string: *mut AstRawString,
    pub ascii_dle_string: *mut AstRawString,
    pub ascii_dc1_string: *mut AstRawString,
    pub ascii_dc2_string: *mut AstRawString,
    pub ascii_dc3_string: *mut AstRawString,
    pub ascii_dc4_string: *mut AstRawString,
    pub ascii_nak_string: *mut AstRawString,
    pub ascii_syn_string: *mut AstRawString,
    pub ascii_etb_string: *mut AstRawString,
    pub ascii_can_string: *mut AstRawString,
    pub ascii_em_string: *mut AstRawString,
    pub ascii_sub_string: *mut AstRawString,
    pub ascii_esc_string: *mut AstRawString,
    pub ascii_fs_string: *mut AstRawString,
    pub ascii_gs_string: *mut AstRawString,
    pub ascii_rs_string: *mut AstRawString,
    pub ascii_us_string: *mut AstRawString,
    pub space_string: *mut AstRawString,
    pub exclamation_mark_string: *mut AstRawString,
    pub double_quotes_string: *mut AstRawString,
    pub hash_string: *mut AstRawString,
    pub dollar_string: *mut AstRawString,
    pub percent_sign_string: *mut AstRawString,
    pub ampersand_string: *mut AstRawString,
    pub single_quote_string: *mut AstRawString,
    pub open_parenthesis_string: *mut AstRawString,
    pub close_parenthesis_string: *mut AstRawString,
    pub asterisk_string: *mut AstRawString,
    pub plus_string: *mut AstRawString,
    pub comma_string: *mut AstRawString,
    pub minus_string: *mut AstRawString,
    pub dot_string: *mut AstRawString,
    pub slash_string: *mut AstRawString,
    pub zero_string: *mut AstRawString,
    pub one_string: *mut AstRawString,
    pub two_string: *mut AstRawString,
    pub three_string: *mut AstRawString,
    pub four_string: *mut AstRawString,
    pub five_string: *mut AstRawString,
    pub six_string: *mut AstRawString,
    pub seven_string: *mut AstRawString,
    pub eight_string: *mut AstRawString,
    pub nine_string: *mut AstRawString,
    pub colon_string: *mut AstRawString,
    pub semicolon_string: *mut AstRawString,
    pub less_than_string: *mut AstRawString,
    pub equals_string: *mut AstRawString,
    pub greater_than_string: *mut AstRawString,
    pub question_mark_string: *mut AstRawString,
    pub at_sign_string: *mut AstRawString,
    pub a_string: *mut AstRawString,
    pub b_string: *mut AstRawString,
    pub c_string: *mut AstRawString,
    pub d_string: *mut AstRawString,
    pub e_string: *mut AstRawString,
    pub f_string: *mut AstRawString,
    pub g_string: *mut AstRawString,
    pub h_string: *mut AstRawString,
    pub i_string: *mut AstRawString,
    pub j_string: *mut AstRawString,
    pub k_string: *mut AstRawString,
    pub l_string: *mut AstRawString,
    pub m_string: *mut AstRawString,
    pub n_string: *mut AstRawString,
    pub o_string: *mut AstRawString,
    pub p_string: *mut AstRawString,
    pub q_string: *mut AstRawString,
    pub r_string: *mut AstRawString,
    pub s_string: *mut AstRawString,
    pub t_string: *mut AstRawString,
    pub u_string: *mut AstRawString,
    pub v_string: *mut AstRawString,
    pub w_string: *mut AstRawString,
    pub x_string: *mut AstRawString,
    pub y_string: *mut AstRawString,
    pub z_string: *mut AstRawString,
    pub open_bracket_string: *mut AstRawString,
    pub backslash_string: *mut AstRawString,
    pub close_bracket_string: *mut AstRawString,
    pub caret_string: *mut AstRawString,
    pub underscore_string: *mut AstRawString,
    pub backtick_string: *mut AstRawString,
    pub a_string_: *mut AstRawString,
    pub b_string_: *mut AstRawString,
    pub c_string_: *mut AstRawString,
    pub d_string_: *mut AstRawString,
    pub e_string_: *mut AstRawString,
    pub f_string_: *mut AstRawString,
    pub g_string_: *mut AstRawString,
    pub h_string_: *mut AstRawString,
    pub i_string_: *mut AstRawString,
    pub j_string_: *mut AstRawString,
    pub k_string_: *mut AstRawString,
    pub l_string_: *mut AstRawString,
    pub m_string_: *mut AstRawString,
    pub n_string_: *mut AstRawString,
    pub o_string_: *mut AstRawString,
    pub p_string_: *mut AstRawString,
    pub q_string_: *mut AstRawString,
    pub r_string_: *mut AstRawString,
    pub s_string_: *mut AstRawString,
    pub t_string_: *mut AstRawString,
    pub u_string_: *mut AstRawString,
    pub v_string_: *mut AstRawString,
    pub w_string_: *mut AstRawString,
    pub x_string_: *mut AstRawString,
    pub y_string_: *mut AstRawString,
    pub z_string_: *mut AstRawString,
    pub open_brace_string: *mut AstRawString,
    pub pipe_string: *mut AstRawString,
    pub close_brace_string: *mut AstRawString,
    pub tilde_string: *mut AstRawString,
    pub ascii_del_string: *mut AstRawString,
    pub anonymous_string: *mut AstRawString,
    pub arguments_string: *mut AstRawString,
    pub as_string: *mut AstRawString,
    pub assert_string: *mut AstRawString,
    pub async_string: *mut AstRawString,
    pub bigint_string: *mut AstRawString,
    pub boolean_string: *mut AstRawString,
    pub computed_string: *mut AstRawString,
    pub constructor_string: *mut AstRawString,
    pub default_string: *mut AstRawString,
    pub defer_string: *mut AstRawString,
    pub done_string: *mut AstRawString,
    pub dot_brand_string: *mut AstRawString,
    pub dot_catch_string: *mut AstRawString,
    pub dot_default_string: *mut AstRawString,
    pub dot_for_string: *mut AstRawString,
    pub dot_generator_object_string: *mut AstRawString,
    pub dot_home_object_string: *mut AstRawString,
    pub dot_new_target_string: *mut AstRawString,
    pub dot_repl_result_string: *mut AstRawString,
    pub dot_result_string: *mut AstRawString,
    pub dot_static_home_object_string: *mut AstRawString,
    pub dot_switch_tag_string: *mut AstRawString,
    pub dot_this_function_string: *mut AstRawString,
    pub empty_string: *mut AstRawString,
    pub eval_string: *mut AstRawString,
    pub from_string: *mut AstRawString,
    pub function_string: *mut AstRawString,
    pub get_space_string: *mut AstRawString,
    pub length_string: *mut AstRawString,
    pub let_string: *mut AstRawString,
    pub meta_string: *mut AstRawString,
    pub native_string: *mut AstRawString,
    pub next_string: *mut AstRawString,
    pub number_string: *mut AstRawString,
    pub object_string: *mut AstRawString,
    pub private_constructor_string: *mut AstRawString,
    pub proto_string: *mut AstRawString,
    pub prototype_string: *mut AstRawString,
    pub return_string: *mut AstRawString,
    pub set_space_string: *mut AstRawString,
    pub source_string: *mut AstRawString,
    pub string_string: *mut AstRawString,
    pub symbol_string: *mut AstRawString,
    pub target_string: *mut AstRawString,
    pub this_string: *mut AstRawString,
    pub throw_string: *mut AstRawString,
    pub undefined_string: *mut AstRawString,
    pub value_string: *mut AstRawString,
}

impl AstStringConstants {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AstRawStringMap::destroy(&raw mut (*this).string_table);
        Zone::destroy(&raw mut (*this).zone);
    }

    pub const MAX_ONE_CHAR_STRING_VALUE: i32 = 128;

    #[inline]
    pub unsafe fn anonymous_string(this: *const Self) -> *const AstRawString { (*this).anonymous_string }

    #[inline]
    pub unsafe fn arguments_string(this: *const Self) -> *const AstRawString { (*this).arguments_string }

    #[inline]
    pub unsafe fn as_string(this: *const Self) -> *const AstRawString { (*this).as_string }

    #[inline]
    pub unsafe fn bigint_string(this: *const Self) -> *const AstRawString { (*this).bigint_string }

    #[inline]
    pub unsafe fn boolean_string(this: *const Self) -> *const AstRawString { (*this).boolean_string }

    #[inline]
    pub unsafe fn computed_string(this: *const Self) -> *const AstRawString { (*this).computed_string }

    #[inline]
    pub unsafe fn constructor_string(this: *const Self) -> *const AstRawString { (*this).constructor_string }

    #[inline]
    pub unsafe fn default_string(this: *const Self) -> *const AstRawString { (*this).default_string }

    #[inline]
    pub unsafe fn defer_string(this: *const Self) -> *const AstRawString { (*this).defer_string }

    #[inline]
    pub unsafe fn done_string(this: *const Self) -> *const AstRawString { (*this).done_string }

    #[inline]
    pub unsafe fn dot_brand_string(this: *const Self) -> *const AstRawString { (*this).dot_brand_string }

    #[inline]
    pub unsafe fn dot_catch_string(this: *const Self) -> *const AstRawString { (*this).dot_catch_string }

    #[inline]
    pub unsafe fn dot_default_string(this: *const Self) -> *const AstRawString { (*this).dot_default_string }

    #[inline]
    pub unsafe fn dot_for_string(this: *const Self) -> *const AstRawString { (*this).dot_for_string }

    #[inline]
    pub unsafe fn dot_generator_object_string(this: *const Self) -> *const AstRawString {
        (*this).dot_generator_object_string
    }

    #[inline]
    pub unsafe fn dot_home_object_string(this: *const Self) -> *const AstRawString { (*this).dot_home_object_string }

    #[inline]
    pub unsafe fn dot_new_target_string(this: *const Self) -> *const AstRawString { (*this).dot_new_target_string }

    #[inline]
    pub unsafe fn dot_repl_result_string(this: *const Self) -> *const AstRawString { (*this).dot_repl_result_string }

    #[inline]
    pub unsafe fn dot_result_string(this: *const Self) -> *const AstRawString { (*this).dot_result_string }

    #[inline]
    pub unsafe fn dot_static_home_object_string(this: *const Self) -> *const AstRawString {
        (*this).dot_static_home_object_string
    }

    #[inline]
    pub unsafe fn dot_string(this: *const Self) -> *const AstRawString { (*this).dot_string }

    #[inline]
    pub unsafe fn dot_switch_tag_string(this: *const Self) -> *const AstRawString { (*this).dot_switch_tag_string }

    #[inline]
    pub unsafe fn dot_this_function_string(this: *const Self) -> *const AstRawString {
        (*this).dot_this_function_string
    }

    #[inline]
    pub unsafe fn empty_string(this: *const Self) -> *const AstRawString { (*this).empty_string }

    #[inline]
    pub unsafe fn eval_string(this: *const Self) -> *const AstRawString { (*this).eval_string }

    #[inline]
    pub unsafe fn from_string(this: *const Self) -> *const AstRawString { (*this).from_string }

    #[inline]
    pub unsafe fn function_string(this: *const Self) -> *const AstRawString { (*this).function_string }

    #[inline]
    pub unsafe fn get_space_string(this: *const Self) -> *const AstRawString { (*this).get_space_string }

    #[inline]
    pub unsafe fn length_string(this: *const Self) -> *const AstRawString { (*this).length_string }

    #[inline]
    pub unsafe fn let_string(this: *const Self) -> *const AstRawString { (*this).let_string }

    #[inline]
    pub unsafe fn meta_string(this: *const Self) -> *const AstRawString { (*this).meta_string }

    #[inline]
    pub unsafe fn native_string(this: *const Self) -> *const AstRawString { (*this).native_string }

    #[inline]
    pub unsafe fn next_string(this: *const Self) -> *const AstRawString { (*this).next_string }

    #[inline]
    pub unsafe fn number_string(this: *const Self) -> *const AstRawString { (*this).number_string }

    #[inline]
    pub unsafe fn object_string(this: *const Self) -> *const AstRawString { (*this).object_string }

    #[inline]
    pub unsafe fn private_constructor_string(this: *const Self) -> *const AstRawString {
        (*this).private_constructor_string
    }

    #[inline]
    pub unsafe fn proto_string(this: *const Self) -> *const AstRawString { (*this).proto_string }

    #[inline]
    pub unsafe fn prototype_string(this: *const Self) -> *const AstRawString { (*this).prototype_string }

    #[inline]
    pub unsafe fn return_string(this: *const Self) -> *const AstRawString { (*this).return_string }

    #[inline]
    pub unsafe fn set_space_string(this: *const Self) -> *const AstRawString { (*this).set_space_string }

    #[inline]
    pub unsafe fn source_string(this: *const Self) -> *const AstRawString { (*this).source_string }

    #[inline]
    pub unsafe fn string_string(this: *const Self) -> *const AstRawString { (*this).string_string }

    #[inline]
    pub unsafe fn symbol_string(this: *const Self) -> *const AstRawString { (*this).symbol_string }

    #[inline]
    pub unsafe fn target_string(this: *const Self) -> *const AstRawString { (*this).target_string }

    #[inline]
    pub unsafe fn this_string(this: *const Self) -> *const AstRawString { (*this).this_string }

    #[inline]
    pub unsafe fn throw_string(this: *const Self) -> *const AstRawString { (*this).throw_string }

    #[inline]
    pub unsafe fn undefined_string(this: *const Self) -> *const AstRawString { (*this).undefined_string }

    #[inline]
    pub unsafe fn value_string(this: *const Self) -> *const AstRawString { (*this).value_string }

    #[inline]
    pub unsafe fn string_table(this: *const Self) -> *const AstRawStringMap { &raw const (*this).string_table }

    #[inline]
    // DCHECK_GE(c, 0);
    // DCHECK_LT(c, MAX_ONE_CHAR_STRING_VALUE);
    pub unsafe fn one_character_string(this: *const Self, c: i32) -> *const AstRawString {
        *(&raw const (*this).ascii_nul_string).offset(c as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueFactory {
    /// All strings are copied here.
    pub string_table: AstRawStringMap,
    pub strings: *mut AstRawString,
    pub strings_end: *mut *mut AstRawString,
    /// Holds constant string values which are shared across the isolate.
    pub string_constants: *const AstStringConstants,
    pub empty_cons_string: *mut AstConsString,
    pub ast_raw_string_zone: *mut Zone,
    pub single_parse_zone: *mut Zone,
    pub hash_seed: HashSeed,
}

impl AstValueFactory {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstRawStringMap::destroy(&raw mut (*this).string_table); }
}

rt::forward!(AstValueFactory as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl AstValueFactory {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        string_constants: *const AstStringConstants,
        hash_seed: HashSeed,
    ) {
        Self::construct_with_single_parse_zone(this, zone, zone, string_constants, hash_seed);
    }

    #[inline]
    pub unsafe fn construct_with_single_parse_zone(
        this: *mut Self,
        ast_raw_string_zone: *mut Zone,
        single_parse_zone: *mut Zone,
        string_constants: *const AstStringConstants,
        hash_seed: HashSeed,
    ) {
        AstRawStringMap::construct(
            &raw mut (*this).string_table,
            AstStringConstants::string_table(string_constants),
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).strings = ptr::null_mut();
        (*this).strings_end = &raw mut (*this).strings;
        (*this).string_constants = string_constants;
        (*this).empty_cons_string = ptr::null_mut();
        (*this).ast_raw_string_zone = ast_raw_string_zone;
        (*this).single_parse_zone = single_parse_zone;
        (*this).hash_seed = hash_seed;
        rt::dcheck!(!(*this).ast_raw_string_zone.is_null());
        rt::dcheck!(!(*this).single_parse_zone.is_null());
        // DCHECK_EQ(hash_seed, string_constants->hash_seed());
        // Allocate the empty ConsString in the AstRawString Zone instead of the
        // single parse Zone like other ConsStrings, because unlike those it can be
        // reused across parses.
        (*this).empty_cons_string = Zone::make((*this).ast_raw_string_zone, AstConsString::new());
    }

    #[inline]
    // DCHECK_NOT_NULL(ast_raw_string_zone);
    pub unsafe fn ast_raw_string_zone(this: *const Self) -> *mut Zone { (*this).ast_raw_string_zone }

    #[inline]
    // DCHECK_NOT_NULL(single_parse_zone);
    pub unsafe fn single_parse_zone(this: *const Self) -> *mut Zone { (*this).single_parse_zone }

    #[inline]
    pub unsafe fn get_one_byte_string(this: *mut Self, literal: ConstVector<u8>) -> *const AstRawString {
        Self::get_one_byte_string_internal(this, literal)
    }

    #[inline]
    pub unsafe fn get_one_byte_string_str(this: *mut Self, string: *const i8) -> *const AstRawString {
        Self::get_one_byte_string(this, one_byte_vector(string))
    }

    #[inline]
    pub unsafe fn get_two_byte_string(this: *mut Self, literal: ConstVector<u16>) -> *const AstRawString {
        Self::get_two_byte_string_internal(this, literal)
    }

    #[inline]
    pub unsafe fn arguments_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::arguments_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn as_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::as_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn computed_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::computed_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn constructor_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::constructor_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn default_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::default_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn defer_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::defer_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn dot_brand_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_brand_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn dot_catch_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_catch_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn dot_default_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_default_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn dot_for_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_for_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn dot_generator_object_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_generator_object_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn dot_home_object_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_home_object_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn dot_new_target_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_new_target_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn dot_repl_result_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_repl_result_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn dot_result_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_result_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn dot_static_home_object_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_static_home_object_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn dot_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn dot_switch_tag_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_switch_tag_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn dot_this_function_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_this_function_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn empty_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::empty_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn eval_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::eval_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn from_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::from_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn get_space_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::get_space_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn let_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::let_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn meta_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::meta_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn native_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::native_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn private_constructor_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::private_constructor_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn proto_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::proto_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn prototype_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::prototype_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn set_space_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::set_space_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn source_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::source_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn target_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::target_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn this_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::this_string((*this).string_constants)
    }

    #[inline]
    pub unsafe fn empty_cons_string(this: *const Self) -> *mut AstConsString { (*this).empty_cons_string }

    #[inline]
    pub unsafe fn add_string(this: *mut Self, string: *mut AstRawString) -> *mut AstRawString {
        *(*this).strings_end = string;
        (*this).strings_end = AstRawString::next_location(string);
        string
    }

    #[inline]
    pub unsafe fn reset_strings(this: *mut Self) {
        (*this).strings = ptr::null_mut();
        (*this).strings_end = &raw mut (*this).strings;
    }
}

impl rt::Destroy for AstValueFactory {
    #[inline(always)]
    unsafe fn destroy(this: *mut AstValueFactory) { AstValueFactory::destroy(this) }
}

/// For using string_to_index.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteStringStream {
    pub literal_bytes: ConstVector<u8>,
    pub pos: i32,
}

impl OneByteStringStream {
    #[inline]
    pub unsafe fn new(lb: ConstVector<u8>) -> Self { Self { literal_bytes: lb, pos: 0 } }

    #[inline]
    pub unsafe fn has_more(this: *mut Self) -> bool { (*this).pos < (*this).literal_bytes.length() }

    #[inline]
    pub unsafe fn get_next(this: *mut Self) -> u16 {
        let v = (*this).pos;
        (*this).pos = v.wrapping_add(1);
        let a = v as usize;
        *(*this).literal_bytes.index(a) as u16
    }
}

rt::forward!(OneByteStringStream as HasMore: has_more(this: *mut Self) -> bool = Self::has_more);
rt::forward!(OneByteStringStream as GetNext: get_next(this: *mut Self) -> u16 = Self::get_next);

impl AstRawString {
    pub unsafe fn internalize<IsolateT: Copy, T: Copy>(this: *mut Self, isolate: *mut IsolateT)
    where
        FactoryBase<T>: EmptyString + ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<IsolateT>,
        IsolateT: Factory<T> + StringTable,
        DirectHandle<InternalizedString>: IndirectHandle<IsolateT, InternalizedString>,
        PtrComprCageBase: New<IsolateT>,
        String: IsEqualTo<u8, IsolateT, { EqualityType::NoLengthCheck as i32 }>
            + IsEqualTo<u16, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        T: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: modules::Handle<IsolateT, SeqOneByteString>,
        Tagged<SeqTwoByteString>: modules::Handle<IsolateT, SeqTwoByteString>,
    {
        // DCHECK(!has_string);
        if (*this).literal_bytes.empty() {
            Self::set_string(
                this,
                <FactoryBase<T> as EmptyString>::empty_string(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>
                ),
            );
        } else if Self::is_one_byte(this) {
            let mut key = OneByteStringKey::new((*this).raw_hash_field as i32, (*this).literal_bytes, false);
            Self::set_string(
                this,
                FactoryBase::<T>::internalize_string_with_key::<OneByteStringKey, IsolateT, T>(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                    &raw mut key,
                ),
            );
        } else {
            let mut key = TwoByteStringKey::new(
                (*this).raw_hash_field as i32,
                ConstVector::cast_const((*this).literal_bytes),
                false,
            );
            Self::set_string(
                this,
                FactoryBase::<T>::internalize_string_with_key::<TwoByteStringKey, IsolateT, T>(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                    &raw mut key,
                ),
            );
        }
    }
}

pub trait Factory<T>: Sized {
    unsafe fn factory(this: *mut Self) -> *mut T;
}

pub trait EmptyString: Sized {
    unsafe fn empty_string(this: *mut Self) -> Handle<InternalizedString>;
}

impl AstRawString {
    pub unsafe fn as_array_index(this: *const Self, index: *mut u32) -> bool {
        // The StringHasher will set up the hash. Bail out early if we know it
        // can't be convertible to an array index.
        if !Self::is_integer_index(this) {
            return false;
        }
        rt::dcheck!(Self::is_one_byte(this));
        if Self::length(this) <= Name::MAX_CACHED_ARRAY_INDEX_LENGTH {
            *index = StringHasher::decode_array_index_from_hash_field_with_seed(
                (*this).raw_hash_field,
                HashSeed::from_read_only_roots(get_read_only_roots()),
            );
            return true;
        }
        // Might be an index, but too big to cache it. Do the slow conversion. This
        // might fail if the string is outside uint32_t (but within "safe integer")
        // range.
        let mut stream = OneByteStringStream::new((*this).literal_bytes);
        string_to_index(&raw mut stream, index)
    }

    pub unsafe fn is_integer_index(this: *const Self) -> bool { Name::is_integer_index((*this).raw_hash_field) }

    pub unsafe fn is_one_byte_equal_to(this: *const Self, data: *const i8) -> bool {
        if !Self::is_one_byte(this) {
            return false;
        }
        let length = (*this).literal_bytes.size();
        if length != rt::strlen(data) {
            return false;
        }
        0 == strncmp((*this).literal_bytes.begin() as *const i8, data, length)
    }

    pub unsafe fn first_character(this: *const Self) -> u16 {
        if Self::is_one_byte(this) {
            return *(*this).literal_bytes.index(0) as u16;
        }
        let c = (*this).literal_bytes.begin() as *const u16;
        *c
    }

    pub unsafe fn equal(lhs: *const Self, rhs: *const Self) -> bool {
        rt::dcheck!(Self::hash(lhs) == Self::hash(rhs));
        if Self::length(lhs) != Self::length(rhs) {
            return false;
        }
        if Self::length(lhs) == 0 {
            return true;
        }
        let l = Self::raw_data(lhs);
        let r = Self::raw_data(rhs);
        let length = Self::length(rhs) as usize;
        if Self::is_one_byte(lhs) {
            if Self::is_one_byte(rhs) {
                compare_chars_equal_unsigned_u8_u8(l, r, length)
            } else {
                compare_chars_equal_unsigned_u8_u16(l, r as *const u16, length)
            }
        } else if Self::is_one_byte(rhs) {
            compare_chars_equal_unsigned_u16_u8(l as *const u16, r, length)
        } else {
            compare_chars_equal_unsigned_u16_u16(l as *const u16, r as *const u16, length)
        }
    }

    /// Returns 0 if lhs is equal to rhs.
    /// Returns <0 if lhs is less than rhs in code point order.
    /// Returns >0 if lhs is greater than than rhs in code point order.
    pub unsafe fn compare(lhs: *const Self, rhs: *const Self) -> i32 {
        // Fast path for equal pointers.
        if lhs == rhs {
            return 0;
        }
        let lhs_data = Self::raw_data(lhs);
        let rhs_data = Self::raw_data(rhs);
        let length = Self::length(lhs).min(Self::length(rhs)) as usize;
        // Code point order by contents.
        if Self::is_one_byte(lhs) {
            if Self::is_one_byte(rhs) {
                let result = compare_chars_unsigned_u8_u8(lhs_data, rhs_data, length);
                if result != 0 {
                    return result;
                }
            } else {
                let result = compare_chars_unsigned_u8_u16(lhs_data, rhs_data as *const u16, length);
                if result != 0 {
                    return result;
                }
            }
        } else if Self::is_one_byte(rhs) {
            let result = compare_chars_unsigned_u16_u8(lhs_data as *const u16, rhs_data, length);
            if result != 0 {
                return result;
            }
        } else {
            let result = compare_chars_unsigned_u16_u16(lhs_data as *const u16, rhs_data as *const u16, length);
            if result != 0 {
                return result;
            }
        }
        Self::byte_length(lhs).wrapping_sub(Self::byte_length(rhs))
    }
}

impl AstConsString {
    pub unsafe fn to_raw_strings(ret: *mut ForwardListAstRawString, this: *const Self) {
        *ret = ForwardListAstRawString::new();
        let _result = rt::guard(ret);
        if Self::is_empty(this) {
            core::mem::forget(_result);
            return;
        }
        ForwardListAstRawString::emplace_front::<*const *const AstRawString, _>(ret, &raw const (*this).segment.string);
        let mut current = (*this).segment.next;
        while !current.is_null() {
            ForwardListAstRawString::emplace_front::<*mut *const AstRawString, _>(ret, &raw mut (*current).string);
            current = (*current).next;
        }
        core::mem::forget(_result);
    }
}

impl AstStringConstants {
    pub unsafe fn construct(this: *mut Self, isolate: *mut isolate::Isolate, hash_seed: HashSeed) {
        Zone::construct(&raw mut (*this).zone, isolate::Isolate::allocator(isolate), c"AstStringConstants".as_ptr());
        AstRawStringMap::construct_with_initial_capacity(
            &raw mut (*this).string_table,
            DEFAULT_HASH_MAP_CAPACITY,
            rt::zeroed!(AstRawStringMapMatcher),
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).hash_seed = hash_seed;
        rt::dcheck!(ThreadId::current().eq(isolate::Isolate::thread_id(isolate)));
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_177.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_177.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_nul_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_nul_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_nul_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_nul_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_nul_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_176.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_176.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_soh_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_soh_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_soh_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_soh_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_soh_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_175.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_175.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_stx_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_stx_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_stx_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_stx_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_stx_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_174.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_174.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_etx_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_etx_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_etx_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_etx_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_etx_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_173.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_173.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_eot_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_eot_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_eot_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_eot_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_eot_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_172.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_172.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_enq_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_enq_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_enq_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_enq_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_enq_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_171.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_171.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_ack_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_ack_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_ack_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_ack_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_ack_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_170.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_170.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_bel_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_bel_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_bel_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_bel_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_bel_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_169.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_169.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_bs_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_bs_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_bs_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_bs_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_bs_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_168.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_168.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_ht_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_ht_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_ht_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_ht_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_ht_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_167.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_167.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_lf_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_lf_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_lf_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_lf_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_lf_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_166.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_166.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_vt_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_vt_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_vt_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_vt_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_vt_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_165.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_165.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_ff_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_ff_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_ff_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_ff_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_ff_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_164.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_164.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_cr_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_cr_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_cr_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_cr_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_cr_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_163.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_163.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_so_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_so_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_so_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_so_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_so_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_162.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_162.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_si_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_si_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_si_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_si_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_si_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_161.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_161.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_dle_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_dle_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_dle_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_dle_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_dle_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_160.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_160.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_dc1_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_dc1_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_dc1_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_dc1_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_dc1_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_159.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_159.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_dc2_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_dc2_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_dc2_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_dc2_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_dc2_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_158.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_158.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_dc3_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_dc3_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_dc3_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_dc3_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_dc3_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_157.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_157.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_dc4_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_dc4_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_dc4_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_dc4_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_dc4_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_156.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_156.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_nak_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_nak_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_nak_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_nak_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_nak_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_155.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_155.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_syn_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_syn_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_syn_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_syn_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_syn_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_154.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_154.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_etb_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_etb_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_etb_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_etb_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_etb_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_153.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_153.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_can_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_can_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_can_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_can_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_can_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_152.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_152.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_em_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_em_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_em_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_em_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_em_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_151.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_151.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_sub_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_sub_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_sub_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_sub_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_sub_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_150.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_150.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_esc_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_esc_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_esc_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_esc_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_esc_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_149.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_149.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_fs_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_fs_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_fs_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_fs_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_fs_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_148.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_148.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_gs_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_gs_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_gs_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_gs_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_gs_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_147.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_147.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_rs_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_rs_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_rs_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_rs_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_rs_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_146.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_146.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_us_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_us_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_us_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_us_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_us_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_145.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_145.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::space_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).space_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).space_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).space_string as *const *const AstRawString,
            AstRawString::hash((*this).space_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_144.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_144.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::exclamation_mark_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).exclamation_mark_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).exclamation_mark_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).exclamation_mark_string as *const *const AstRawString,
            AstRawString::hash((*this).exclamation_mark_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_143.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_143.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::double_quotes_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).double_quotes_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).double_quotes_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).double_quotes_string as *const *const AstRawString,
            AstRawString::hash((*this).double_quotes_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_142.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_142.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::hash_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).hash_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).hash_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).hash_string as *const *const AstRawString,
            AstRawString::hash((*this).hash_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_141.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_141.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dollar_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dollar_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dollar_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dollar_string as *const *const AstRawString,
            AstRawString::hash((*this).dollar_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_140.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_140.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::percent_sign_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).percent_sign_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).percent_sign_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).percent_sign_string as *const *const AstRawString,
            AstRawString::hash((*this).percent_sign_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_139.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_139.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ampersand_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ampersand_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ampersand_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ampersand_string as *const *const AstRawString,
            AstRawString::hash((*this).ampersand_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_138.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_138.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::single_quote_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).single_quote_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).single_quote_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).single_quote_string as *const *const AstRawString,
            AstRawString::hash((*this).single_quote_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_137.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_137.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::open_parenthesis_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).open_parenthesis_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).open_parenthesis_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).open_parenthesis_string as *const *const AstRawString,
            AstRawString::hash((*this).open_parenthesis_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_136.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_136.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::close_parenthesis_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).close_parenthesis_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).close_parenthesis_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).close_parenthesis_string as *const *const AstRawString,
            AstRawString::hash((*this).close_parenthesis_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_135.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_135.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::asterisk_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).asterisk_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).asterisk_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).asterisk_string as *const *const AstRawString,
            AstRawString::hash((*this).asterisk_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_134.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_134.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::plus_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).plus_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).plus_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).plus_string as *const *const AstRawString,
            AstRawString::hash((*this).plus_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_133.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_133.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::comma_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).comma_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).comma_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).comma_string as *const *const AstRawString,
            AstRawString::hash((*this).comma_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_132.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_132.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::minus_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).minus_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).minus_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).minus_string as *const *const AstRawString,
            AstRawString::hash((*this).minus_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_131.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_131.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dot_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dot_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dot_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dot_string as *const *const AstRawString,
            AstRawString::hash((*this).dot_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_130.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_130.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::slash_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).slash_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).slash_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).slash_string as *const *const AstRawString,
            AstRawString::hash((*this).slash_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_129.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_129.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::zero_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).zero_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).zero_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).zero_string as *const *const AstRawString,
            AstRawString::hash((*this).zero_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_128.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_128.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::one_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).one_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).one_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).one_string as *const *const AstRawString,
            AstRawString::hash((*this).one_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_127.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_127.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::two_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).two_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).two_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).two_string as *const *const AstRawString,
            AstRawString::hash((*this).two_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_126.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_126.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::three_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).three_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).three_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).three_string as *const *const AstRawString,
            AstRawString::hash((*this).three_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_125.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_125.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::four_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).four_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).four_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).four_string as *const *const AstRawString,
            AstRawString::hash((*this).four_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_124.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_124.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::five_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).five_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).five_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).five_string as *const *const AstRawString,
            AstRawString::hash((*this).five_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_123.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_123.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::six_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).six_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).six_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).six_string as *const *const AstRawString,
            AstRawString::hash((*this).six_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_122.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_122.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::seven_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).seven_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).seven_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).seven_string as *const *const AstRawString,
            AstRawString::hash((*this).seven_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_121.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_121.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::eight_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).eight_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).eight_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).eight_string as *const *const AstRawString,
            AstRawString::hash((*this).eight_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_120.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_120.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::nine_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).nine_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).nine_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).nine_string as *const *const AstRawString,
            AstRawString::hash((*this).nine_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_119.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_119.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::colon_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).colon_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).colon_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).colon_string as *const *const AstRawString,
            AstRawString::hash((*this).colon_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_118.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_118.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::semicolon_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).semicolon_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).semicolon_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).semicolon_string as *const *const AstRawString,
            AstRawString::hash((*this).semicolon_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_117.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_117.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::less_than_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).less_than_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).less_than_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).less_than_string as *const *const AstRawString,
            AstRawString::hash((*this).less_than_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_116.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_116.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::equals_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).equals_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).equals_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).equals_string as *const *const AstRawString,
            AstRawString::hash((*this).equals_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_115.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_115.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::greater_than_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).greater_than_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).greater_than_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).greater_than_string as *const *const AstRawString,
            AstRawString::hash((*this).greater_than_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_114.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_114.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::question_mark_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).question_mark_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).question_mark_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).question_mark_string as *const *const AstRawString,
            AstRawString::hash((*this).question_mark_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_113.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_113.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::at_sign_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).at_sign_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).at_sign_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).at_sign_string as *const *const AstRawString,
            AstRawString::hash((*this).at_sign_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_112.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_112.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::a_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).a_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).a_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).a_string as *const *const AstRawString,
            AstRawString::hash((*this).a_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_111.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_111.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::b_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).b_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).b_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).b_string as *const *const AstRawString,
            AstRawString::hash((*this).b_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_110.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_110.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::c_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).c_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).c_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).c_string as *const *const AstRawString,
            AstRawString::hash((*this).c_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_109.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_109.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::d_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).d_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).d_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).d_string as *const *const AstRawString,
            AstRawString::hash((*this).d_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_108.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_108.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::e_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).e_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).e_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).e_string as *const *const AstRawString,
            AstRawString::hash((*this).e_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_107.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_107.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::f_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).f_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).f_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).f_string as *const *const AstRawString,
            AstRawString::hash((*this).f_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_106.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_106.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::g_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).g_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).g_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).g_string as *const *const AstRawString,
            AstRawString::hash((*this).g_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_105.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_105.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::h_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).h_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).h_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).h_string as *const *const AstRawString,
            AstRawString::hash((*this).h_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_104.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_104.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::i_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).i_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).i_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).i_string as *const *const AstRawString,
            AstRawString::hash((*this).i_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_103.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_103.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::j_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).j_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).j_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).j_string as *const *const AstRawString,
            AstRawString::hash((*this).j_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_102.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_102.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::k_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).k_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).k_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).k_string as *const *const AstRawString,
            AstRawString::hash((*this).k_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_101.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_101.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::l_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).l_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).l_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).l_string as *const *const AstRawString,
            AstRawString::hash((*this).l_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_100.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_100.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::m_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).m_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).m_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).m_string as *const *const AstRawString,
            AstRawString::hash((*this).m_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_99.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_99.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::n_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).n_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).n_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).n_string as *const *const AstRawString,
            AstRawString::hash((*this).n_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_98.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_98.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::o_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).o_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).o_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).o_string as *const *const AstRawString,
            AstRawString::hash((*this).o_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_97.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_97.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::p_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).p_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).p_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).p_string as *const *const AstRawString,
            AstRawString::hash((*this).p_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_96.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_96.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::q_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).q_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).q_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).q_string as *const *const AstRawString,
            AstRawString::hash((*this).q_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_95.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_95.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::r_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).r_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).r_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).r_string as *const *const AstRawString,
            AstRawString::hash((*this).r_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_94.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_94.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::s_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).s_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).s_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).s_string as *const *const AstRawString,
            AstRawString::hash((*this).s_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_93.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_93.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::t_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).t_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).t_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).t_string as *const *const AstRawString,
            AstRawString::hash((*this).t_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_92.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_92.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::u_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).u_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).u_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).u_string as *const *const AstRawString,
            AstRawString::hash((*this).u_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_91.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_91.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::v_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).v_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).v_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).v_string as *const *const AstRawString,
            AstRawString::hash((*this).v_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_90.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_90.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::w_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).w_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).w_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).w_string as *const *const AstRawString,
            AstRawString::hash((*this).w_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_89.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_89.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::x_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).x_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).x_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).x_string as *const *const AstRawString,
            AstRawString::hash((*this).x_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_88.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_88.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::y_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).y_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).y_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).y_string as *const *const AstRawString,
            AstRawString::hash((*this).y_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_87.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_87.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::z_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).z_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).z_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).z_string as *const *const AstRawString,
            AstRawString::hash((*this).z_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_86.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_86.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::open_bracket_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).open_bracket_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).open_bracket_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).open_bracket_string as *const *const AstRawString,
            AstRawString::hash((*this).open_bracket_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_85.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_85.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::backslash_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).backslash_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).backslash_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).backslash_string as *const *const AstRawString,
            AstRawString::hash((*this).backslash_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_84.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_84.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::close_bracket_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).close_bracket_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).close_bracket_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).close_bracket_string as *const *const AstRawString,
            AstRawString::hash((*this).close_bracket_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_83.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_83.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::caret_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).caret_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).caret_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).caret_string as *const *const AstRawString,
            AstRawString::hash((*this).caret_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_82.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_82.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::underscore_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).underscore_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).underscore_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).underscore_string as *const *const AstRawString,
            AstRawString::hash((*this).underscore_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_81.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_81.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::backtick_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).backtick_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).backtick_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).backtick_string as *const *const AstRawString,
            AstRawString::hash((*this).backtick_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_80.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_80.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::a_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).a_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).a_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).a_string_ as *const *const AstRawString,
            AstRawString::hash((*this).a_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_79.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_79.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::b_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).b_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).b_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).b_string_ as *const *const AstRawString,
            AstRawString::hash((*this).b_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_78.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_78.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::c_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).c_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).c_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).c_string_ as *const *const AstRawString,
            AstRawString::hash((*this).c_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_77.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_77.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::d_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).d_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).d_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).d_string_ as *const *const AstRawString,
            AstRawString::hash((*this).d_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_76.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_76.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::e_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).e_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).e_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).e_string_ as *const *const AstRawString,
            AstRawString::hash((*this).e_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_75.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_75.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::f_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).f_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).f_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).f_string_ as *const *const AstRawString,
            AstRawString::hash((*this).f_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_74.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_74.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::g_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).g_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).g_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).g_string_ as *const *const AstRawString,
            AstRawString::hash((*this).g_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_73.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_73.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::h_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).h_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).h_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).h_string_ as *const *const AstRawString,
            AstRawString::hash((*this).h_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_72.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_72.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::i_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).i_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).i_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).i_string_ as *const *const AstRawString,
            AstRawString::hash((*this).i_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_71.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_71.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::j_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).j_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).j_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).j_string_ as *const *const AstRawString,
            AstRawString::hash((*this).j_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_70.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_70.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::k_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).k_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).k_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).k_string_ as *const *const AstRawString,
            AstRawString::hash((*this).k_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_69.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_69.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::l_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).l_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).l_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).l_string_ as *const *const AstRawString,
            AstRawString::hash((*this).l_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_68.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_68.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::m_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).m_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).m_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).m_string_ as *const *const AstRawString,
            AstRawString::hash((*this).m_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_67.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_67.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::n_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).n_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).n_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).n_string_ as *const *const AstRawString,
            AstRawString::hash((*this).n_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_66.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_66.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::o_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).o_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).o_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).o_string_ as *const *const AstRawString,
            AstRawString::hash((*this).o_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_65.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_65.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::p_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).p_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).p_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).p_string_ as *const *const AstRawString,
            AstRawString::hash((*this).p_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_64.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_64.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::q_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).q_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).q_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).q_string_ as *const *const AstRawString,
            AstRawString::hash((*this).q_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_63.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_63.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::r_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).r_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).r_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).r_string_ as *const *const AstRawString,
            AstRawString::hash((*this).r_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_62.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_62.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::s_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).s_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).s_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).s_string_ as *const *const AstRawString,
            AstRawString::hash((*this).s_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_61.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_61.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::t_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).t_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).t_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).t_string_ as *const *const AstRawString,
            AstRawString::hash((*this).t_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_60.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_60.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::u_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).u_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).u_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).u_string_ as *const *const AstRawString,
            AstRawString::hash((*this).u_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_59.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_59.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::v_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).v_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).v_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).v_string_ as *const *const AstRawString,
            AstRawString::hash((*this).v_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_58.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_58.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::w_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).w_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).w_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).w_string_ as *const *const AstRawString,
            AstRawString::hash((*this).w_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_57.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_57.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::x_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).x_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).x_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).x_string_ as *const *const AstRawString,
            AstRawString::hash((*this).x_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_56.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_56.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::y_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).y_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).y_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).y_string_ as *const *const AstRawString,
            AstRawString::hash((*this).y_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_55.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_55.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::z_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).z_string_ = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).z_string_, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).z_string_ as *const *const AstRawString,
            AstRawString::hash((*this).z_string_),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_54.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_54.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::open_brace_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).open_brace_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).open_brace_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).open_brace_string as *const *const AstRawString,
            AstRawString::hash((*this).open_brace_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_53.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_53.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::pipe_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).pipe_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).pipe_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).pipe_string as *const *const AstRawString,
            AstRawString::hash((*this).pipe_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_52.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_52.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::close_brace_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).close_brace_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).close_brace_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).close_brace_string as *const *const AstRawString,
            AstRawString::hash((*this).close_brace_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_51.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_51.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::tilde_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).tilde_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).tilde_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).tilde_string as *const *const AstRawString,
            AstRawString::hash((*this).tilde_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_50.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_50.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::ascii_del_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).ascii_del_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).ascii_del_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).ascii_del_string as *const *const AstRawString,
            AstRawString::hash((*this).ascii_del_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_49.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_49.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::anonymous_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).anonymous_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).anonymous_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).anonymous_string as *const *const AstRawString,
            AstRawString::hash((*this).anonymous_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_48.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_48.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::arguments_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).arguments_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).arguments_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).arguments_string as *const *const AstRawString,
            AstRawString::hash((*this).arguments_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_47.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_47.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::as_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).as_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).as_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).as_string as *const *const AstRawString,
            AstRawString::hash((*this).as_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_46.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_46.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::assert_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).assert_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).assert_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).assert_string as *const *const AstRawString,
            AstRawString::hash((*this).assert_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_45.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_45.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::async_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).async_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).async_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).async_string as *const *const AstRawString,
            AstRawString::hash((*this).async_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_44.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_44.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::bigint_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).bigint_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).bigint_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).bigint_string as *const *const AstRawString,
            AstRawString::hash((*this).bigint_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_43.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_43.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::boolean_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).boolean_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).boolean_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).boolean_string as *const *const AstRawString,
            AstRawString::hash((*this).boolean_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_42.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_42.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::computed_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).computed_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).computed_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).computed_string as *const *const AstRawString,
            AstRawString::hash((*this).computed_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_41.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_41.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::<factory::Factory>::constructor_string(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).constructor_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).constructor_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).constructor_string as *const *const AstRawString,
            AstRawString::hash((*this).constructor_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_40.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_40.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::default_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).default_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).default_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).default_string as *const *const AstRawString,
            AstRawString::hash((*this).default_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_39.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_39.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::defer_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).defer_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).defer_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).defer_string as *const *const AstRawString,
            AstRawString::hash((*this).defer_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_38.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_38.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::done_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).done_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).done_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).done_string as *const *const AstRawString,
            AstRawString::hash((*this).done_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_37.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_37.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dot_brand_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dot_brand_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dot_brand_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dot_brand_string as *const *const AstRawString,
            AstRawString::hash((*this).dot_brand_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_36.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_36.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dot_catch_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dot_catch_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dot_catch_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dot_catch_string as *const *const AstRawString,
            AstRawString::hash((*this).dot_catch_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_35.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_35.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dot_default_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dot_default_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dot_default_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dot_default_string as *const *const AstRawString,
            AstRawString::hash((*this).dot_default_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_34.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_34.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dot_for_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dot_for_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dot_for_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dot_for_string as *const *const AstRawString,
            AstRawString::hash((*this).dot_for_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_33.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_33.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dot_generator_object_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dot_generator_object_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dot_generator_object_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dot_generator_object_string as *const *const AstRawString,
            AstRawString::hash((*this).dot_generator_object_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_32.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_32.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dot_home_object_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dot_home_object_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dot_home_object_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dot_home_object_string as *const *const AstRawString,
            AstRawString::hash((*this).dot_home_object_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_31.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_31.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dot_new_target_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dot_new_target_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dot_new_target_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dot_new_target_string as *const *const AstRawString,
            AstRawString::hash((*this).dot_new_target_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_30.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_30.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dot_repl_result_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dot_repl_result_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dot_repl_result_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dot_repl_result_string as *const *const AstRawString,
            AstRawString::hash((*this).dot_repl_result_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_29.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_29.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dot_result_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dot_result_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dot_result_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dot_result_string as *const *const AstRawString,
            AstRawString::hash((*this).dot_result_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_28.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_28.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dot_static_home_object_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dot_static_home_object_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dot_static_home_object_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dot_static_home_object_string as *const *const AstRawString,
            AstRawString::hash((*this).dot_static_home_object_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_27.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_27.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dot_switch_tag_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dot_switch_tag_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dot_switch_tag_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dot_switch_tag_string as *const *const AstRawString,
            AstRawString::hash((*this).dot_switch_tag_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_26.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_26.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::dot_this_function_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).dot_this_function_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).dot_this_function_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).dot_this_function_string as *const *const AstRawString,
            AstRawString::hash((*this).dot_this_function_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_25.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_25.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::<factory::Factory>::empty_string(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).empty_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).empty_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).empty_string as *const *const AstRawString,
            AstRawString::hash((*this).empty_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_24.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_24.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::eval_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).eval_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).eval_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).eval_string as *const *const AstRawString,
            AstRawString::hash((*this).eval_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_23.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_23.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::from_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).from_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).from_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).from_string as *const *const AstRawString,
            AstRawString::hash((*this).from_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_22.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_22.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::function_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).function_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).function_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).function_string as *const *const AstRawString,
            AstRawString::hash((*this).function_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_21.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_21.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::get_space_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).get_space_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).get_space_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).get_space_string as *const *const AstRawString,
            AstRawString::hash((*this).get_space_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_20.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_20.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::<factory::Factory>::length_string(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).length_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).length_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).length_string as *const *const AstRawString,
            AstRawString::hash((*this).length_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_19.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_19.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::let_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).let_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).let_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).let_string as *const *const AstRawString,
            AstRawString::hash((*this).let_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_18.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_18.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::meta_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).meta_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).meta_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).meta_string as *const *const AstRawString,
            AstRawString::hash((*this).meta_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_17.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_17.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::native_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).native_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).native_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).native_string as *const *const AstRawString,
            AstRawString::hash((*this).native_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_16.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_16.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::next_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).next_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).next_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).next_string as *const *const AstRawString,
            AstRawString::hash((*this).next_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_15.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_15.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::number_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).number_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).number_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).number_string as *const *const AstRawString,
            AstRawString::hash((*this).number_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_14.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_14.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::object_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).object_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).object_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).object_string as *const *const AstRawString,
            AstRawString::hash((*this).object_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_13.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_13.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::private_constructor_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).private_constructor_string =
            Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).private_constructor_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).private_constructor_string as *const *const AstRawString,
            AstRawString::hash((*this).private_constructor_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_12.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_12.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::proto_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).proto_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).proto_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).proto_string as *const *const AstRawString,
            AstRawString::hash((*this).proto_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_11.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_11.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::<factory::Factory>::prototype_string(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).prototype_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).prototype_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).prototype_string as *const *const AstRawString,
            AstRawString::hash((*this).prototype_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_10.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_10.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::return_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).return_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).return_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).return_string as *const *const AstRawString,
            AstRawString::hash((*this).return_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_9.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_9.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::set_space_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).set_space_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).set_space_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).set_space_string as *const *const AstRawString,
            AstRawString::hash((*this).set_space_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_8.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_8.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::source_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).source_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).source_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).source_string as *const *const AstRawString,
            AstRawString::hash((*this).source_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_7.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_7.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::string_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).string_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).string_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).string_string as *const *const AstRawString,
            AstRawString::hash((*this).string_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_6.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_6.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::symbol_string_2::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).symbol_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).symbol_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).symbol_string as *const *const AstRawString,
            AstRawString::hash((*this).symbol_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_5.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_5.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::target_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).target_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).target_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).target_string as *const *const AstRawString,
            AstRawString::hash((*this).target_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_4.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_4.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::this_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).this_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).this_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).this_string as *const *const AstRawString,
            AstRawString::hash((*this).this_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_3.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_3.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::throw_string::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).throw_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).throw_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).throw_string as *const *const AstRawString,
            AstRawString::hash((*this).throw_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA_2.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA_2.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::<factory::Factory>::undefined_string(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).undefined_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).undefined_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).undefined_string as *const *const AstRawString,
            AstRawString::hash((*this).undefined_string),
        );
        let literal = ConstVector::with_data(
            AST_STRING_CONSTANTS_DATA.p() as *const u8,
            (rt::len(AST_STRING_CONSTANTS_DATA.p()) - 1) as i32 as usize,
        );
        let handle = FactoryBase::<factory::Factory>::value_string(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        );
        let raw_hash_field = Name::raw_hash_field(handle.arrow().arrow() as *const Name);
        // DCHECK_EQ(raw_hash_field, StringHasher::hash_sequential_string<uint8_t>(literal.begin(), literal.length(),
        //     hash_seed));
        // DCHECK_EQ(literal.length(), handle->length());
        (*this).value_string = Zone::make(&raw mut (*this).zone, AstRawString::new(true, literal, raw_hash_field));
        AstRawString::set_string((*this).value_string, handle);
        AstRawStringMap::insert_new(
            &raw mut (*this).string_table,
            &raw const (*this).value_string as *const *const AstRawString,
            AstRawString::hash((*this).value_string),
        );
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
    pub unsafe fn get_one_byte_string_internal(this: *mut Self, literal: ConstVector<u8>) -> *const AstRawString {
        if literal.length() == 1 {
            let key = *literal.index(0);
            if (key as i32) < AstStringConstants::MAX_ONE_CHAR_STRING_VALUE {
                return AstStringConstants::one_character_string((*this).string_constants, key as i32);
            }
        }
        let raw_hash_field = StringHasher::hash_sequential_string(
            literal.begin(),
            literal.length() as u32,
            (*this).hash_seed,
            ptr::null_mut(),
        );
        Self::get_string_u32(this, raw_hash_field, true, literal)
    }

    pub unsafe fn get_two_byte_string_internal(this: *mut Self, literal: ConstVector<u16>) -> *const AstRawString {
        // DCHECK(!String::is_one_byte(literal.begin(), literal.length()));
        let raw_hash_field = StringHasher::hash_sequential_string(
            literal.begin(),
            literal.length() as u32,
            (*this).hash_seed,
            ptr::null_mut(),
        );
        Self::get_string_u32(this, raw_hash_field, false, ConstVector::cast(literal))
    }

    pub unsafe fn get_string(
        this: *mut Self,
        literal: Tagged<String>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *const AstRawString {
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(FlatContent);
        String::get_flat_content_with_access_guard(&raw mut content, literal.arrow(), &raw const no_gc, access_guard);
        if FlatContent::is_one_byte(&raw const content) {
            return Self::get_one_byte_string_internal(this, FlatContent::to_one_byte_vector(&raw const content));
        }
        rt::dcheck!(FlatContent::is_two_byte(&raw const content));
        let vector = FlatContent::to_uc16_vector(&raw const content);
        if String::is_one_byte(vector.begin(), vector.length() as u32) {
            rt::object!(SmallVector<u8, 64>, one_byte = <SmallVector<u8, 64>>::construct_with_size::<{ INLINE_SIZE_64 }>(vector.length() as usize, rt::zeroed!(allocator<u8>)));
            copy_chars_u16_u8(SmallVector::data_mut(one_byte), vector.begin(), vector.length() as usize);
            return Self::get_one_byte_string_internal(
                this,
                ConstVector::with_data(SmallVector::data_mut(one_byte), vector.length() as usize),
            );
        }
        Self::get_two_byte_string_internal(this, vector)
    }

    pub unsafe fn new_cons_string(this: *mut Self) -> *mut AstConsString {
        Zone::make(Self::single_parse_zone(this), AstConsString::new())
    }

    pub unsafe fn new_cons_string_with_str(this: *mut Self, str_: *const AstRawString) -> *mut AstConsString {
        AstConsString::add_string(Self::new_cons_string(this), Self::single_parse_zone(this), str_)
    }

    pub unsafe fn new_cons_string_with_str1(
        this: *mut Self,
        str1: *const AstRawString,
        str2: *const AstRawString,
    ) -> *mut AstConsString {
        AstConsString::add_string(
            AstConsString::add_string(Self::new_cons_string(this), Self::single_parse_zone(this), str1),
            Self::single_parse_zone(this),
            str2,
        )
    }

    /// Internalize all the strings in the factory, and prevent any more from being
    /// allocated. Multiple calls to Internalize are allowed, for simplicity, where
    /// subsequent calls are a no-op.
    pub unsafe fn internalize<IsolateT: Copy, T: Copy>(this: *mut Self, isolate: *mut IsolateT)
    where
        FactoryBase<T>: EmptyString + ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<IsolateT>,
        IsolateT: Factory<T> + StringTable,
        DirectHandle<InternalizedString>: IndirectHandle<IsolateT, InternalizedString>,
        PtrComprCageBase: New<IsolateT>,
        String: IsEqualTo<u8, IsolateT, { EqualityType::NoLengthCheck as i32 }>
            + IsEqualTo<u16, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        T: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: modules::Handle<IsolateT, SeqOneByteString>,
        Tagged<SeqTwoByteString>: modules::Handle<IsolateT, SeqTwoByteString>,
    {
        // Strings need to be internalized before values, because values refer to
        // strings.
        let mut current = (*this).strings;
        while !current.is_null() {
            let next = AstRawString::next(current);
            AstRawString::internalize::<IsolateT, T>(current, isolate);
            current = next;
        }
        Self::reset_strings(this);
    }

    pub unsafe fn get_string_u32(
        this: *mut Self,
        raw_hash_field: u32,
        is_one_byte: bool,
        literal_bytes: ConstVector<u8>,
    ) -> *const AstRawString {
        // literal_bytes here points to whatever the user passed, and this is OK
        // because we use vector_compare (which checks the contents) to compare
        // against the AstRawStrings which are in the string_table. We should not
        // return this AstRawString.
        let mut key = AstRawString::new(is_one_byte, literal_bytes, raw_hash_field);
        let entry = AstRawStringMap::lookup_or_insert_with_key_func(
            &raw mut (*this).string_table,
            &&raw mut key,
            AstRawString::hash(&raw const key),
            move || -> *mut AstRawString {
                // Copy literal contents for later comparison.
                let length = literal_bytes.length();
                let new_literal_bytes = Zone::allocate_array::<u8>(Self::ast_raw_string_zone(this), length as usize);
                rt::memcpy(
                    new_literal_bytes as *mut rt::c_void,
                    literal_bytes.begin() as *const rt::c_void,
                    length as usize,
                );
                let new_string = Zone::make(
                    Self::ast_raw_string_zone(this),
                    AstRawString::new(
                        is_one_byte,
                        ConstVector::with_data(new_literal_bytes, length as usize),
                        raw_hash_field,
                    ),
                );
                check_not_null!(new_string, c"(new_string) != nullptr");
                Self::add_string(this, new_string);
                new_string
            },
            || -> NoHashMapValue { rt::zeroed!(NoHashMapValue) },
        );
        (*entry).key
    }
}
