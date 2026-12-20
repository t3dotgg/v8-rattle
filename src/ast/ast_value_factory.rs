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
use crate::lib::forward_list::forward_list_const_AstRawString_ptr;
use crate::src::base::bit_field::BitField_u32_2_30;
use crate::src::base::hashmap::{AstRawStringMap, DefaultAllocationPolicy};
use crate::src::base::hashmap_entry::NoHashMapValue;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_u8_64;
use crate::src::base::vector::{OneByteVector, Vector_const_u16, Vector_const_u8};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::copies::lib::__memory::allocator::allocator_u8;
use crate::src::copies::lib::__optional::optional::optional_bool;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    Handle_InternalizedString, Handle_SeqOneByteString, Handle_SeqTwoByteString, Handle_String_,
};
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::name::Name;
use crate::src::objects::string::{
    OneByteStringKey, SeqOneByteString, SeqTwoByteString, SharedStringAccessGuardIfNeeded, String_,
    String__FlatContent, TwoByteStringKey,
};
use crate::src::objects::tagged::Tagged_String_;
use crate::src::roots::roots::GetReadOnlyRoots;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::utils::memcopy::{
    CopyChars_u16_u16, CopyChars_u16_u8, CopyChars_u8_u8, internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9,
};
use crate::src::utils::utils::{
    CompareCharsEqualUnsigned_u16_u16, CompareCharsEqualUnsigned_u16_u8, CompareCharsEqualUnsigned_u8_u16,
    CompareCharsEqualUnsigned_u8_u8, CompareCharsUnsigned_u16_u16, CompareCharsUnsigned_u16_u8,
    CompareCharsUnsigned_u8_u16, CompareCharsUnsigned_u8_u8, StringToIndex_OneByteStringStream_u32_0,
};
use crate::src::zone::zone::Zone;

// For using StringToIndex.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteStringStream {
    pub literal_bytes_: Vector_const_u8,
    pub pos_: i32,
}

impl OneByteStringStream {
    #[inline]
    pub unsafe fn new(lb: Vector_const_u8) -> Self { Self { literal_bytes_: lb, pos_: 0 } }

    #[inline]
    pub unsafe fn HasMore(this: *mut Self) -> bool { (*this).pos_ < (*this).literal_bytes_.length() }

    #[inline]
    pub unsafe fn GetNext(this: *mut Self) -> u16 {
        let v_1 = (*this).pos_;
        (*this).pos_ = v_1.wrapping_add(1);
        let a_2 = v_1 as usize;
        *(*this).literal_bytes_.op_index(a_2) as u16
    }
}

impl AstRawString {
    pub unsafe fn Internalize_Isolate(this: *mut Self, isolate: *mut Isolate) {
        if (*this).literal_bytes_.empty() {
            Self::set_string(
                this,
                FactoryBase_Factory::empty_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            );
        } else if Self::is_one_byte(this) {
            let mut key = OneByteStringKey::new((*this).raw_hash_field_ as i32, (*this).literal_bytes_, false);
            Self::set_string(
                this,
                FactoryBase_Factory::InternalizeStringWithKey_OneByteStringKey(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    &raw mut key,
                ),
            );
        } else {
            let mut key = TwoByteStringKey::new(
                (*this).raw_hash_field_ as i32,
                Vector_const_u16::cast_const_u8((*this).literal_bytes_),
                false,
            );
            Self::set_string(
                this,
                FactoryBase_Factory::InternalizeStringWithKey_TwoByteStringKey(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    &raw mut key,
                ),
            );
        }
    }

    pub unsafe fn Internalize_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) {
        if (*this).literal_bytes_.empty() {
            Self::set_string(
                this,
                FactoryBase_LocalFactory::empty_string(LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory),
            );
        } else if Self::is_one_byte(this) {
            let mut key = OneByteStringKey::new((*this).raw_hash_field_ as i32, (*this).literal_bytes_, false);
            Self::set_string(
                this,
                FactoryBase_LocalFactory::InternalizeStringWithKey_OneByteStringKey(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                    &raw mut key,
                ),
            );
        } else {
            let mut key = TwoByteStringKey::new(
                (*this).raw_hash_field_ as i32,
                Vector_const_u16::cast_const_u8((*this).literal_bytes_),
                false,
            );
            Self::set_string(
                this,
                FactoryBase_LocalFactory::InternalizeStringWithKey_TwoByteStringKey(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                    &raw mut key,
                ),
            );
        }
    }

    pub unsafe fn AsArrayIndex(this: *const Self, index: *mut u32) -> bool {
        // The StringHasher will set up the hash. Bail out early if we know it
        // can't be convertible to an array index.
        if !Self::IsIntegerIndex(this) {
            return false;
        }
        if Self::length(this) <= Name::kMaxCachedArrayIndexLength {
            *index = StringHasher::DecodeArrayIndexFromHashField_HashSeed(
                (*this).raw_hash_field_,
                HashSeed::new_ReadOnlyRoots(GetReadOnlyRoots()),
            );
            return true;
        }
        // Might be an index, but too big to cache it. Do the slow conversion. This
        // might fail if the string is outside uint32_t (but within "safe integer")
        // range.
        let mut stream = OneByteStringStream::new((*this).literal_bytes_);
        StringToIndex_OneByteStringStream_u32_0(&raw mut stream, index)
    }

    pub unsafe fn IsIntegerIndex(this: *const Self) -> bool { Name::IsIntegerIndex((*this).raw_hash_field_) }

    pub unsafe fn IsOneByteEqualTo(this: *const Self, data: *const i8) -> bool {
        if !Self::is_one_byte(this) {
            return false;
        }
        let length: usize = (*this).literal_bytes_.size();
        if length != rt::strlen(data) {
            return false;
        }
        0 == strncmp((*this).literal_bytes_.begin() as *const i8, data, length)
    }

    pub unsafe fn FirstCharacter(this: *const Self) -> u16 {
        if Self::is_one_byte(this) {
            return *(*this).literal_bytes_.op_index(0) as u16;
        }
        let c = (*this).literal_bytes_.begin() as *const u16;
        *c
    }

    pub unsafe fn Equal(lhs: *const Self, rhs: *const Self) -> bool {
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
                CompareCharsEqualUnsigned_u8_u8(l, r, length)
            } else {
                CompareCharsEqualUnsigned_u8_u16(l, r as *const u16, length)
            }
        } else if Self::is_one_byte(rhs) {
            CompareCharsEqualUnsigned_u16_u8(l as *const u16, r, length)
        } else {
            CompareCharsEqualUnsigned_u16_u16(l as *const u16, r as *const u16, length)
        }
    }

    pub unsafe fn Compare(lhs: *const Self, rhs: *const Self) -> i32 {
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
                let result = CompareCharsUnsigned_u8_u8(lhs_data, rhs_data, length);
                if result != 0 {
                    return result;
                }
            } else {
                let result = CompareCharsUnsigned_u8_u16(lhs_data, rhs_data as *const u16, length);
                if result != 0 {
                    return result;
                }
            }
        } else if Self::is_one_byte(rhs) {
            let result = CompareCharsUnsigned_u16_u8(lhs_data as *const u16, rhs_data, length);
            if result != 0 {
                return result;
            }
        } else {
            let result = CompareCharsUnsigned_u16_u16(lhs_data as *const u16, rhs_data as *const u16, length);
            if result != 0 {
                return result;
            }
        }
        Self::byte_length(lhs).wrapping_sub(Self::byte_length(rhs))
    }
}

impl AstConsString {
    pub unsafe fn Allocate_Isolate(this: *const Self, isolate: *mut Isolate) -> Handle_String_ {
        if Self::IsEmpty(this) {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        // AstRawStrings are internalized before AstConsStrings are allocated, so
        // AstRawString::string() will just work.
        let mut tmp = Handle_String_::new_InternalizedString(AstRawString::string((*this).segment_.string));
        let mut current = (*this).segment_.next;
        while !current.is_null() {
            tmp = FactoryBase_Factory::NewConsString_Handle_b522(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                AstRawString::string((*current).string),
                tmp,
                allocation_type::kOld,
            )
            .ToHandleChecked();
            current = (*current).next;
        }
        tmp
    }

    pub unsafe fn Allocate_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> Handle_String_ {
        if Self::IsEmpty(this) {
            return Handle_String_::new_InternalizedString(FactoryBase_LocalFactory::empty_string(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            ));
        }
        // AstRawStrings are internalized before AstConsStrings are allocated, so
        // AstRawString::string() will just work.
        let mut tmp = Handle_String_::new_InternalizedString(AstRawString::string((*this).segment_.string));
        let mut current = (*this).segment_.next;
        while !current.is_null() {
            tmp = FactoryBase_LocalFactory::NewConsString_Handle_354e(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                AstRawString::string((*current).string),
                tmp,
                allocation_type::kOld,
            )
            .ToHandleChecked();
            current = (*current).next;
        }
        tmp
    }

    pub unsafe fn AllocateFlat_Isolate(this: *const Self, isolate: *mut Isolate) -> Handle_String_ {
        if Self::IsEmpty(this) {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        if (*this).segment_.next.is_null() {
            return Handle_String_::new_InternalizedString(AstRawString::string((*this).segment_.string));
        }
        let mut result_length: i32 = 0;
        let mut is_one_byte: bool = true;
        let mut current: *const AstConsString_Segment = &raw const (*this).segment_;
        while !current.is_null() {
            result_length = result_length.wrapping_add(AstRawString::length((*current).string));
            is_one_byte = is_one_byte && AstRawString::is_one_byte((*current).string);
            current = (*current).next;
        }
        if is_one_byte {
            let result: Handle_SeqOneByteString = FactoryBase_Factory::NewRawOneByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                result_length as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            let no_gc = DisallowGarbageCollection::new();
            let mut dest: *mut u8 = {
                rt::temp!(t_3, SharedStringAccessGuardIfNeeded);
                let this_1 = result.op_arrow().op_arrow();
                SharedStringAccessGuardIfNeeded::NotNeeded(t_3.p());
                let a_4 = t_3.live() as *const SharedStringAccessGuardIfNeeded;
                SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(this_1, no_gc, a_4)
                    .offset(result_length as isize)
            };
            let mut current: *const AstConsString_Segment = &raw const (*this).segment_;
            while !current.is_null() {
                let length = AstRawString::length((*current).string);
                dest = dest.offset((length as isize).wrapping_neg());
                CopyChars_u8_u8(dest, AstRawString::raw_data((*current).string), length as usize);
                current = (*current).next;
            }
            return Handle_String_::new_SeqOneByteString(result);
        }
        let result: Handle_SeqTwoByteString = FactoryBase_Factory::NewRawTwoByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            result_length as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        )
        .ToHandleChecked();
        let no_gc = DisallowGarbageCollection::new();
        let mut dest: *mut u16 = {
            rt::temp!(t_7, SharedStringAccessGuardIfNeeded);
            let this_5 = result.op_arrow().op_arrow();
            SharedStringAccessGuardIfNeeded::NotNeeded(t_7.p());
            let a_8 = t_7.live() as *const SharedStringAccessGuardIfNeeded;
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(this_5, no_gc, a_8)
                .offset(result_length as isize)
        };
        let mut current: *const AstConsString_Segment = &raw const (*this).segment_;
        while !current.is_null() {
            let length = AstRawString::length((*current).string);
            dest = dest.offset((length as isize).wrapping_neg());
            if AstRawString::is_one_byte((*current).string) {
                internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                    dest,
                    AstRawString::raw_data((*current).string),
                    length as usize,
                );
            } else {
                CopyChars_u16_u16(dest, AstRawString::raw_data((*current).string) as *const u16, length as usize);
            }
            current = (*current).next;
        }
        Handle_String_::new_SeqTwoByteString(result)
    }

    pub unsafe fn AllocateFlat_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> Handle_String_ {
        if Self::IsEmpty(this) {
            return Handle_String_::new_InternalizedString(FactoryBase_LocalFactory::empty_string(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            ));
        }
        if (*this).segment_.next.is_null() {
            return Handle_String_::new_InternalizedString(AstRawString::string((*this).segment_.string));
        }
        let mut result_length: i32 = 0;
        let mut is_one_byte: bool = true;
        let mut current: *const AstConsString_Segment = &raw const (*this).segment_;
        while !current.is_null() {
            result_length = result_length.wrapping_add(AstRawString::length((*current).string));
            is_one_byte = is_one_byte && AstRawString::is_one_byte((*current).string);
            current = (*current).next;
        }
        if is_one_byte {
            let result: Handle_SeqOneByteString = FactoryBase_LocalFactory::NewRawOneByteString(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                result_length as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            let no_gc = DisallowGarbageCollection::new();
            let mut dest: *mut u8 = {
                rt::temp!(t_3, SharedStringAccessGuardIfNeeded);
                let this_1 = result.op_arrow().op_arrow();
                SharedStringAccessGuardIfNeeded::NotNeeded(t_3.p());
                let a_4 = t_3.live() as *const SharedStringAccessGuardIfNeeded;
                SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(this_1, no_gc, a_4)
                    .offset(result_length as isize)
            };
            let mut current: *const AstConsString_Segment = &raw const (*this).segment_;
            while !current.is_null() {
                let length = AstRawString::length((*current).string);
                dest = dest.offset((length as isize).wrapping_neg());
                CopyChars_u8_u8(dest, AstRawString::raw_data((*current).string), length as usize);
                current = (*current).next;
            }
            return Handle_String_::new_SeqOneByteString(result);
        }
        let result: Handle_SeqTwoByteString = FactoryBase_LocalFactory::NewRawTwoByteString(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            result_length as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        )
        .ToHandleChecked();
        let no_gc = DisallowGarbageCollection::new();
        let mut dest: *mut u16 = {
            rt::temp!(t_7, SharedStringAccessGuardIfNeeded);
            let this_5 = result.op_arrow().op_arrow();
            SharedStringAccessGuardIfNeeded::NotNeeded(t_7.p());
            let a_8 = t_7.live() as *const SharedStringAccessGuardIfNeeded;
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(this_5, no_gc, a_8)
                .offset(result_length as isize)
        };
        let mut current: *const AstConsString_Segment = &raw const (*this).segment_;
        while !current.is_null() {
            let length = AstRawString::length((*current).string);
            dest = dest.offset((length as isize).wrapping_neg());
            if AstRawString::is_one_byte((*current).string) {
                internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                    dest,
                    AstRawString::raw_data((*current).string),
                    length as usize,
                );
            } else {
                CopyChars_u16_u16(dest, AstRawString::raw_data((*current).string) as *const u16, length as usize);
            }
            current = (*current).next;
        }
        Handle_String_::new_SeqTwoByteString(result)
    }

    pub unsafe fn ToRawStrings(ret: *mut forward_list_const_AstRawString_ptr, this: *const Self) {
        *ret = forward_list_const_AstRawString_ptr::new();
        let _result = rt::guard(ret);
        if Self::IsEmpty(this) {
            _result.forget();
            return;
        }
        forward_list_const_AstRawString_ptr::__Cr_emplace_front_AstRawString_ptr_ref_AstRawString_ptr_ref_1103_50df6(
            ret,
            &raw const (*this).segment_.string,
        );
        let mut current = (*this).segment_.next;
        while !current.is_null() {
            forward_list_const_AstRawString_ptr::__Cr_emplace_front_AstRawString_ptr_ref_AstRawString_ptr_ref_1103_fe274(ret, &raw mut (*current).string);
            current = (*current).next;
        }
        _result.forget();
    }
}

impl AstStringConstants {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, hash_seed: HashSeed) {
        Zone::ctor(&raw mut (*this).zone_, Isolate::allocator(isolate), c"AstStringConstants".as_ptr());
        AstRawStringMap::ctor_u32(
            &raw mut (*this).string_table_,
            AstRawStringMap::kDefaultHashMapCapacity,
            rt::zeroed!(AstRawStringMapMatcher),
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).hash_seed_ = hash_seed;
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_00884.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_nul_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_nul_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_nul_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_nul_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_nul_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_4a3c5.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_soh_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_soh_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_soh_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_soh_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_soh_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_6188b.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_stx_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_stx_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_stx_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_stx_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_stx_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_fd959.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_etx_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_etx_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_etx_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_etx_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_etx_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_e833b.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_eot_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_eot_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_eot_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_eot_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_eot_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_0ddaf.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_enq_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_enq_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_enq_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_enq_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_enq_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_e8acf.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_ack_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_ack_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_ack_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_ack_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_ack_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_1eead.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_bel_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_bel_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_bel_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_bel_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_bel_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_7a5c0.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_bs_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_bs_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_bs_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_bs_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_bs_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_bf847.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_ht_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_ht_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_ht_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_ht_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_ht_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_7b77d.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_lf_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_lf_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_lf_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_lf_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_lf_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_fa861.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_vt_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_vt_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_vt_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_vt_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_vt_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_3e54a.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_ff_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_ff_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_ff_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_ff_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_ff_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_6ddac.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_cr_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_cr_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_cr_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_cr_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_cr_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_5cc57.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_so_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_so_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_so_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_so_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_so_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_b0cc5.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_si_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_si_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_si_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_si_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_si_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_c4b20.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_dle_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_dle_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_dle_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_dle_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_dle_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_32dcc.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_dc1_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_dc1_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_dc1_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_dc1_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_dc1_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_a0481.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_dc2_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_dc2_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_dc2_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_dc2_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_dc2_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_8f2fd.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_dc3_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_dc3_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_dc3_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_dc3_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_dc3_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_09876.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_dc4_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_dc4_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_dc4_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_dc4_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_dc4_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_32105.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_nak_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_nak_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_nak_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_nak_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_nak_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_4038b.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_syn_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_syn_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_syn_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_syn_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_syn_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_b3b79.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_etb_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_etb_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_etb_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_etb_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_etb_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_96610.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_can_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_can_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_can_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_can_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_can_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_0fbb0.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_em_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_em_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_em_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_em_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_em_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_8d315.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_sub_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_sub_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_sub_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_sub_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_sub_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_f1c48.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_esc_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_esc_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_esc_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_esc_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_esc_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_995aa.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_fs_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_fs_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_fs_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_fs_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_fs_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_a5177.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_gs_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_gs_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_gs_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_gs_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_gs_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_4b7b2.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_rs_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_rs_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_rs_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_rs_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_rs_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_60ed4.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_us_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_us_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_us_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_us_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_us_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_e1f81.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::space_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).space_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).space_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).space_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).space_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_6d997.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle =
            FactoryBase_Factory::exclamation_mark_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).exclamation_mark_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).exclamation_mark_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).exclamation_mark_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).exclamation_mark_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_48eb4.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::double_quotes_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).double_quotes_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).double_quotes_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).double_quotes_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).double_quotes_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_8808c.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::hash_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).hash_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).hash_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).hash_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).hash_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_b98eb.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::dollar_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dollar_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dollar_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dollar_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dollar_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_05882.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::percent_sign_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).percent_sign_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).percent_sign_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).percent_sign_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).percent_sign_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_26d38.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ampersand_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ampersand_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ampersand_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ampersand_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ampersand_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_43c76.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::single_quote_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).single_quote_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).single_quote_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).single_quote_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).single_quote_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_37cbf.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle =
            FactoryBase_Factory::open_parenthesis_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).open_parenthesis_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).open_parenthesis_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).open_parenthesis_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).open_parenthesis_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_30cc1.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle =
            FactoryBase_Factory::close_parenthesis_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).close_parenthesis_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).close_parenthesis_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).close_parenthesis_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).close_parenthesis_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_0bdb3.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::asterisk_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).asterisk_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).asterisk_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).asterisk_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).asterisk_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_b1f20.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::plus_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).plus_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).plus_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).plus_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).plus_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_6bdea.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::comma_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).comma_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).comma_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).comma_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).comma_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_58907.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::minus_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).minus_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).minus_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).minus_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).minus_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_63f11.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::dot_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dot_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dot_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dot_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dot_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_82681.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::slash_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).slash_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).slash_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).slash_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).slash_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_e43b8.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::zero_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).zero_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).zero_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).zero_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).zero_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_5206b.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::one_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).one_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).one_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).one_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).one_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_485a4.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::two_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).two_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).two_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).two_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).two_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_6620f.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::three_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).three_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).three_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).three_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).three_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_a181d.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::four_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).four_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).four_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).four_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).four_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_c18a0.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::five_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).five_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).five_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).five_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).five_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_6ecdf.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::six_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).six_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).six_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).six_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).six_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_57da8.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::seven_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).seven_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).seven_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).seven_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).seven_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_202bd.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::eight_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).eight_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).eight_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).eight_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).eight_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_37da5.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::nine_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).nine_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).nine_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).nine_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).nine_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_f19da.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::colon_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).colon_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).colon_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).colon_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).colon_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_ed53f.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::semicolon_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).semicolon_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).semicolon_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).semicolon_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).semicolon_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_4eb82.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::less_than_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).less_than_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).less_than_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).less_than_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).less_than_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_e340d.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::equals_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).equals_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).equals_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).equals_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).equals_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_5f9ab.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::greater_than_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).greater_than_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).greater_than_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).greater_than_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).greater_than_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_9c091.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::question_mark_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).question_mark_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).question_mark_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).question_mark_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).question_mark_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_ad046.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::at_sign_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).at_sign_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).at_sign_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).at_sign_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).at_sign_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_0bbcb.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::A_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).A_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).A_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).A_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).A_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_17d24.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::B_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).B_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).B_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).B_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).B_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_85c83.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::C_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).C_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).C_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).C_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).C_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_80b6d.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::D_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).D_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).D_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).D_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).D_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_633c6.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::E_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).E_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).E_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).E_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).E_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_baea5.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::F_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).F_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).F_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).F_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).F_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_e0539.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::G_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).G_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).G_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).G_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).G_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_18cba.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::H_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).H_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).H_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).H_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).H_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_37e4a.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::I_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).I_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).I_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).I_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).I_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_b1072.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::J_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).J_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).J_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).J_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).J_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_0d98d.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::K_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).K_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).K_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).K_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).K_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_a6a37.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::L_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).L_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).L_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).L_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).L_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_3ec77.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::M_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).M_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).M_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).M_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).M_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_a4c56.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::N_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).N_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).N_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).N_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).N_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_c3ea8.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::O_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).O_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).O_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).O_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).O_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_c2a93.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::P_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).P_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).P_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).P_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).P_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_232cc.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::Q_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).Q_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).Q_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).Q_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).Q_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_c2309.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::R_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).R_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).R_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).R_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).R_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_f6b39.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::S_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).S_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).S_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).S_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).S_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_3ab9a.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::T_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).T_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).T_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).T_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).T_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_092c1.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::U_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).U_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).U_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).U_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).U_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_647ae.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::V_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).V_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).V_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).V_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).V_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_96cf9.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::W_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).W_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).W_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).W_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).W_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_1570e.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::X_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).X_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).X_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).X_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).X_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_86cd3.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::Y_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).Y_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).Y_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).Y_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).Y_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_e0fa0.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::Z_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).Z_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).Z_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).Z_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).Z_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_84746.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::open_bracket_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).open_bracket_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).open_bracket_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).open_bracket_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).open_bracket_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_f4826.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::backslash_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).backslash_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).backslash_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).backslash_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).backslash_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_67f4d.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::close_bracket_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).close_bracket_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).close_bracket_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).close_bracket_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).close_bracket_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_d8cb0.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::caret_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).caret_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).caret_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).caret_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).caret_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_ba3e2.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::underscore_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).underscore_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).underscore_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).underscore_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).underscore_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_65ed4.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::backtick_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).backtick_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).backtick_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).backtick_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).backtick_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_f30bf.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::a_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).a_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).a_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).a_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).a_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_1f3dc.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::b_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).b_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).b_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).b_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).b_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_06a09.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::c_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).c_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).c_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).c_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).c_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_59d2e.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::d_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).d_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).d_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).d_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).d_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_0110f.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::e_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).e_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).e_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).e_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).e_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_cc637.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::f_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).f_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).f_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).f_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).f_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_ccc5e.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::g_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).g_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).g_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).g_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).g_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_72295.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::h_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).h_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).h_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).h_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).h_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_bbd38.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::i_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).i_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).i_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).i_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).i_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_273e7.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::j_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).j_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).j_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).j_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).j_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_49ab8.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::k_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).k_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).k_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).k_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).k_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_c4a01.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::l_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).l_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).l_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).l_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).l_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_fa9c9.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::m_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).m_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).m_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).m_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).m_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_b4b37.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::n_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).n_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).n_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).n_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).n_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_3bf44.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::o_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).o_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).o_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).o_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).o_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_0c67e.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::p_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).p_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).p_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).p_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).p_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_ddd6d.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::q_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).q_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).q_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).q_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).q_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_2d843.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::r_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).r_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).r_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).r_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).r_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_96c16.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::s_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).s_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).s_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).s_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).s_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_f0986.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::t_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).t_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).t_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).t_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).t_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_7e46a.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::u_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).u_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).u_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).u_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).u_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_d1a18.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::v_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).v_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).v_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).v_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).v_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_d7857.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::w_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).w_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).w_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).w_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).w_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_27da3.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::x_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).x_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).x_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).x_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).x_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_37e31.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::y_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).y_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).y_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).y_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).y_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_7f158.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::z_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).z_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).z_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).z_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).z_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_06251.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::open_brace_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).open_brace_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).open_brace_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).open_brace_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).open_brace_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_7d0df.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::pipe_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).pipe_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).pipe_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).pipe_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).pipe_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_b95d4.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::close_brace_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).close_brace_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).close_brace_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).close_brace_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).close_brace_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_c9809.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::tilde_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).tilde_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).tilde_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).tilde_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).tilde_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_1955c.p() as *const u8,
            (size_of::<[i8; 2]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::ascii_del_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).ascii_del_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).ascii_del_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).ascii_del_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).ascii_del_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_72b83.p() as *const u8,
            (size_of::<[i8; 10]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::anonymous_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).anonymous_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).anonymous_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).anonymous_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).anonymous_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_96549.p() as *const u8,
            (size_of::<[i8; 10]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::arguments_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).arguments_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).arguments_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).arguments_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).arguments_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_cfa59.p() as *const u8,
            (size_of::<[i8; 3]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::as_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).as_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).as_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).as_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).as_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_5b32a.p() as *const u8,
            (size_of::<[i8; 7]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::assert_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).assert_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).assert_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).assert_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).assert_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_edf2c.p() as *const u8,
            (size_of::<[i8; 6]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::async_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).async_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).async_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).async_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).async_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_173bd.p() as *const u8,
            (size_of::<[i8; 7]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::bigint_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).bigint_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).bigint_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).bigint_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).bigint_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_fb67f.p() as *const u8,
            (size_of::<[i8; 8]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::boolean_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).boolean_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).boolean_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).boolean_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).boolean_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_41b2e.p() as *const u8,
            (size_of::<[i8; 11]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::computed_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).computed_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).computed_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).computed_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).computed_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_a38de.p() as *const u8,
            (size_of::<[i8; 12]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::constructor_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).constructor_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).constructor_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).constructor_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).constructor_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_a7e4f.p() as *const u8,
            (size_of::<[i8; 8]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::default_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).default_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).default_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).default_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).default_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_4c108.p() as *const u8,
            (size_of::<[i8; 6]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::defer_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).defer_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).defer_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).defer_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).defer_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_5a47d.p() as *const u8,
            (size_of::<[i8; 5]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::done_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).done_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).done_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).done_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).done_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_f08f9.p() as *const u8,
            (size_of::<[i8; 7]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::dot_brand_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dot_brand_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dot_brand_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dot_brand_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dot_brand_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_12f1e.p() as *const u8,
            (size_of::<[i8; 7]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::dot_catch_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dot_catch_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dot_catch_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dot_catch_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dot_catch_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_260da.p() as *const u8,
            (size_of::<[i8; 9]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::dot_default_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dot_default_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dot_default_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dot_default_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dot_default_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_a0a90.p() as *const u8,
            (size_of::<[i8; 5]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::dot_for_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dot_for_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dot_for_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dot_for_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dot_for_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_35307.p() as *const u8,
            (size_of::<[i8; 18]>() - 1) as i32 as usize,
        );
        let handle =
            FactoryBase_Factory::dot_generator_object_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dot_generator_object_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dot_generator_object_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dot_generator_object_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dot_generator_object_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_b2fe8.p() as *const u8,
            (size_of::<[i8; 13]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::dot_home_object_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dot_home_object_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dot_home_object_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dot_home_object_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dot_home_object_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_d4324.p() as *const u8,
            (size_of::<[i8; 12]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::dot_new_target_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dot_new_target_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dot_new_target_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dot_new_target_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dot_new_target_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_6a979.p() as *const u8,
            (size_of::<[i8; 13]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::dot_repl_result_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dot_repl_result_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dot_repl_result_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dot_repl_result_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dot_repl_result_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_085f1.p() as *const u8,
            (size_of::<[i8; 8]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::dot_result_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dot_result_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dot_result_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dot_result_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dot_result_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_f3603.p() as *const u8,
            (size_of::<[i8; 20]>() - 1) as i32 as usize,
        );
        let handle =
            FactoryBase_Factory::dot_static_home_object_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dot_static_home_object_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dot_static_home_object_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dot_static_home_object_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dot_static_home_object_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_cca59.p() as *const u8,
            (size_of::<[i8; 12]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::dot_switch_tag_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dot_switch_tag_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dot_switch_tag_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dot_switch_tag_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dot_switch_tag_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_408f9.p() as *const u8,
            (size_of::<[i8; 15]>() - 1) as i32 as usize,
        );
        let handle =
            FactoryBase_Factory::dot_this_function_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).dot_this_function_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).dot_this_function_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).dot_this_function_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).dot_this_function_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_39ba1.p() as *const u8,
            (size_of::<[i8; 1]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::empty_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).empty_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).empty_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).empty_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).empty_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_1166f.p() as *const u8,
            (size_of::<[i8; 5]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::eval_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).eval_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).eval_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).eval_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).eval_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_ebbd6.p() as *const u8,
            (size_of::<[i8; 5]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::from_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).from_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).from_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).from_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).from_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_8349b.p() as *const u8,
            (size_of::<[i8; 9]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::function_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).function_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).function_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).function_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).function_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_41135.p() as *const u8,
            (size_of::<[i8; 5]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::get_space_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).get_space_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).get_space_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).get_space_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).get_space_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_734ba.p() as *const u8,
            (size_of::<[i8; 7]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::length_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).length_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).length_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).length_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).length_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_50873.p() as *const u8,
            (size_of::<[i8; 4]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::let_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).let_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).let_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).let_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).let_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_293c9.p() as *const u8,
            (size_of::<[i8; 5]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::meta_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).meta_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).meta_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).meta_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).meta_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_7782b.p() as *const u8,
            (size_of::<[i8; 7]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::native_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).native_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).native_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).native_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).native_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_fa13f.p() as *const u8,
            (size_of::<[i8; 5]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::next_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).next_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).next_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).next_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).next_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_596cd.p() as *const u8,
            (size_of::<[i8; 7]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::number_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).number_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).number_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).number_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).number_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_5edc6.p() as *const u8,
            (size_of::<[i8; 7]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::object_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).object_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).object_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).object_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).object_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_dcab2.p() as *const u8,
            (size_of::<[i8; 13]>() - 1) as i32 as usize,
        );
        let handle =
            FactoryBase_Factory::private_constructor_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).private_constructor_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).private_constructor_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).private_constructor_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).private_constructor_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_a3592.p() as *const u8,
            (size_of::<[i8; 10]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::proto_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).proto_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).proto_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).proto_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).proto_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_03681.p() as *const u8,
            (size_of::<[i8; 10]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::prototype_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).prototype_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).prototype_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).prototype_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).prototype_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_26858.p() as *const u8,
            (size_of::<[i8; 7]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::return_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).return_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).return_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).return_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).return_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_9aad0.p() as *const u8,
            (size_of::<[i8; 5]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::set_space_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).set_space_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).set_space_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).set_space_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).set_space_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_be92e.p() as *const u8,
            (size_of::<[i8; 7]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::source_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).source_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).source_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).source_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).source_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_d3c38.p() as *const u8,
            (size_of::<[i8; 7]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::string_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).string_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).string_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).string_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).string_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_92b12.p() as *const u8,
            (size_of::<[i8; 7]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::symbol_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).symbol_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).symbol_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).symbol_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).symbol_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_d96a2.p() as *const u8,
            (size_of::<[i8; 7]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::target_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).target_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).target_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).target_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).target_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_6be40.p() as *const u8,
            (size_of::<[i8; 5]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::this_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).this_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).this_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).this_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).this_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_e4c25.p() as *const u8,
            (size_of::<[i8; 6]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::throw_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).throw_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).throw_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).throw_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).throw_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_09cc0.p() as *const u8,
            (size_of::<[i8; 10]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::undefined_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).undefined_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).undefined_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).undefined_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).undefined_string_),
        );
        let mut literal = Vector_const_u8::new_u8_ptr(
            internal_AstStringConstants_ctor_data_326_381fe.p() as *const u8,
            (size_of::<[i8; 6]>() - 1) as i32 as usize,
        );
        let handle = FactoryBase_Factory::value_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let mut raw_hash_field = Name::raw_hash_field(&raw const (*handle.op_arrow().op_arrow()).base.base);
        (*this).value_string_ =
            Zone::New_AstRawString_7752(&raw mut (*this).zone_, &mut true, &raw mut literal, &raw mut raw_hash_field);
        AstRawString::set_string((*this).value_string_, handle);
        AstRawStringMap::InsertNew(
            &raw mut (*this).string_table_,
            &raw const (*this).value_string_ as *const *const AstRawString,
            AstRawString::Hash((*this).value_string_),
        );
    }
}

pub static internal_AstStringConstants_ctor_data_326_a3592: rt::Const<[i8; 10]> =
    rt::Const::new(rt::chars(b"__proto__"));

pub static internal_AstStringConstants_ctor_data_326_72b83: rt::Const<[i8; 10]> =
    rt::Const::new(rt::chars(b"anonymous"));

pub static internal_AstStringConstants_ctor_data_326_96549: rt::Const<[i8; 10]> =
    rt::Const::new(rt::chars(b"arguments"));

pub static internal_AstStringConstants_ctor_data_326_03681: rt::Const<[i8; 10]> =
    rt::Const::new(rt::chars(b"prototype"));

pub static internal_AstStringConstants_ctor_data_326_09cc0: rt::Const<[i8; 10]> =
    rt::Const::new(rt::chars(b"undefined"));

pub static internal_AstStringConstants_ctor_data_326_41b2e: rt::Const<[i8; 11]> =
    rt::Const::new(rt::chars(b"<computed>"));

pub static internal_AstStringConstants_ctor_data_326_d4324: rt::Const<[i8; 12]> =
    rt::Const::new(rt::chars(b".new.target"));

pub static internal_AstStringConstants_ctor_data_326_cca59: rt::Const<[i8; 12]> =
    rt::Const::new(rt::chars(b".switch_tag"));

pub static internal_AstStringConstants_ctor_data_326_a38de: rt::Const<[i8; 12]> =
    rt::Const::new(rt::chars(b"constructor"));

pub static internal_AstStringConstants_ctor_data_326_dcab2: rt::Const<[i8; 13]> =
    rt::Const::new(rt::chars(b"#constructor"));

pub static internal_AstStringConstants_ctor_data_326_b2fe8: rt::Const<[i8; 13]> =
    rt::Const::new(rt::chars(b".home_object"));

pub static internal_AstStringConstants_ctor_data_326_6a979: rt::Const<[i8; 13]> =
    rt::Const::new(rt::chars(b".repl_result"));

pub static internal_AstStringConstants_ctor_data_326_408f9: rt::Const<[i8; 15]> =
    rt::Const::new(rt::chars(b".this_function"));

pub static internal_AstStringConstants_ctor_data_326_35307: rt::Const<[i8; 18]> =
    rt::Const::new(rt::chars(b".generator_object"));

pub static internal_AstStringConstants_ctor_data_326_39ba1: rt::Const<[i8; 1]> = rt::Const::new(rt::zeroed());

pub static internal_AstStringConstants_ctor_data_326_f3603: rt::Const<[i8; 20]> =
    rt::Const::new(rt::chars(b".static_home_object"));

pub static internal_AstStringConstants_ctor_data_326_4a3c5: rt::Const<[i8; 2]> = rt::Const::new([1, 0]);

pub static internal_AstStringConstants_ctor_data_326_fa861: rt::Const<[i8; 2]> = rt::Const::new([11, 0]);

pub static internal_AstStringConstants_ctor_data_326_3e54a: rt::Const<[i8; 2]> = rt::Const::new([12, 0]);

pub static internal_AstStringConstants_ctor_data_326_1955c: rt::Const<[i8; 2]> = rt::Const::new([127, 0]);

pub static internal_AstStringConstants_ctor_data_326_6ddac: rt::Const<[i8; 2]> = rt::Const::new([13, 0]);

pub static internal_AstStringConstants_ctor_data_326_5cc57: rt::Const<[i8; 2]> = rt::Const::new([14, 0]);

pub static internal_AstStringConstants_ctor_data_326_b0cc5: rt::Const<[i8; 2]> = rt::Const::new([15, 0]);

pub static internal_AstStringConstants_ctor_data_326_c4b20: rt::Const<[i8; 2]> = rt::Const::new([16, 0]);

pub static internal_AstStringConstants_ctor_data_326_32dcc: rt::Const<[i8; 2]> = rt::Const::new([17, 0]);

pub static internal_AstStringConstants_ctor_data_326_a0481: rt::Const<[i8; 2]> = rt::Const::new([18, 0]);

pub static internal_AstStringConstants_ctor_data_326_8f2fd: rt::Const<[i8; 2]> = rt::Const::new([19, 0]);

pub static internal_AstStringConstants_ctor_data_326_6188b: rt::Const<[i8; 2]> = rt::Const::new([2, 0]);

pub static internal_AstStringConstants_ctor_data_326_09876: rt::Const<[i8; 2]> = rt::Const::new([20, 0]);

pub static internal_AstStringConstants_ctor_data_326_32105: rt::Const<[i8; 2]> = rt::Const::new([21, 0]);

pub static internal_AstStringConstants_ctor_data_326_4038b: rt::Const<[i8; 2]> = rt::Const::new([22, 0]);

pub static internal_AstStringConstants_ctor_data_326_b3b79: rt::Const<[i8; 2]> = rt::Const::new([23, 0]);

pub static internal_AstStringConstants_ctor_data_326_96610: rt::Const<[i8; 2]> = rt::Const::new([24, 0]);

pub static internal_AstStringConstants_ctor_data_326_0fbb0: rt::Const<[i8; 2]> = rt::Const::new([25, 0]);

pub static internal_AstStringConstants_ctor_data_326_8d315: rt::Const<[i8; 2]> = rt::Const::new([26, 0]);

pub static internal_AstStringConstants_ctor_data_326_f1c48: rt::Const<[i8; 2]> = rt::Const::new([27, 0]);

pub static internal_AstStringConstants_ctor_data_326_995aa: rt::Const<[i8; 2]> = rt::Const::new([28, 0]);

pub static internal_AstStringConstants_ctor_data_326_a5177: rt::Const<[i8; 2]> = rt::Const::new([29, 0]);

pub static internal_AstStringConstants_ctor_data_326_fd959: rt::Const<[i8; 2]> = rt::Const::new([3, 0]);

pub static internal_AstStringConstants_ctor_data_326_4b7b2: rt::Const<[i8; 2]> = rt::Const::new([30, 0]);

pub static internal_AstStringConstants_ctor_data_326_60ed4: rt::Const<[i8; 2]> = rt::Const::new([31, 0]);

pub static internal_AstStringConstants_ctor_data_326_e833b: rt::Const<[i8; 2]> = rt::Const::new([4, 0]);

pub static internal_AstStringConstants_ctor_data_326_0ddaf: rt::Const<[i8; 2]> = rt::Const::new([5, 0]);

pub static internal_AstStringConstants_ctor_data_326_e8acf: rt::Const<[i8; 2]> = rt::Const::new([6, 0]);

pub static internal_AstStringConstants_ctor_data_326_1eead: rt::Const<[i8; 2]> = rt::Const::new([7, 0]);

pub static internal_AstStringConstants_ctor_data_326_7a5c0: rt::Const<[i8; 2]> = rt::Const::new([8, 0]);

pub static internal_AstStringConstants_ctor_data_326_e1f81: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b" "));

pub static internal_AstStringConstants_ctor_data_326_6d997: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"!"));

pub static internal_AstStringConstants_ctor_data_326_8808c: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"#"));

pub static internal_AstStringConstants_ctor_data_326_b98eb: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"$"));

pub static internal_AstStringConstants_ctor_data_326_05882: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"%"));

pub static internal_AstStringConstants_ctor_data_326_26d38: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"&"));

pub static internal_AstStringConstants_ctor_data_326_43c76: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"'"));

pub static internal_AstStringConstants_ctor_data_326_37cbf: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"("));

pub static internal_AstStringConstants_ctor_data_326_30cc1: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b")"));

pub static internal_AstStringConstants_ctor_data_326_0bdb3: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"*"));

pub static internal_AstStringConstants_ctor_data_326_b1f20: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"+"));

pub static internal_AstStringConstants_ctor_data_326_6bdea: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b","));

pub static internal_AstStringConstants_ctor_data_326_58907: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"-"));

pub static internal_AstStringConstants_ctor_data_326_63f11: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"."));

pub static internal_AstStringConstants_ctor_data_326_82681: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"/"));

pub static internal_AstStringConstants_ctor_data_326_e43b8: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"0"));

pub static internal_AstStringConstants_ctor_data_326_5206b: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"1"));

pub static internal_AstStringConstants_ctor_data_326_485a4: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"2"));

pub static internal_AstStringConstants_ctor_data_326_6620f: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"3"));

pub static internal_AstStringConstants_ctor_data_326_a181d: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"4"));

pub static internal_AstStringConstants_ctor_data_326_c18a0: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"5"));

pub static internal_AstStringConstants_ctor_data_326_6ecdf: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"6"));

pub static internal_AstStringConstants_ctor_data_326_57da8: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"7"));

pub static internal_AstStringConstants_ctor_data_326_202bd: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"8"));

pub static internal_AstStringConstants_ctor_data_326_37da5: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"9"));

pub static internal_AstStringConstants_ctor_data_326_f19da: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b":"));

pub static internal_AstStringConstants_ctor_data_326_ed53f: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b";"));

pub static internal_AstStringConstants_ctor_data_326_4eb82: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"<"));

pub static internal_AstStringConstants_ctor_data_326_e340d: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"="));

pub static internal_AstStringConstants_ctor_data_326_5f9ab: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b">"));

pub static internal_AstStringConstants_ctor_data_326_9c091: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"?"));

pub static internal_AstStringConstants_ctor_data_326_ad046: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"@"));

pub static internal_AstStringConstants_ctor_data_326_0bbcb: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"A"));

pub static internal_AstStringConstants_ctor_data_326_17d24: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"B"));

pub static internal_AstStringConstants_ctor_data_326_85c83: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"C"));

pub static internal_AstStringConstants_ctor_data_326_80b6d: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"D"));

pub static internal_AstStringConstants_ctor_data_326_633c6: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"E"));

pub static internal_AstStringConstants_ctor_data_326_baea5: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"F"));

pub static internal_AstStringConstants_ctor_data_326_e0539: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"G"));

pub static internal_AstStringConstants_ctor_data_326_18cba: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"H"));

pub static internal_AstStringConstants_ctor_data_326_37e4a: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"I"));

pub static internal_AstStringConstants_ctor_data_326_b1072: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"J"));

pub static internal_AstStringConstants_ctor_data_326_0d98d: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"K"));

pub static internal_AstStringConstants_ctor_data_326_a6a37: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"L"));

pub static internal_AstStringConstants_ctor_data_326_3ec77: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"M"));

pub static internal_AstStringConstants_ctor_data_326_a4c56: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"N"));

pub static internal_AstStringConstants_ctor_data_326_c3ea8: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"O"));

pub static internal_AstStringConstants_ctor_data_326_c2a93: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"P"));

pub static internal_AstStringConstants_ctor_data_326_232cc: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"Q"));

pub static internal_AstStringConstants_ctor_data_326_c2309: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"R"));

pub static internal_AstStringConstants_ctor_data_326_f6b39: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"S"));

pub static internal_AstStringConstants_ctor_data_326_3ab9a: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"T"));

pub static internal_AstStringConstants_ctor_data_326_092c1: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"U"));

pub static internal_AstStringConstants_ctor_data_326_647ae: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"V"));

pub static internal_AstStringConstants_ctor_data_326_96cf9: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"W"));

pub static internal_AstStringConstants_ctor_data_326_1570e: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"X"));

pub static internal_AstStringConstants_ctor_data_326_86cd3: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"Y"));

pub static internal_AstStringConstants_ctor_data_326_e0fa0: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"Z"));

pub static internal_AstStringConstants_ctor_data_326_84746: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"["));

pub static internal_AstStringConstants_ctor_data_326_48eb4: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"\""));

pub static internal_AstStringConstants_ctor_data_326_f4826: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"\\"));

pub static internal_AstStringConstants_ctor_data_326_7b77d: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"\n"));

pub static internal_AstStringConstants_ctor_data_326_bf847: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"\t"));

pub static internal_AstStringConstants_ctor_data_326_67f4d: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"]"));

pub static internal_AstStringConstants_ctor_data_326_d8cb0: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"^"));

pub static internal_AstStringConstants_ctor_data_326_ba3e2: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"_"));

pub static internal_AstStringConstants_ctor_data_326_65ed4: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"`"));

pub static internal_AstStringConstants_ctor_data_326_f30bf: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"a"));

pub static internal_AstStringConstants_ctor_data_326_1f3dc: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"b"));

pub static internal_AstStringConstants_ctor_data_326_06a09: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"c"));

pub static internal_AstStringConstants_ctor_data_326_59d2e: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"d"));

pub static internal_AstStringConstants_ctor_data_326_0110f: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"e"));

pub static internal_AstStringConstants_ctor_data_326_cc637: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"f"));

pub static internal_AstStringConstants_ctor_data_326_ccc5e: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"g"));

pub static internal_AstStringConstants_ctor_data_326_72295: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"h"));

pub static internal_AstStringConstants_ctor_data_326_bbd38: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"i"));

pub static internal_AstStringConstants_ctor_data_326_273e7: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"j"));

pub static internal_AstStringConstants_ctor_data_326_49ab8: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"k"));

pub static internal_AstStringConstants_ctor_data_326_c4a01: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"l"));

pub static internal_AstStringConstants_ctor_data_326_fa9c9: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"m"));

pub static internal_AstStringConstants_ctor_data_326_b4b37: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"n"));

pub static internal_AstStringConstants_ctor_data_326_3bf44: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"o"));

pub static internal_AstStringConstants_ctor_data_326_0c67e: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"p"));

pub static internal_AstStringConstants_ctor_data_326_ddd6d: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"q"));

pub static internal_AstStringConstants_ctor_data_326_2d843: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"r"));

pub static internal_AstStringConstants_ctor_data_326_96c16: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"s"));

pub static internal_AstStringConstants_ctor_data_326_f0986: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"t"));

pub static internal_AstStringConstants_ctor_data_326_7e46a: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"u"));

pub static internal_AstStringConstants_ctor_data_326_d1a18: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"v"));

pub static internal_AstStringConstants_ctor_data_326_d7857: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"w"));

pub static internal_AstStringConstants_ctor_data_326_27da3: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"x"));

pub static internal_AstStringConstants_ctor_data_326_37e31: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"y"));

pub static internal_AstStringConstants_ctor_data_326_7f158: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"z"));

pub static internal_AstStringConstants_ctor_data_326_06251: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"{"));

pub static internal_AstStringConstants_ctor_data_326_7d0df: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"|"));

pub static internal_AstStringConstants_ctor_data_326_b95d4: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"}"));

pub static internal_AstStringConstants_ctor_data_326_c9809: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"~"));

pub static internal_AstStringConstants_ctor_data_326_00884: rt::Const<[i8; 2]> = rt::Const::new(rt::zeroed());

pub static internal_AstStringConstants_ctor_data_326_cfa59: rt::Const<[i8; 3]> = rt::Const::new(rt::chars(b"as"));

pub static internal_AstStringConstants_ctor_data_326_50873: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"let"));

pub static internal_AstStringConstants_ctor_data_326_a0a90: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b".for"));

pub static internal_AstStringConstants_ctor_data_326_5a47d: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"done"));

pub static internal_AstStringConstants_ctor_data_326_1166f: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"eval"));

pub static internal_AstStringConstants_ctor_data_326_ebbd6: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"from"));

pub static internal_AstStringConstants_ctor_data_326_41135: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"get "));

pub static internal_AstStringConstants_ctor_data_326_293c9: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"meta"));

pub static internal_AstStringConstants_ctor_data_326_fa13f: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"next"));

pub static internal_AstStringConstants_ctor_data_326_9aad0: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"set "));

pub static internal_AstStringConstants_ctor_data_326_6be40: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"this"));

pub static internal_AstStringConstants_ctor_data_326_edf2c: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"async"));

pub static internal_AstStringConstants_ctor_data_326_4c108: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"defer"));

pub static internal_AstStringConstants_ctor_data_326_e4c25: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"throw"));

pub static internal_AstStringConstants_ctor_data_326_381fe: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"value"));

pub static internal_AstStringConstants_ctor_data_326_f08f9: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b".brand"));

pub static internal_AstStringConstants_ctor_data_326_12f1e: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b".catch"));

pub static internal_AstStringConstants_ctor_data_326_5b32a: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"assert"));

pub static internal_AstStringConstants_ctor_data_326_173bd: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"bigint"));

pub static internal_AstStringConstants_ctor_data_326_734ba: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"length"));

pub static internal_AstStringConstants_ctor_data_326_7782b: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"native"));

pub static internal_AstStringConstants_ctor_data_326_596cd: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"number"));

pub static internal_AstStringConstants_ctor_data_326_5edc6: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"object"));

pub static internal_AstStringConstants_ctor_data_326_26858: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"return"));

pub static internal_AstStringConstants_ctor_data_326_be92e: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"source"));

pub static internal_AstStringConstants_ctor_data_326_d3c38: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"string"));

pub static internal_AstStringConstants_ctor_data_326_92b12: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"symbol"));

pub static internal_AstStringConstants_ctor_data_326_d96a2: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"target"));

pub static internal_AstStringConstants_ctor_data_326_085f1: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b".result"));

pub static internal_AstStringConstants_ctor_data_326_fb67f: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"boolean"));

pub static internal_AstStringConstants_ctor_data_326_a7e4f: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"default"));

pub static internal_AstStringConstants_ctor_data_326_260da: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b".default"));

pub static internal_AstStringConstants_ctor_data_326_8349b: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"function"));

impl AstValueFactory {
    pub unsafe fn GetOneByteStringInternal(this: *mut Self, literal: Vector_const_u8) -> *const AstRawString {
        if literal.length() == 1 {
            let key = *literal.op_index(0);
            if (key as i32) < AstStringConstants::kMaxOneCharStringValue {
                return AstStringConstants::one_character_string((*this).string_constants_, key as i32);
            }
        }
        let raw_hash_field = StringHasher::HashSequentialString_u8(
            literal.begin(),
            literal.length() as u32,
            (*this).hash_seed_,
            std::ptr::null_mut::<optional_bool>(),
        );
        Self::GetString_u32(this, raw_hash_field, true, literal)
    }

    pub unsafe fn GetTwoByteStringInternal(this: *mut Self, literal: Vector_const_u16) -> *const AstRawString {
        let raw_hash_field = StringHasher::HashSequentialString_u16(
            literal.begin(),
            literal.length() as u32,
            (*this).hash_seed_,
            std::ptr::null_mut::<optional_bool>(),
        );
        Self::GetString_u32(this, raw_hash_field, false, Vector_const_u8::cast_const_u16(literal))
    }

    pub unsafe fn GetString(
        this: *mut Self,
        literal: Tagged_String_,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *const AstRawString {
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(String__FlatContent);
        String_::GetFlatContent_SharedStringAccessGuardIfNeeded_ref(
            &raw mut content,
            literal.op_arrow(),
            &raw const no_gc,
            access_guard,
        );
        if String__FlatContent::IsOneByte(&raw const content) {
            return Self::GetOneByteStringInternal(this, String__FlatContent::ToOneByteVector(&raw const content));
        }
        let vector = String__FlatContent::ToUC16Vector(&raw const content);
        if String_::IsOneByte(vector.begin(), vector.length() as u32) {
            rt::large!(one_byte, SmallVector_u8_64);
            SmallVector_u8_64::ctor(one_byte, vector.length() as usize, rt::zeroed!(allocator_u8));
            let _one_byte = rt::guard(one_byte);
            CopyChars_u16_u8(SmallVector_u8_64::data(one_byte), vector.begin(), vector.length() as usize);
            return Self::GetOneByteStringInternal(
                this,
                Vector_const_u8::new_u8_ptr(SmallVector_u8_64::data(one_byte), vector.length() as usize),
            );
        }
        Self::GetTwoByteStringInternal(this, vector)
    }

    pub unsafe fn NewConsString(this: *mut Self) -> *mut AstConsString {
        Zone::New_AstConsString(Self::single_parse_zone(this))
    }

    pub unsafe fn NewConsString_AstRawString_ptr(this: *mut Self, str_: *const AstRawString) -> *mut AstConsString {
        AstConsString::AddString(Self::NewConsString(this), Self::single_parse_zone(this), str_)
    }

    pub unsafe fn NewConsString_AstRawString_ptr_AstRawString_ptr(
        this: *mut Self,
        str1: *const AstRawString,
        str2: *const AstRawString,
    ) -> *mut AstConsString {
        AstConsString::AddString(
            AstConsString::AddString(Self::NewConsString(this), Self::single_parse_zone(this), str1),
            Self::single_parse_zone(this),
            str2,
        )
    }

    pub unsafe fn Internalize_Isolate(this: *mut Self, isolate: *mut Isolate) {
        // Strings need to be internalized before values, because values refer to
        // strings.
        let mut current = (*this).strings_;
        while !current.is_null() {
            let next = AstRawString::next(current);
            AstRawString::Internalize_Isolate(current, isolate);
            current = next;
        }
        Self::ResetStrings(this);
    }

    pub unsafe fn Internalize_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) {
        // Strings need to be internalized before values, because values refer to
        // strings.
        let mut current = (*this).strings_;
        while !current.is_null() {
            let next = AstRawString::next(current);
            AstRawString::Internalize_LocalIsolate(current, isolate);
            current = next;
        }
        Self::ResetStrings(this);
    }

    pub unsafe fn GetString_u32(
        this: *mut Self,
        mut raw_hash_field: u32,
        mut is_one_byte: bool,
        mut literal_bytes: Vector_const_u8,
    ) -> *const AstRawString {
        // literal_bytes here points to whatever the user passed, and this is OK
        // because we use vector_compare (which checks the contents) to compare
        // against the AstRawStrings which are in the string_table_. We should not
        // return this AstRawString.
        let mut key = AstRawString::new(is_one_byte, literal_bytes, raw_hash_field);
        let entry = AstRawStringMap::LookupOrInsert_AstRawString_ptr_Lambda_Lambda(
            &raw mut (*this).string_table_,
            &&raw mut key,
            AstRawString::Hash(&raw const key),
            &AstValueFactory_GetString_Lambda_413 {
                literal_bytes: &raw mut literal_bytes,
                this_: this,
                is_one_byte: &raw mut is_one_byte,
                raw_hash_field: &raw mut raw_hash_field,
            },
            &AstValueFactory_GetString_Lambda_426 { _empty: 0 },
        );
        (*entry).key
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueFactory_GetString_Lambda_413 {
    pub literal_bytes: *mut Vector_const_u8,
    pub this_: *mut AstValueFactory,
    pub is_one_byte: *mut bool,
    pub raw_hash_field: *mut u32,
}

impl AstValueFactory_GetString_Lambda_413 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut AstRawString {
        // Copy literal contents for later comparison.
        let length: i32 = (*(*this).literal_bytes).length();
        let new_literal_bytes =
            Zone::AllocateArray_u8_u8_array(AstValueFactory::ast_raw_string_zone((*this).this_), length as usize);
        rt::memcpy(
            new_literal_bytes as *mut rt::c_void,
            (*(*this).literal_bytes).begin() as *const rt::c_void,
            length as usize,
        );
        let new_string = Zone::New_AstRawString_352a(
            AstValueFactory::ast_raw_string_zone((*this).this_),
            (*this).is_one_byte,
            &mut Vector_const_u8::new_u8_ptr(new_literal_bytes, length as usize),
            (*this).raw_hash_field,
        );
        rt::check!(!new_string.is_null(), V8_Fatal, c"(new_string) != nullptr");
        AstValueFactory::AddString((*this).this_, new_string);
        new_string
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueFactory_GetString_Lambda_426 {
    pub _empty: u8,
}

impl AstValueFactory_GetString_Lambda_426 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> NoHashMapValue { rt::zeroed!(NoHashMapValue) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstRawString {
    pub next_: *mut AstRawString,
    pub literal_bytes_: Vector_const_u8,
    pub raw_hash_field_: u32,
    pub is_one_byte_: bool,
}

impl AstRawString {
    #[inline(always)]
    pub unsafe fn string_(&self) -> *mut Handle_InternalizedString {
        &raw const *self as *mut Handle_InternalizedString
    }
}

impl AstRawString {
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { (*this).literal_bytes_.length() == 0 }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        if Self::is_one_byte(this) { (*this).literal_bytes_.length() } else { (*this).literal_bytes_.length() / 2 }
    }

    // Access the physical representation:
    #[inline]
    pub unsafe fn is_one_byte(this: *const Self) -> bool { (*this).is_one_byte_ }

    #[inline]
    pub unsafe fn byte_length(this: *const Self) -> i32 { (*this).literal_bytes_.length() }

    #[inline]
    pub unsafe fn raw_data(this: *const Self) -> *const u8 { (*this).literal_bytes_.begin() }

    #[inline]
    pub unsafe fn IsPrivateName(this: *const Self) -> bool {
        Self::length(this) > 0 && Self::FirstCharacter(this) == b'#' as u16
    }

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> u32 { BitField_u32_2_30::decode((*this).raw_hash_field_) }

    #[inline(always)]
    pub unsafe fn string(this: *const Self) -> Handle_InternalizedString { *(*this).string_() }

    // Members accessed only by the AstValueFactory & related classes:
    #[inline]
    pub unsafe fn new(is_one_byte: bool, literal_bytes: Vector_const_u8, raw_hash_field: u32) -> Self {
        Self {
            next_: std::ptr::null_mut::<Self>(),
            literal_bytes_: literal_bytes,
            raw_hash_field_: raw_hash_field,
            is_one_byte_: is_one_byte,
        }
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut Self { (*this).next_ }

    #[inline]
    pub unsafe fn next_location(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_ }

    #[inline]
    pub unsafe fn set_string(this: *mut Self, string: Handle_InternalizedString) { *(*this).string_() = string; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstConsString {
    pub string_: Handle_String_,
    pub segment_: AstConsString_Segment,
}

impl AstConsString {
    #[inline]
    pub unsafe fn AddString(this: *mut Self, zone: *mut Zone, s: *const AstRawString) -> *mut Self {
        if AstRawString::IsEmpty(s) {
            return this;
        }
        if !Self::IsEmpty(this) {
            // We're putting the new string to the head of the list, meaning
            // the string segments will be in reverse order.
            let tmp = Zone::New_Segment_Segment_ref(zone, &raw mut (*this).segment_);
            (*this).segment_.next = tmp;
        }
        (*this).segment_.string = s;
        this
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { (*this).segment_.string.is_null() }

    #[inline]
    pub unsafe fn GetString_Isolate(this: *mut Self, isolate: *mut Isolate) -> Handle_String_ {
        if (*this).string_.base.is_null() {
            (*this).string_ = Self::Allocate_Isolate(this, isolate);
        }
        (*this).string_
    }

    #[inline]
    pub unsafe fn GetString_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) -> Handle_String_ {
        if (*this).string_.base.is_null() {
            (*this).string_ = Self::Allocate_LocalIsolate(this, isolate);
        }
        (*this).string_
    }

    #[inline]
    pub unsafe fn last(this: *const Self) -> *const AstRawString { (*this).segment_.string }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            string_: Handle_String_::new(),
            segment_: AstConsString_Segment {
                string: std::ptr::null::<AstRawString>(),
                next: std::ptr::null_mut::<AstConsString_Segment>(),
            },
        }
    }
}

// A linked list of AstRawStrings of the contents of this AstConsString.
// This list has several properties:
//
//   * For empty strings the string pointer is null,
//   * Appended raw strings are added to the head of the list, so they are in
//     reverse order
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstConsString_Segment {
    pub string: *const AstRawString,
    pub next: *mut AstConsString_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstBigInt {
    pub bigint_: *const i8,
}

impl AstBigInt {
    // |bigint| must be a NUL-terminated string of ASCII characters
    // representing a BigInt (suitable for passing to BigIntLiteral()
    // from conversions.h).
    #[inline]
    pub unsafe fn new(bigint: *const i8) -> Self { Self { bigint_: bigint } }

    #[inline]
    pub unsafe fn c_str(self) -> *const i8 { self.bigint_ }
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
        hash1 == hash2 && AstRawString::Equal(lookup_key, entry_key)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstStringConstants {
    pub zone_: Zone,
    pub string_table_: AstRawStringMap,
    pub hash_seed_: HashSeed,
    pub ascii_nul_string_: *mut AstRawString,
    pub ascii_soh_string_: *mut AstRawString,
    pub ascii_stx_string_: *mut AstRawString,
    pub ascii_etx_string_: *mut AstRawString,
    pub ascii_eot_string_: *mut AstRawString,
    pub ascii_enq_string_: *mut AstRawString,
    pub ascii_ack_string_: *mut AstRawString,
    pub ascii_bel_string_: *mut AstRawString,
    pub ascii_bs_string_: *mut AstRawString,
    pub ascii_ht_string_: *mut AstRawString,
    pub ascii_lf_string_: *mut AstRawString,
    pub ascii_vt_string_: *mut AstRawString,
    pub ascii_ff_string_: *mut AstRawString,
    pub ascii_cr_string_: *mut AstRawString,
    pub ascii_so_string_: *mut AstRawString,
    pub ascii_si_string_: *mut AstRawString,
    pub ascii_dle_string_: *mut AstRawString,
    pub ascii_dc1_string_: *mut AstRawString,
    pub ascii_dc2_string_: *mut AstRawString,
    pub ascii_dc3_string_: *mut AstRawString,
    pub ascii_dc4_string_: *mut AstRawString,
    pub ascii_nak_string_: *mut AstRawString,
    pub ascii_syn_string_: *mut AstRawString,
    pub ascii_etb_string_: *mut AstRawString,
    pub ascii_can_string_: *mut AstRawString,
    pub ascii_em_string_: *mut AstRawString,
    pub ascii_sub_string_: *mut AstRawString,
    pub ascii_esc_string_: *mut AstRawString,
    pub ascii_fs_string_: *mut AstRawString,
    pub ascii_gs_string_: *mut AstRawString,
    pub ascii_rs_string_: *mut AstRawString,
    pub ascii_us_string_: *mut AstRawString,
    pub space_string_: *mut AstRawString,
    pub exclamation_mark_string_: *mut AstRawString,
    pub double_quotes_string_: *mut AstRawString,
    pub hash_string_: *mut AstRawString,
    pub dollar_string_: *mut AstRawString,
    pub percent_sign_string_: *mut AstRawString,
    pub ampersand_string_: *mut AstRawString,
    pub single_quote_string_: *mut AstRawString,
    pub open_parenthesis_string_: *mut AstRawString,
    pub close_parenthesis_string_: *mut AstRawString,
    pub asterisk_string_: *mut AstRawString,
    pub plus_string_: *mut AstRawString,
    pub comma_string_: *mut AstRawString,
    pub minus_string_: *mut AstRawString,
    pub dot_string_: *mut AstRawString,
    pub slash_string_: *mut AstRawString,
    pub zero_string_: *mut AstRawString,
    pub one_string_: *mut AstRawString,
    pub two_string_: *mut AstRawString,
    pub three_string_: *mut AstRawString,
    pub four_string_: *mut AstRawString,
    pub five_string_: *mut AstRawString,
    pub six_string_: *mut AstRawString,
    pub seven_string_: *mut AstRawString,
    pub eight_string_: *mut AstRawString,
    pub nine_string_: *mut AstRawString,
    pub colon_string_: *mut AstRawString,
    pub semicolon_string_: *mut AstRawString,
    pub less_than_string_: *mut AstRawString,
    pub equals_string_: *mut AstRawString,
    pub greater_than_string_: *mut AstRawString,
    pub question_mark_string_: *mut AstRawString,
    pub at_sign_string_: *mut AstRawString,
    pub A_string_: *mut AstRawString,
    pub B_string_: *mut AstRawString,
    pub C_string_: *mut AstRawString,
    pub D_string_: *mut AstRawString,
    pub E_string_: *mut AstRawString,
    pub F_string_: *mut AstRawString,
    pub G_string_: *mut AstRawString,
    pub H_string_: *mut AstRawString,
    pub I_string_: *mut AstRawString,
    pub J_string_: *mut AstRawString,
    pub K_string_: *mut AstRawString,
    pub L_string_: *mut AstRawString,
    pub M_string_: *mut AstRawString,
    pub N_string_: *mut AstRawString,
    pub O_string_: *mut AstRawString,
    pub P_string_: *mut AstRawString,
    pub Q_string_: *mut AstRawString,
    pub R_string_: *mut AstRawString,
    pub S_string_: *mut AstRawString,
    pub T_string_: *mut AstRawString,
    pub U_string_: *mut AstRawString,
    pub V_string_: *mut AstRawString,
    pub W_string_: *mut AstRawString,
    pub X_string_: *mut AstRawString,
    pub Y_string_: *mut AstRawString,
    pub Z_string_: *mut AstRawString,
    pub open_bracket_string_: *mut AstRawString,
    pub backslash_string_: *mut AstRawString,
    pub close_bracket_string_: *mut AstRawString,
    pub caret_string_: *mut AstRawString,
    pub underscore_string_: *mut AstRawString,
    pub backtick_string_: *mut AstRawString,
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
    pub open_brace_string_: *mut AstRawString,
    pub pipe_string_: *mut AstRawString,
    pub close_brace_string_: *mut AstRawString,
    pub tilde_string_: *mut AstRawString,
    pub ascii_del_string_: *mut AstRawString,
    pub anonymous_string_: *mut AstRawString,
    pub arguments_string_: *mut AstRawString,
    pub as_string_: *mut AstRawString,
    pub assert_string_: *mut AstRawString,
    pub async_string_: *mut AstRawString,
    pub bigint_string_: *mut AstRawString,
    pub boolean_string_: *mut AstRawString,
    pub computed_string_: *mut AstRawString,
    pub constructor_string_: *mut AstRawString,
    pub default_string_: *mut AstRawString,
    pub defer_string_: *mut AstRawString,
    pub done_string_: *mut AstRawString,
    pub dot_brand_string_: *mut AstRawString,
    pub dot_catch_string_: *mut AstRawString,
    pub dot_default_string_: *mut AstRawString,
    pub dot_for_string_: *mut AstRawString,
    pub dot_generator_object_string_: *mut AstRawString,
    pub dot_home_object_string_: *mut AstRawString,
    pub dot_new_target_string_: *mut AstRawString,
    pub dot_repl_result_string_: *mut AstRawString,
    pub dot_result_string_: *mut AstRawString,
    pub dot_static_home_object_string_: *mut AstRawString,
    pub dot_switch_tag_string_: *mut AstRawString,
    pub dot_this_function_string_: *mut AstRawString,
    pub empty_string_: *mut AstRawString,
    pub eval_string_: *mut AstRawString,
    pub from_string_: *mut AstRawString,
    pub function_string_: *mut AstRawString,
    pub get_space_string_: *mut AstRawString,
    pub length_string_: *mut AstRawString,
    pub let_string_: *mut AstRawString,
    pub meta_string_: *mut AstRawString,
    pub native_string_: *mut AstRawString,
    pub next_string_: *mut AstRawString,
    pub number_string_: *mut AstRawString,
    pub object_string_: *mut AstRawString,
    pub private_constructor_string_: *mut AstRawString,
    pub proto_string_: *mut AstRawString,
    pub prototype_string_: *mut AstRawString,
    pub return_string_: *mut AstRawString,
    pub set_space_string_: *mut AstRawString,
    pub source_string_: *mut AstRawString,
    pub string_string_: *mut AstRawString,
    pub symbol_string_: *mut AstRawString,
    pub target_string_: *mut AstRawString,
    pub this_string_: *mut AstRawString,
    pub throw_string_: *mut AstRawString,
    pub undefined_string_: *mut AstRawString,
    pub value_string_: *mut AstRawString,
}

impl AstStringConstants {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AstRawStringMap::dtor(&raw mut (*this).string_table_);
        Zone::dtor(&raw mut (*this).zone_);
    }

    pub const kMaxOneCharStringValue: i32 = 0
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1;

    #[inline]
    pub unsafe fn anonymous_string(this: *const Self) -> *const AstRawString { (*this).anonymous_string_ }

    #[inline]
    pub unsafe fn arguments_string(this: *const Self) -> *const AstRawString { (*this).arguments_string_ }

    #[inline]
    pub unsafe fn as_string(this: *const Self) -> *const AstRawString { (*this).as_string_ }

    #[inline]
    pub unsafe fn bigint_string(this: *const Self) -> *const AstRawString { (*this).bigint_string_ }

    #[inline]
    pub unsafe fn boolean_string(this: *const Self) -> *const AstRawString { (*this).boolean_string_ }

    #[inline]
    pub unsafe fn computed_string(this: *const Self) -> *const AstRawString { (*this).computed_string_ }

    #[inline]
    pub unsafe fn constructor_string(this: *const Self) -> *const AstRawString { (*this).constructor_string_ }

    #[inline]
    pub unsafe fn default_string(this: *const Self) -> *const AstRawString { (*this).default_string_ }

    #[inline]
    pub unsafe fn defer_string(this: *const Self) -> *const AstRawString { (*this).defer_string_ }

    #[inline]
    pub unsafe fn done_string(this: *const Self) -> *const AstRawString { (*this).done_string_ }

    #[inline]
    pub unsafe fn dot_brand_string(this: *const Self) -> *const AstRawString { (*this).dot_brand_string_ }

    #[inline]
    pub unsafe fn dot_catch_string(this: *const Self) -> *const AstRawString { (*this).dot_catch_string_ }

    #[inline]
    pub unsafe fn dot_default_string(this: *const Self) -> *const AstRawString { (*this).dot_default_string_ }

    #[inline]
    pub unsafe fn dot_for_string(this: *const Self) -> *const AstRawString { (*this).dot_for_string_ }

    #[inline]
    pub unsafe fn dot_generator_object_string(this: *const Self) -> *const AstRawString {
        (*this).dot_generator_object_string_
    }

    #[inline]
    pub unsafe fn dot_home_object_string(this: *const Self) -> *const AstRawString { (*this).dot_home_object_string_ }

    #[inline]
    pub unsafe fn dot_new_target_string(this: *const Self) -> *const AstRawString { (*this).dot_new_target_string_ }

    #[inline]
    pub unsafe fn dot_repl_result_string(this: *const Self) -> *const AstRawString { (*this).dot_repl_result_string_ }

    #[inline]
    pub unsafe fn dot_result_string(this: *const Self) -> *const AstRawString { (*this).dot_result_string_ }

    #[inline]
    pub unsafe fn dot_static_home_object_string(this: *const Self) -> *const AstRawString {
        (*this).dot_static_home_object_string_
    }

    #[inline]
    pub unsafe fn dot_string(this: *const Self) -> *const AstRawString { (*this).dot_string_ }

    #[inline]
    pub unsafe fn dot_switch_tag_string(this: *const Self) -> *const AstRawString { (*this).dot_switch_tag_string_ }

    #[inline]
    pub unsafe fn dot_this_function_string(this: *const Self) -> *const AstRawString {
        (*this).dot_this_function_string_
    }

    #[inline]
    pub unsafe fn empty_string(this: *const Self) -> *const AstRawString { (*this).empty_string_ }

    #[inline]
    pub unsafe fn eval_string(this: *const Self) -> *const AstRawString { (*this).eval_string_ }

    #[inline]
    pub unsafe fn from_string(this: *const Self) -> *const AstRawString { (*this).from_string_ }

    #[inline]
    pub unsafe fn function_string(this: *const Self) -> *const AstRawString { (*this).function_string_ }

    #[inline]
    pub unsafe fn get_space_string(this: *const Self) -> *const AstRawString { (*this).get_space_string_ }

    #[inline]
    pub unsafe fn length_string(this: *const Self) -> *const AstRawString { (*this).length_string_ }

    #[inline]
    pub unsafe fn let_string(this: *const Self) -> *const AstRawString { (*this).let_string_ }

    #[inline]
    pub unsafe fn meta_string(this: *const Self) -> *const AstRawString { (*this).meta_string_ }

    #[inline]
    pub unsafe fn native_string(this: *const Self) -> *const AstRawString { (*this).native_string_ }

    #[inline]
    pub unsafe fn next_string(this: *const Self) -> *const AstRawString { (*this).next_string_ }

    #[inline]
    pub unsafe fn number_string(this: *const Self) -> *const AstRawString { (*this).number_string_ }

    #[inline]
    pub unsafe fn object_string(this: *const Self) -> *const AstRawString { (*this).object_string_ }

    #[inline]
    pub unsafe fn private_constructor_string(this: *const Self) -> *const AstRawString {
        (*this).private_constructor_string_
    }

    #[inline]
    pub unsafe fn proto_string(this: *const Self) -> *const AstRawString { (*this).proto_string_ }

    #[inline]
    pub unsafe fn prototype_string(this: *const Self) -> *const AstRawString { (*this).prototype_string_ }

    #[inline]
    pub unsafe fn return_string(this: *const Self) -> *const AstRawString { (*this).return_string_ }

    #[inline]
    pub unsafe fn set_space_string(this: *const Self) -> *const AstRawString { (*this).set_space_string_ }

    #[inline]
    pub unsafe fn source_string(this: *const Self) -> *const AstRawString { (*this).source_string_ }

    #[inline]
    pub unsafe fn string_string(this: *const Self) -> *const AstRawString { (*this).string_string_ }

    #[inline]
    pub unsafe fn symbol_string(this: *const Self) -> *const AstRawString { (*this).symbol_string_ }

    #[inline]
    pub unsafe fn target_string(this: *const Self) -> *const AstRawString { (*this).target_string_ }

    #[inline]
    pub unsafe fn this_string(this: *const Self) -> *const AstRawString { (*this).this_string_ }

    #[inline]
    pub unsafe fn throw_string(this: *const Self) -> *const AstRawString { (*this).throw_string_ }

    #[inline]
    pub unsafe fn undefined_string(this: *const Self) -> *const AstRawString { (*this).undefined_string_ }

    #[inline]
    pub unsafe fn value_string(this: *const Self) -> *const AstRawString { (*this).value_string_ }

    #[inline]
    pub unsafe fn string_table(this: *const Self) -> *const AstRawStringMap { &raw const (*this).string_table_ }

    #[inline]
    pub unsafe fn one_character_string(this: *const Self, c: i32) -> *const AstRawString {
        *(&raw const (*this).ascii_nul_string_).offset(c as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueFactory {
    // All strings are copied here.
    pub string_table_: AstRawStringMap,
    pub strings_: *mut AstRawString,
    pub strings_end_: *mut *mut AstRawString,
    // Holds constant string values which are shared across the isolate.
    pub string_constants_: *const AstStringConstants,
    pub empty_cons_string_: *mut AstConsString,
    pub ast_raw_string_zone_: *mut Zone,
    pub single_parse_zone_: *mut Zone,
    pub hash_seed_: HashSeed,
}

impl rt::Destroy for AstValueFactory {
    #[inline(always)]
    unsafe fn destroy(this: *mut AstValueFactory) { AstValueFactory::dtor(this) }
}

impl AstValueFactory {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstRawStringMap::dtor(&raw mut (*this).string_table_); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        string_constants: *const AstStringConstants,
        hash_seed: HashSeed,
    ) {
        Self::ctor_Zone_ptr(this, zone, zone, string_constants, hash_seed);
    }

    #[inline]
    pub unsafe fn ctor_Zone_ptr(
        this: *mut Self,
        ast_raw_string_zone: *mut Zone,
        single_parse_zone: *mut Zone,
        string_constants: *const AstStringConstants,
        hash_seed: HashSeed,
    ) {
        AstRawStringMap::ctor(
            &raw mut (*this).string_table_,
            AstStringConstants::string_table(string_constants),
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).strings_ = std::ptr::null_mut::<AstRawString>();
        (*this).strings_end_ = &raw mut (*this).strings_;
        (*this).string_constants_ = string_constants;
        (*this).empty_cons_string_ = std::ptr::null_mut::<AstConsString>();
        (*this).ast_raw_string_zone_ = ast_raw_string_zone;
        (*this).single_parse_zone_ = single_parse_zone;
        (*this).hash_seed_ = hash_seed;
        // Allocate the empty ConsString in the AstRawString Zone instead of the
        // single parse Zone like other ConsStrings, because unlike those it can be
        // reused across parses.
        (*this).empty_cons_string_ = Zone::New_AstConsString((*this).ast_raw_string_zone_);
    }

    #[inline]
    pub unsafe fn ast_raw_string_zone(this: *const Self) -> *mut Zone { (*this).ast_raw_string_zone_ }

    #[inline]
    pub unsafe fn single_parse_zone(this: *const Self) -> *mut Zone { (*this).single_parse_zone_ }

    #[inline]
    pub unsafe fn GetOneByteString_Vector_const_u8(this: *mut Self, literal: Vector_const_u8) -> *const AstRawString {
        Self::GetOneByteStringInternal(this, literal)
    }

    #[inline]
    pub unsafe fn GetOneByteString(this: *mut Self, string: *const i8) -> *const AstRawString {
        Self::GetOneByteString_Vector_const_u8(this, OneByteVector(string))
    }

    #[inline]
    pub unsafe fn GetTwoByteString(this: *mut Self, literal: Vector_const_u16) -> *const AstRawString {
        Self::GetTwoByteStringInternal(this, literal)
    }

    #[inline]
    pub unsafe fn arguments_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::arguments_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn as_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::as_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn computed_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::computed_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn constructor_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::constructor_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn default_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::default_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn defer_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::defer_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn dot_brand_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_brand_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn dot_catch_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_catch_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn dot_default_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_default_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn dot_for_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_for_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn dot_generator_object_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_generator_object_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn dot_home_object_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_home_object_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn dot_new_target_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_new_target_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn dot_repl_result_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_repl_result_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn dot_result_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_result_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn dot_static_home_object_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_static_home_object_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn dot_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn dot_switch_tag_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_switch_tag_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn dot_this_function_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::dot_this_function_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn empty_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::empty_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn eval_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::eval_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn from_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::from_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn get_space_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::get_space_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn let_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::let_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn meta_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::meta_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn native_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::native_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn private_constructor_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::private_constructor_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn proto_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::proto_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn prototype_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::prototype_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn set_space_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::set_space_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn source_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::source_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn target_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::target_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn this_string(this: *const Self) -> *const AstRawString {
        AstStringConstants::this_string((*this).string_constants_)
    }

    #[inline]
    pub unsafe fn empty_cons_string(this: *const Self) -> *mut AstConsString { (*this).empty_cons_string_ }

    #[inline]
    pub unsafe fn AddString(this: *mut Self, string: *mut AstRawString) -> *mut AstRawString {
        *(*this).strings_end_ = string;
        (*this).strings_end_ = AstRawString::next_location(string);
        string
    }

    #[inline]
    pub unsafe fn ResetStrings(this: *mut Self) {
        (*this).strings_ = std::ptr::null_mut::<AstRawString>();
        (*this).strings_end_ = &raw mut (*this).strings_;
    }
}
