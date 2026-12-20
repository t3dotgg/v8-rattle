// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-inl.h, src/objects/string.cc, src/objects/string.h

use crate::imports::{utf8_length_from_latin1, utf8_length_from_utf16, validate_ascii, validate_utf16};
use crate::include::cppgc::allocation::MakeGarbageCollected_ExternalStringResourceWrapper;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_internal::{kNullAddress, kUintptrAllBitsSet};
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_primitive::{
    String__ExternalOneByteStringResource, String__ExternalOneByteStringResource_vtable,
    String__ExternalStringResource, String__ExternalStringResourceBase, String__ExternalStringResourceBase_vtable,
    String__ExternalStringResource_vtable,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::nullopt_t::{nullopt, nullopt_t};
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::ctype::isprint;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::overload::{
    Overload_Lambda_Lambda_052c, Overload_Lambda_Lambda_0619, Overload_Lambda_Lambda_08a6, Overload_Lambda_Lambda_2a24,
    Overload_Lambda_Lambda_2ae9, Overload_Lambda_Lambda_3454, Overload_Lambda_Lambda_3b7c, Overload_Lambda_Lambda_3d9e,
    Overload_Lambda_Lambda_4747, Overload_Lambda_Lambda_6273, Overload_Lambda_Lambda_6b78, Overload_Lambda_Lambda_6d7b,
    Overload_Lambda_Lambda_73b3, Overload_Lambda_Lambda_79c0, Overload_Lambda_Lambda_9449, Overload_Lambda_Lambda_957e,
    Overload_Lambda_Lambda_984f, Overload_Lambda_Lambda_Lambda, Overload_Lambda_Lambda_e500,
};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::api::api::ContainsOnlyOneByteHelper;
use crate::src::base::atomic_utils::AsAtomic32;
use crate::src::base::bit_field::{BitField_bool_3_1, BitField_u32_4_28};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::MutexGuardIf;
use crate::src::base::small_vector::{SmallVector_Tagged_String__32, SmallVector_i32_32};
use crate::src::base::strong_alias::{ClearRecordedSlots, InvalidateExternalPointerSlots, InvalidateRecordedSlots};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::unique_array::{UniqueArray_u16, UniqueArray_u8};
use crate::src::base::vector::{Vector_const_i8, Vector_const_u16, Vector_const_u8};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, AllocationType, ReleaseStoreTag, allocation_type, kAcquireLoad, kCharSize,
    kObjectAlignment, kObjectAlignmentMask, kRelaxedStore, kReleaseStore, kShortSize, kThrowOnError, kUIntptrSize,
    string_transition_strategy,
};
use crate::src::common::message_template::message_template;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::base::flags::{Flags_Utf8EncodingFlag_i32, op_and_Flags_Utf8EncodingFlag_i32_ref_Utf8EncodingFlag};
use crate::src::copies::base::logging::{CmpLEImpl_i32_u32, CmpLEImpl_u32_u32, CmpLEImpl_u32_usize};
use crate::src::copies::base::macros::IsAligned_usize_i32;
use crate::src::copies::include::v8_internal::CppHeapPointerTagRange;
use crate::src::copies::lib::__atomic::atomic::__atomic_base_Hash_0;
use crate::src::copies::lib::__memory::allocator::allocator_Tagged_String_;
use crate::src::copies::lib::__memory::unique_ptr::{__Cr_unique_ptr_u16_array_96984, unique_ptr_u8_array};
use crate::src::copies::lib::__optional::optional::{
    __optional_storage_base_FlatContent, optional_DisallowSandboxAccess, optional_FlatContent, optional_MutexGuard,
    optional_Tagged_ConsString, optional_bool,
};
use crate::src::copies::lib::__utility::pair::{
    pair_Tagged_String__i32, pair_const_usize_const_u16_ptr, pair_const_usize_const_u8_ptr,
};
use crate::src::copies::lib::deque::deque_pair_Tagged_String__i32;
use crate::src::copies::lib::initializer_list::{initializer_list_Tagged_String_, initializer_list_pair_Tagged_String__i32};
use crate::src::copies::lib::stack::stack_pair_Tagged_String__i32;
use crate::src::copies::lib::unordered_map::{
    op_eq___hash_map_iterator_59a8_ref, op_eq___hash_map_iterator_85c1_ref, unordered_map_usize_const_u16_ptr,
    unordered_map_usize_const_u8_ptr,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_ConsString, DirectHandle_InternalizedString, DirectHandle_Number, DirectHandle_Object,
    DirectHandle_SeqOneByteString, DirectHandle_SeqString, DirectHandle_SeqTwoByteString, DirectHandle_String_,
    Handle_ConsString, Handle_FixedArray, Handle_Number, Handle_SeqOneByteString, Handle_SeqString,
    Handle_SeqTwoByteString, Handle_String_, direct_handle_InternalizedString,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Map, MaybeDirectHandle_String_};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::json::json_stringifier::{
    FastJsonStringifierResult, FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2745,
    FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2748,
    FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2751,
    FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2754,
    FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2757,
    FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2763,
    FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2764,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2745,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2748,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2751,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2754,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2757,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2763,
    FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2764, IsFastKey_Lambda_582, IsFastKey_Lambda_586,
    IsFastKey_Lambda_590,
};
use crate::src::numbers::conversions::{ALLOW_NON_DECIMAL_PREFIX, PositiveNumberToUint32, StringToDouble_Isolate_ptr};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::{
    Cast_75e0, Cast_ConsString_ConsString_Tagged, Cast_ConsString_String_, Cast_ConsString_String__DirectHandle,
    Cast_ConsString_String__Handle, Cast_ConsString_String__Tagged, Cast_ExternalOneByteString_String_,
    Cast_ExternalString_String__Tagged, Cast_ExternalTwoByteString_String_, Cast_SeqOneByteString_SeqString,
    Cast_SeqOneByteString_String_, Cast_SeqOneByteString_String__Tagged, Cast_SeqTwoByteString_SeqString,
    Cast_SeqTwoByteString_String_, Cast_SlicedString_String__Tagged, Cast_String__ConsString, Cast_String__Name,
    Cast_ThinString_String_, Cast_ThinString_String__Tagged, Cast_fa2f, Is_ExternalOneByteString,
    Is_InternalizedString, Is_InternalizedString_String_, Is_SeqOneByteString, Is_SeqOneByteString_String_, Is_String_,
    Is_ThinString, Is_ThinString_String_, TryCast_ExternalString_String__Tagged, UncheckedCast_ConsString_String_,
    UncheckedCast_ExternalOneByteString_String_, UncheckedCast_ExternalTwoByteString_String_,
    UncheckedCast_SeqOneByteString_37d0, UncheckedCast_SeqOneByteString_HeapObject_Tagged_HeapObject,
    UncheckedCast_SeqOneByteString_String_, UncheckedCast_SeqTwoByteString_HeapObject_Tagged_HeapObject,
    UncheckedCast_SeqTwoByteString_String_, UncheckedCast_SlicedString_String_, UncheckedCast_ThinString_String_,
};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::heap_object::{
    HeapObject, IsInternalizedString_Tagged_HeapObject, IsSeqOneByteString_Tagged_HeapObject,
    IsThinString_Tagged_HeapObject, op_eq_TaggedImpl_1_usize,
};
use crate::src::objects::instance_type::{
    EXTERNAL_ONE_BYTE_STRING_TYPE, EXTERNAL_TWO_BYTE_STRING_TYPE, InstanceType, IsConsString, IsDirectString,
    IsExternalString, IsExternalString_InstanceType, IsIndirectString, IsInternalizedString, IsOneByteString,
    IsSeqString, IsSharedString, IsSlicedString, IsThinString, IsTwoByteString, IsUncachedExternalString,
    SEQ_ONE_BYTE_STRING_TYPE, SEQ_TWO_BYTE_STRING_TYPE, SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE,
    SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE, SHARED_SEQ_ONE_BYTE_STRING_TYPE, SHARED_SEQ_TWO_BYTE_STRING_TYPE,
    kConsStringTag, kIsIndirectStringMask, kOneByteStringMapBit, kOneByteStringTag, kStringEncodingMask,
    kStringMapEncodingMask, kStringRepresentationMask, kTwoByteStringTag, kUncachedExternalStringMask,
    kUncachedExternalStringTag, kUniqueMapRangeOfStringType,
};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Name_Hash};
use crate::src::objects::objects::{
    ComparisonResult, IsNaN, Object, Relocatable, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode,
    comparison_result,
};
use crate::src::objects::oddball_predicates::IsNullOrUndefined;
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::string_comparator::{StringComparator, StringComparator_State};
use crate::src::objects::string_forwarding_table::StringForwardingTable;
use crate::src::objects::string_table::StringTableKey;
use crate::src::objects::tagged::{
    Tagged_ConsString, Tagged_ExternalOneByteString, Tagged_ExternalString, Tagged_ExternalTwoByteString,
    Tagged_FixedArray, Tagged_HeapObject, Tagged_InternalizedString, Tagged_Map, Tagged_Object,
    Tagged_SeqOneByteString, Tagged_SeqTwoByteString, Tagged_SlicedString, Tagged_String_, Tagged_ThinString,
    Tagged_ea67,
};
use crate::src::objects::tagged_field::{TaggedMember_InternalizedString, TaggedMember_Smi, TaggedMember_String_};
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitor_vtable, RootVisitor};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::cppheap_pointer_tag::kExternalStringResourceTag;
use crate::src::sandbox::external_pointer::ExternalPointerMember_1_1;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::strings::char_predicates::{
    IsIdentifierPart, IsIdentifierStart, IsLineTerminatorSequence_u16, IsLineTerminatorSequence_u8,
};
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::string_hasher::{IsOnly8Bit, StringHasher};
use crate::src::strings::string_search::{
    SearchString_u16_u16, SearchString_u16_u8, SearchString_u8_u16, SearchString_u8_u8,
};
use crate::src::strings::string_stream::StringStream;
use crate::src::strings::unicode::{Latin1, Utf16, Utf8, Utf8_EncodingResult};
use crate::src::utils::allocation::NewArray_i8;
use crate::src::utils::memcopy::{
    CopyChars_u16_u16, CopyChars_u16_u8, CopyChars_u8_u8, internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9,
};
use crate::src::utils::ostreams::{AsUC16, op_shl_AsUC16_ref};
use crate::src::utils::utils::{
    CompareCharsEqual_u16_i8, CompareCharsEqual_u16_u16, CompareCharsEqual_u16_u8, CompareCharsEqual_u8_i8,
    CompareCharsEqual_u8_u16, CompareCharsEqual_u8_u8, CompareChars_u16_u16, CompareChars_u16_u8, CompareChars_u8_u16,
    CompareChars_u8_u8, PrintF__IO_FILE_ptr, StringToIndex_StringCharacterStream_u32_0,
    StringToIndex_StringCharacterStream_usize_1,
};
use crate::third_party::highway::src::hwy::ops::generic_ops::Eq_Vec128_u8_16;
use crate::third_party::highway::src::hwy::ops::shared::Simd_u8_16_0;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    AllFalse_Simd_u8_16_0, LoadU_Simd_u8_16_0, Or_u8_16_Mask128_u8_16, Set_Simd_u8_16_0,
};
use std::mem::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringAccessGuardIfNeeded {
    pub mutex_guard: optional_MutexGuard,
}

impl rt::Destroy for SharedStringAccessGuardIfNeeded {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedStringAccessGuardIfNeeded) { SharedStringAccessGuardIfNeeded::dtor(this) }
}

impl SharedStringAccessGuardIfNeeded {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_MutexGuard::dtor(&raw mut (*this).mutex_guard); }

    // Creates no MutexGuard for the string access since it was
    // called from the main thread.
    #[inline]
    pub unsafe fn new_Isolate_ptr(isolate: *mut Isolate) -> Self { Self { mutex_guard: optional_MutexGuard::new() } }

    // Creates a MutexGuard for the string access if it was called
    // from a background thread.
    #[inline]
    pub unsafe fn ctor_LocalIsolate_ptr(this: *mut Self, local_isolate: *mut LocalIsolate) {
        (*this).mutex_guard = optional_MutexGuard::new();
        if Self::IsNeeded(local_isolate) {
            optional_MutexGuard::emplace_Mutex_ptr_0(
                &raw mut (*this).mutex_guard,
                &mut LocalIsolate::internalized_string_access(local_isolate),
            );
        }
    }

    // Slow version which gets the isolate from the String.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, str_: Tagged_String_) {
        (*this).mutex_guard = optional_MutexGuard::new();
        let isolate = Self::GetIsolateIfNeeded(str_);
        if !isolate.is_null() {
            optional_MutexGuard::emplace_Mutex_ptr_0(
                &raw mut (*this).mutex_guard,
                &mut Isolate::internalized_string_access(isolate),
            );
        }
    }

    #[inline]
    pub unsafe fn ctor_Tagged_String__LocalIsolate_ptr(
        this: *mut Self,
        str_: Tagged_String_,
        local_isolate: *mut LocalIsolate,
    ) {
        (*this).mutex_guard = optional_MutexGuard::new();
        if Self::IsNeeded_Tagged_String__LocalIsolate_ptr(str_, local_isolate) {
            optional_MutexGuard::emplace_Mutex_ptr_0(
                &raw mut (*this).mutex_guard,
                &mut LocalIsolate::internalized_string_access(local_isolate),
            );
        }
    }

    #[inline]
    pub unsafe fn NotNeeded(ret: *mut Self) { *ret = Self::new(); }

    #[inline]
    pub unsafe fn IsNeeded_Tagged_String__LocalIsolate_ptr(
        str_: Tagged_String_,
        local_isolate: *mut LocalIsolate,
    ) -> bool {
        Self::IsNeeded(local_isolate) && Self::IsNeeded_Tagged_String__bool(str_, false)
    }

    #[inline]
    pub unsafe fn IsNeeded_Tagged_String__bool(str_: Tagged_String_, check_local_heap: bool) -> bool {
        if check_local_heap {
            let current = LocalHeap::TryGetCurrent();
            if current.is_null() {
                return false;
            } else if LocalHeap::is_main_thread(current) {
                // Don't acquire the lock for the main thread.
                return false;
            }
        }
        if ReadOnlyHeap::Contains_Tagged_HeapObject(str_.base) {
            // Don't acquire lock for strings in ReadOnlySpace.
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn IsNeeded(local_isolate: *mut LocalIsolate) -> bool {
        // TODO(leszeks): Remove the nullptr check for local_isolate.
        !local_isolate.is_null() && !LocalHeap::is_main_thread(LocalIsolate::heap(local_isolate))
    }

    // Default constructor and move constructor required for the NotNeeded()
    // static constructor.
    #[inline]
    pub unsafe fn new() -> Self { Self { mutex_guard: optional_MutexGuard::new() } }

    // Returns the Isolate from the String if we need it for the lock.
    #[inline]
    pub unsafe fn GetIsolateIfNeeded(str_: Tagged_String_) -> *mut Isolate {
        if !Self::IsNeeded_Tagged_String__bool(str_, true) {
            return std::ptr::null_mut::<Isolate>();
        }
        let mut isolate = Isolate::Current();
        // For strings in the shared space we need the shared space isolate instead
        // of the current isolate.
        if HeapLayout::InWritableSharedSpace(str_.base) {
            isolate = Isolate::shared_space_isolate(isolate);
        }
        isolate
    }
}

impl String_ {
    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length_ }

    #[inline]
    pub unsafe fn length_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> u32 {
        AsAtomic32::Acquire_Load_const_u32(&raw const (*this).length_)
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) {
        AsAtomic32::Relaxed_Store_u32(&raw mut (*this).length_, value);
    }

    #[inline]
    pub unsafe fn set_length_ReleaseStoreTag(this: *mut Self, value: u32, p2: ReleaseStoreTag) {
        AsAtomic32::Release_Store_u32(&raw mut (*this).length_, value);
    }
}

impl StringShape {
    #[inline(always)]
    pub unsafe fn new_Tagged_String_(str_: Tagged_String_) -> Self {
        Self::new(HeapObject::map_AcquireLoadTag(&raw const (*str_.op_arrow()).base.base.base, kAcquireLoad))
    }

    #[inline(always)]
    pub unsafe fn new(map: Tagged_Map) -> Self { Self { map_: map } }

    #[inline]
    pub unsafe fn map_or_type(self) -> Tagged_Map { self.map_ }

    #[inline(always)]
    pub unsafe fn IsOneByte(self) -> bool { IsOneByteString(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn IsTwoByte(self) -> bool { IsTwoByteString(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn IsInternalized(self) -> bool { IsInternalizedString(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn IsCons(self) -> bool { IsConsString(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn IsThin(self) -> bool { IsThinString(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn IsSliced(self) -> bool { IsSlicedString(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn IsIndirect(self) -> bool { IsIndirectString(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn IsDirect(self) -> bool { IsDirectString(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn IsExternal(self) -> bool { IsExternalString(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn IsSequential(self) -> bool { IsSeqString(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn IsUncachedExternal(self) -> bool { IsUncachedExternalString(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn IsShared(self) -> bool { IsSharedString(self.map_or_type()) }
}

#[inline(never)]
pub unsafe fn TryReportUnreachable(string: Tagged_String_, map: Tagged_Map) -> bool {
    if *TryReportUnreachable_recursion.p() > 0 {
        // On a recursive failure, dispatch onto the empty string. This will
        // likely cause out-of-bounds reads or potentially some other failure, but
        // this is ok since we're already dying and it prevents stack overflow.
        return false;
    }
    *TryReportUnreachable_recursion.p() = (*TryReportUnreachable_recursion.p()).wrapping_add(1);
    Isolate::PushStackTraceAndDie(
        Isolate::Current(),
        c"invalid string dispatch".as_ptr(),
        HeapObject::ptr(&raw const (*string.op_arrow()).base.base.base) as *mut rt::c_void,
        HeapObject::ptr(map.op_arrow() as *const HeapObject) as *mut rt::c_void,
        std::ptr::null_mut::<rt::c_void>(),
        std::ptr::null_mut::<rt::c_void>(),
        std::ptr::null_mut::<rt::c_void>(),
        std::ptr::null_mut::<rt::c_void>(),
    )
}

rt::thread_local! { pub static TryReportUnreachable_recursion: i32; }

impl StringShape {
    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_Lambda(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut String__GetImpl_Lambda,
    ) -> i32 {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__GetImpl_Lambda::call_Tagged_SeqOneByteString(
                    dispatcher,
                    UncheckedCast_SeqOneByteString_String_(string),
                ) as i32;
            } else {
                return String__GetImpl_Lambda::call_Tagged_SeqTwoByteString(
                    dispatcher,
                    UncheckedCast_SeqTwoByteString_String_(string),
                ) as i32;
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__GetImpl_Lambda::call_Tagged_ExternalOneByteString(
                    dispatcher,
                    UncheckedCast_ExternalOneByteString_String_(string),
                ) as i32;
            } else {
                return String__GetImpl_Lambda::call_Tagged_ExternalTwoByteString(
                    dispatcher,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                ) as i32;
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return String__GetImpl_Lambda::call_Tagged_ConsString(dispatcher, UncheckedCast_ConsString_String_(string))
                as i32;
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return String__GetImpl_Lambda::call_Tagged_SlicedString(
                dispatcher,
                UncheckedCast_SlicedString_String_(string),
            ) as i32;
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return String__GetImpl_Lambda::call_Tagged_ThinString(dispatcher, UncheckedCast_ThinString_String_(string))
                as i32;
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return String__GetImpl_Lambda::call_Tagged_SeqOneByteString(
                dispatcher,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            ) as i32;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_5458(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_2a24,
    ) -> FastJsonStringifierResult {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2745::call(
                    dispatcher as *const FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2745,
                    UncheckedCast_SeqOneByteString_String_(string),
                );
            } else {
                return FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2748::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2751::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                );
            } else {
                return FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2754::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2763::call(
                dispatcher as *const FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2763,
                UncheckedCast_ConsString_String_(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2764::call(
                dispatcher as *const FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2764,
                UncheckedCast_SlicedString_String_(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2757::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_ThinString_String_(string),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2745::call(
                dispatcher as *const FastJsonStringifier_u8_SerializeJSPrimitiveWrapper_Lambda_2745,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_688b(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_6b78,
    ) -> FastJsonStringifierResult {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2745::call(
                    dispatcher as *const FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2745,
                    UncheckedCast_SeqOneByteString_String_(string),
                );
            } else {
                return FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2748::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2751::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                );
            } else {
                return FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2754::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2763::call(
                dispatcher as *const FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2763,
                UncheckedCast_ConsString_String_(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2764::call(
                dispatcher as *const FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2764,
                UncheckedCast_SlicedString_String_(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2757::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_ThinString_String_(string),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2745::call(
                dispatcher as *const FastJsonStringifier_u16_SerializeJSPrimitiveWrapper_Lambda_2745,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_Overload_Lambda_Lambda_Lambda(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_Lambda,
    ) -> bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return IsFastKey_Lambda_582::call(
                    dispatcher as *const IsFastKey_Lambda_582,
                    UncheckedCast_SeqOneByteString_String_(string),
                );
            } else {
                return IsFastKey_Lambda_590::call(
                    dispatcher as *const IsFastKey_Lambda_590,
                    Tagged_String_::new_SeqTwoByteString(UncheckedCast_SeqTwoByteString_String_(string)),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return IsFastKey_Lambda_586::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_ExternalOneByteString_String_(string),
                );
            } else {
                return IsFastKey_Lambda_590::call(
                    dispatcher as *const IsFastKey_Lambda_590,
                    Tagged_String_::new_ExternalTwoByteString(UncheckedCast_ExternalTwoByteString_String_(string)),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return IsFastKey_Lambda_590::call(
                dispatcher as *const IsFastKey_Lambda_590,
                Tagged_String_::new_ConsString(UncheckedCast_ConsString_String_(string)),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return IsFastKey_Lambda_590::call(
                dispatcher as *const IsFastKey_Lambda_590,
                Tagged_String_::new_SlicedString(UncheckedCast_SlicedString_String_(string)),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return IsFastKey_Lambda_590::call(
                dispatcher as *const IsFastKey_Lambda_590,
                Tagged_String_::new_ThinString(UncheckedCast_ThinString_String_(string)),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return IsFastKey_Lambda_582::call(
                dispatcher as *const IsFastKey_Lambda_582,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_2fc4(
        ret: *mut optional_FlatContent,
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_3d9e,
    ) {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                *ret = {
                    let mut t_1 = rt::room!(String__FlatContent);
                    String__TryGetFlatContentFromDirectString_Lambda_1026::call(
                        &raw mut t_1,
                        dispatcher as *const String__TryGetFlatContentFromDirectString_Lambda_1026,
                        UncheckedCast_SeqOneByteString_String_(string),
                    );
                    optional_FlatContent::new_FlatContent_0(&raw mut t_1)
                };
                return;
            } else {
                *ret = {
                    let mut t_2 = rt::room!(String__FlatContent);
                    String__TryGetFlatContentFromDirectString_Lambda_1030::call(
                        &raw mut t_2,
                        &raw const (*dispatcher).base_Lambda_,
                        UncheckedCast_SeqTwoByteString_String_(string),
                    );
                    optional_FlatContent::new_FlatContent_0(&raw mut t_2)
                };
                return;
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                *ret = {
                    let mut t_3 = rt::room!(String__FlatContent);
                    String__TryGetFlatContentFromDirectString_Lambda_1034::call(
                        &raw mut t_3,
                        &raw const (*dispatcher).base_Lambda__,
                        UncheckedCast_ExternalOneByteString_String_(string),
                    );
                    optional_FlatContent::new_FlatContent_0(&raw mut t_3)
                };
                return;
            } else {
                *ret = {
                    let mut t_4 = rt::room!(String__FlatContent);
                    String__TryGetFlatContentFromDirectString_Lambda_1037::call(
                        &raw mut t_4,
                        &raw const (*dispatcher).base_Lambda___,
                        UncheckedCast_ExternalTwoByteString_String_(string),
                    );
                    optional_FlatContent::new_FlatContent_0(&raw mut t_4)
                };
                return;
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            *ret = optional_FlatContent::new(String__TryGetFlatContentFromDirectString_Lambda_1040::call(
                dispatcher as *const String__TryGetFlatContentFromDirectString_Lambda_1040,
                Tagged_String_::new_ConsString(UncheckedCast_ConsString_String_(string)),
            ));
            return;
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            *ret = optional_FlatContent::new(String__TryGetFlatContentFromDirectString_Lambda_1040::call(
                dispatcher as *const String__TryGetFlatContentFromDirectString_Lambda_1040,
                Tagged_String_::new_SlicedString(UncheckedCast_SlicedString_String_(string)),
            ));
            return;
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            *ret = optional_FlatContent::new(String__TryGetFlatContentFromDirectString_Lambda_1040::call(
                dispatcher as *const String__TryGetFlatContentFromDirectString_Lambda_1040,
                Tagged_String_::new_ThinString(UncheckedCast_ThinString_String_(string)),
            ));
            return;
        }
        if !TryReportUnreachable(string, (*this).map_) {
            *ret = {
                let mut t_5 = rt::room!(String__FlatContent);
                String__TryGetFlatContentFromDirectString_Lambda_1026::call(
                    &raw mut t_5,
                    dispatcher as *const String__TryGetFlatContentFromDirectString_Lambda_1026,
                    UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
                );
                optional_FlatContent::new_FlatContent_0(&raw mut t_5)
            };
            return;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_2125(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_3b7c,
    ) -> optional_Tagged_ConsString {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_Tagged_ConsString::new_Tagged_ConsString_0(
                    String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1225::call(
                        dispatcher as *const String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1225,
                        UncheckedCast_SeqOneByteString_String_(string),
                    ),
                );
            } else {
                return optional_Tagged_ConsString::new_Tagged_ConsString_0(
                    String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1231::call(
                        &raw const (*dispatcher).base_Lambda_,
                        UncheckedCast_SeqTwoByteString_String_(string),
                    ),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_Tagged_ConsString::new_Tagged_ConsString_0(
                    String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1237::call(
                        &raw const (*dispatcher).base_Lambda__,
                        UncheckedCast_ExternalOneByteString_String_(string),
                    ),
                );
            } else {
                return optional_Tagged_ConsString::new_Tagged_ConsString_0(
                    String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1242::call(
                        &raw const (*dispatcher).base_Lambda___,
                        UncheckedCast_ExternalTwoByteString_String_(string),
                    ),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return optional_Tagged_ConsString::new_Tagged_ConsString_0(
                String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1256::call(
                    dispatcher as *const String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1256,
                    UncheckedCast_ConsString_String_(string),
                ),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return optional_Tagged_ConsString::new(String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1247::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_SlicedString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return optional_Tagged_ConsString::new(String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1252::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_ThinString_String_(string),
            ));
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return optional_Tagged_ConsString::new_Tagged_ConsString_0(
                String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1225::call(
                    dispatcher as *const String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1225,
                    UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
                ),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_7d38(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_08a6,
    ) -> optional_Tagged_ConsString {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_Tagged_ConsString::new_Tagged_ConsString_0(
                    String__VisitFlat_StringCharacterStream_Lambda_1225::call(
                        dispatcher as *const String__VisitFlat_StringCharacterStream_Lambda_1225,
                        UncheckedCast_SeqOneByteString_String_(string),
                    ),
                );
            } else {
                return optional_Tagged_ConsString::new_Tagged_ConsString_0(
                    String__VisitFlat_StringCharacterStream_Lambda_1231::call(
                        &raw const (*dispatcher).base_Lambda_,
                        UncheckedCast_SeqTwoByteString_String_(string),
                    ),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_Tagged_ConsString::new_Tagged_ConsString_0(
                    String__VisitFlat_StringCharacterStream_Lambda_1237::call(
                        &raw const (*dispatcher).base_Lambda__,
                        UncheckedCast_ExternalOneByteString_String_(string),
                    ),
                );
            } else {
                return optional_Tagged_ConsString::new_Tagged_ConsString_0(
                    String__VisitFlat_StringCharacterStream_Lambda_1242::call(
                        &raw const (*dispatcher).base_Lambda___,
                        UncheckedCast_ExternalTwoByteString_String_(string),
                    ),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return optional_Tagged_ConsString::new_Tagged_ConsString_0(
                String__VisitFlat_StringCharacterStream_Lambda_1256::call(
                    dispatcher as *const String__VisitFlat_StringCharacterStream_Lambda_1256,
                    UncheckedCast_ConsString_String_(string),
                ),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return optional_Tagged_ConsString::new(String__VisitFlat_StringCharacterStream_Lambda_1247::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_SlicedString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return optional_Tagged_ConsString::new(String__VisitFlat_StringCharacterStream_Lambda_1252::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_ThinString_String_(string),
            ));
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return optional_Tagged_ConsString::new_Tagged_ConsString_0(
                String__VisitFlat_StringCharacterStream_Lambda_1225::call(
                    dispatcher as *const String__VisitFlat_StringCharacterStream_Lambda_1225,
                    UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
                ),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_bec9(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_e500,
    ) -> optional_Tagged_ConsString {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_Tagged_ConsString::new_Tagged_ConsString_0(String__VisitFlat_State_Lambda_1225::call(
                    dispatcher as *const String__VisitFlat_State_Lambda_1225,
                    UncheckedCast_SeqOneByteString_String_(string),
                ));
            } else {
                return optional_Tagged_ConsString::new_Tagged_ConsString_0(String__VisitFlat_State_Lambda_1231::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_Tagged_ConsString::new_Tagged_ConsString_0(String__VisitFlat_State_Lambda_1237::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                ));
            } else {
                return optional_Tagged_ConsString::new_Tagged_ConsString_0(String__VisitFlat_State_Lambda_1242::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return optional_Tagged_ConsString::new_Tagged_ConsString_0(String__VisitFlat_State_Lambda_1256::call(
                dispatcher as *const String__VisitFlat_State_Lambda_1256,
                UncheckedCast_ConsString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return optional_Tagged_ConsString::new(String__VisitFlat_State_Lambda_1247::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_SlicedString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return optional_Tagged_ConsString::new(String__VisitFlat_State_Lambda_1252::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_ThinString_String_(string),
            ));
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return optional_Tagged_ConsString::new_Tagged_ConsString_0(String__VisitFlat_State_Lambda_1225::call(
                dispatcher as *const String__VisitFlat_State_Lambda_1225,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            ));
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_d0e8(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_052c,
    ) -> optional_bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_2_u16_Lambda_771::call(
                    dispatcher as *const String__IsEqualToImpl_2_u16_Lambda_771,
                    UncheckedCast_SeqOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_2_u16_Lambda_775::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_2_u16_Lambda_779::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_2_u16_Lambda_782::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return optional_bool::new_bool_0(String__IsEqualToImpl_2_u16_Lambda_790::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_ConsString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_2_u16_Lambda_785::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_SlicedString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_2_u16_Lambda_798::call(
                &raw const (*dispatcher).base_Lambda______,
                UncheckedCast_ThinString_String_(string),
            ));
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return optional_bool::new_bool_0(String__IsEqualToImpl_2_u16_Lambda_771::call(
                dispatcher as *const String__IsEqualToImpl_2_u16_Lambda_771,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            ));
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_5a8f(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_79c0,
    ) -> optional_bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_1_i8_Lambda_771::call(
                    dispatcher as *const String__IsEqualToImpl_1_i8_Lambda_771,
                    UncheckedCast_SeqOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_1_i8_Lambda_775::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_1_i8_Lambda_779::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_1_i8_Lambda_782::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return optional_bool::new_bool_0(String__IsEqualToImpl_1_i8_Lambda_790::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_ConsString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_1_i8_Lambda_785::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_SlicedString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_1_i8_Lambda_798::call(
                &raw const (*dispatcher).base_Lambda______,
                UncheckedCast_ThinString_String_(string),
            ));
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return optional_bool::new_bool_0(String__IsEqualToImpl_1_i8_Lambda_771::call(
                dispatcher as *const String__IsEqualToImpl_1_i8_Lambda_771,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            ));
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_ca20(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_73b3,
    ) -> optional_bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_0_u16_Lambda_771::call(
                    dispatcher as *const String__IsEqualToImpl_0_u16_Lambda_771,
                    UncheckedCast_SeqOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_0_u16_Lambda_775::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_0_u16_Lambda_779::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_0_u16_Lambda_782::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return optional_bool::new_bool_0(String__IsEqualToImpl_0_u16_Lambda_790::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_ConsString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_0_u16_Lambda_785::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_SlicedString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_0_u16_Lambda_798::call(
                &raw const (*dispatcher).base_Lambda______,
                UncheckedCast_ThinString_String_(string),
            ));
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return optional_bool::new_bool_0(String__IsEqualToImpl_0_u16_Lambda_771::call(
                dispatcher as *const String__IsEqualToImpl_0_u16_Lambda_771,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            ));
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_f38c(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_957e,
    ) -> optional_bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_0_i8_Lambda_771::call(
                    dispatcher as *const String__IsEqualToImpl_0_i8_Lambda_771,
                    UncheckedCast_SeqOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_0_i8_Lambda_775::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_0_i8_Lambda_779::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_0_i8_Lambda_782::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return optional_bool::new_bool_0(String__IsEqualToImpl_0_i8_Lambda_790::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_ConsString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_0_i8_Lambda_785::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_SlicedString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_0_i8_Lambda_798::call(
                &raw const (*dispatcher).base_Lambda______,
                UncheckedCast_ThinString_String_(string),
            ));
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return optional_bool::new_bool_0(String__IsEqualToImpl_0_i8_Lambda_771::call(
                dispatcher as *const String__IsEqualToImpl_0_i8_Lambda_771,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            ));
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_1060(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_3454,
    ) -> optional_bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_2_u8_Lambda_771::call(
                    dispatcher as *const String__IsEqualToImpl_2_u8_Lambda_771,
                    UncheckedCast_SeqOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_2_u8_Lambda_775::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_2_u8_Lambda_779::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_2_u8_Lambda_782::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return optional_bool::new_bool_0(String__IsEqualToImpl_2_u8_Lambda_790::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_ConsString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_2_u8_Lambda_785::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_SlicedString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_2_u8_Lambda_798::call(
                &raw const (*dispatcher).base_Lambda______,
                UncheckedCast_ThinString_String_(string),
            ));
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return optional_bool::new_bool_0(String__IsEqualToImpl_2_u8_Lambda_771::call(
                dispatcher as *const String__IsEqualToImpl_2_u8_Lambda_771,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            ));
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_9598(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_0619,
    ) -> optional_bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_2_i8_Lambda_771::call(
                    dispatcher as *const String__IsEqualToImpl_2_i8_Lambda_771,
                    UncheckedCast_SeqOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_2_i8_Lambda_775::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_2_i8_Lambda_779::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_2_i8_Lambda_782::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return optional_bool::new_bool_0(String__IsEqualToImpl_2_i8_Lambda_790::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_ConsString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_2_i8_Lambda_785::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_SlicedString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_2_i8_Lambda_798::call(
                &raw const (*dispatcher).base_Lambda______,
                UncheckedCast_ThinString_String_(string),
            ));
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return optional_bool::new_bool_0(String__IsEqualToImpl_2_i8_Lambda_771::call(
                dispatcher as *const String__IsEqualToImpl_2_i8_Lambda_771,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            ));
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_1849(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_6d7b,
    ) -> optional_bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_0_u8_Lambda_771::call(
                    dispatcher as *const String__IsEqualToImpl_0_u8_Lambda_771,
                    UncheckedCast_SeqOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_0_u8_Lambda_775::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_bool::new_bool_0(String__IsEqualToImpl_0_u8_Lambda_779::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                ));
            } else {
                return optional_bool::new_bool_0(String__IsEqualToImpl_0_u8_Lambda_782::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                ));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return optional_bool::new_bool_0(String__IsEqualToImpl_0_u8_Lambda_790::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_ConsString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_0_u8_Lambda_785::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_SlicedString_String_(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return optional_bool::new_nullopt_t(String__IsEqualToImpl_0_u8_Lambda_798::call(
                &raw const (*dispatcher).base_Lambda______,
                UncheckedCast_ThinString_String_(string),
            ));
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return optional_bool::new_bool_0(String__IsEqualToImpl_0_u8_Lambda_771::call(
                dispatcher as *const String__IsEqualToImpl_0_u8_Lambda_771,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            ));
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_7ca6(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_984f,
    ) -> *const u8 {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__AddressOfCharacterAt_Lambda_2453::call(
                    dispatcher as *const String__AddressOfCharacterAt_Lambda_2453,
                    UncheckedCast_SeqOneByteString_String_(string),
                );
            } else {
                return String__AddressOfCharacterAt_Lambda_2457::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__AddressOfCharacterAt_Lambda_2461::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                );
            } else {
                return String__AddressOfCharacterAt_Lambda_2465::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return String__AddressOfCharacterAt_Lambda_2469::call(
                dispatcher as *const String__AddressOfCharacterAt_Lambda_2469,
                Tagged_String_::new_ConsString(UncheckedCast_ConsString_String_(string)),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return String__AddressOfCharacterAt_Lambda_2469::call(
                dispatcher as *const String__AddressOfCharacterAt_Lambda_2469,
                Tagged_String_::new_SlicedString(UncheckedCast_SlicedString_String_(string)),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return String__AddressOfCharacterAt_Lambda_2469::call(
                dispatcher as *const String__AddressOfCharacterAt_Lambda_2469,
                Tagged_String_::new_ThinString(UncheckedCast_ThinString_String_(string)),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return String__AddressOfCharacterAt_Lambda_2453::call(
                dispatcher as *const String__AddressOfCharacterAt_Lambda_2453,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_f852(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_2ae9,
    ) -> bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__WriteToFlat_u8_Lambda_821::call(
                    dispatcher as *const String__WriteToFlat_u8_Lambda_821,
                    UncheckedCast_SeqOneByteString_String_(string),
                );
            } else {
                return String__WriteToFlat_u8_Lambda_828::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__WriteToFlat_u8_Lambda_835::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                );
            } else {
                return String__WriteToFlat_u8_Lambda_841::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return String__WriteToFlat_u8_Lambda_847::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_ConsString_String_(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return String__WriteToFlat_u8_Lambda_910::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_SlicedString_String_(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return String__WriteToFlat_u8_Lambda_917::call(
                &raw const (*dispatcher).base_Lambda______,
                UncheckedCast_ThinString_String_(string),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return String__WriteToFlat_u8_Lambda_821::call(
                dispatcher as *const String__WriteToFlat_u8_Lambda_821,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_5487(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_9449,
    ) -> bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__WriteToFlat_u16_Lambda_821::call(
                    dispatcher as *const String__WriteToFlat_u16_Lambda_821,
                    UncheckedCast_SeqOneByteString_String_(string),
                );
            } else {
                return String__WriteToFlat_u16_Lambda_828::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__WriteToFlat_u16_Lambda_835::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                );
            } else {
                return String__WriteToFlat_u16_Lambda_841::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return String__WriteToFlat_u16_Lambda_847::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_ConsString_String_(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return String__WriteToFlat_u16_Lambda_910::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_SlicedString_String_(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return String__WriteToFlat_u16_Lambda_917::call(
                &raw const (*dispatcher).base_Lambda______,
                UncheckedCast_ThinString_String_(string),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return String__WriteToFlat_u16_Lambda_821::call(
                dispatcher as *const String__WriteToFlat_u16_Lambda_821,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_7876(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_6273,
    ) -> *mut u8 {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return WriteNonConsToFlat2_u8_Lambda_940::call(
                    dispatcher as *const WriteNonConsToFlat2_u8_Lambda_940,
                    UncheckedCast_SeqOneByteString_String_(string),
                );
            } else {
                return WriteNonConsToFlat2_u8_Lambda_944::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return WriteNonConsToFlat2_u8_Lambda_948::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                );
            } else {
                return WriteNonConsToFlat2_u8_Lambda_952::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return WriteNonConsToFlat2_u8_Lambda_967::call(
                dispatcher as *const WriteNonConsToFlat2_u8_Lambda_967,
                UncheckedCast_ConsString_String_(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return WriteNonConsToFlat2_u8_Lambda_956::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_SlicedString_String_(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return WriteNonConsToFlat2_u8_Lambda_962::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_ThinString_String_(string),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return WriteNonConsToFlat2_u8_Lambda_940::call(
                dispatcher as *const WriteNonConsToFlat2_u8_Lambda_940,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_050a(
        this: *const Self,
        string: Tagged_String_,
        dispatcher: *mut Overload_Lambda_Lambda_4747,
    ) -> *mut u16 {
        // Figure out a common return type from the possible dispatcher overloads.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return WriteNonConsToFlat2_u16_Lambda_940::call(
                    dispatcher as *const WriteNonConsToFlat2_u16_Lambda_940,
                    UncheckedCast_SeqOneByteString_String_(string),
                );
            } else {
                return WriteNonConsToFlat2_u16_Lambda_944::call(
                    &raw const (*dispatcher).base_Lambda_,
                    UncheckedCast_SeqTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return WriteNonConsToFlat2_u16_Lambda_948::call(
                    &raw const (*dispatcher).base_Lambda__,
                    UncheckedCast_ExternalOneByteString_String_(string),
                );
            } else {
                return WriteNonConsToFlat2_u16_Lambda_952::call(
                    &raw const (*dispatcher).base_Lambda___,
                    UncheckedCast_ExternalTwoByteString_String_(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return WriteNonConsToFlat2_u16_Lambda_967::call(
                dispatcher as *const WriteNonConsToFlat2_u16_Lambda_967,
                UncheckedCast_ConsString_String_(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return WriteNonConsToFlat2_u16_Lambda_956::call(
                &raw const (*dispatcher).base_Lambda____,
                UncheckedCast_SlicedString_String_(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return WriteNonConsToFlat2_u16_Lambda_962::call(
                &raw const (*dispatcher).base_Lambda_____,
                UncheckedCast_ThinString_String_(string),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return WriteNonConsToFlat2_u16_Lambda_940::call(
                dispatcher as *const WriteNonConsToFlat2_u16_Lambda_940,
                UncheckedCast_SeqOneByteString_37d0(GetReadOnlyRoots().empty_string()),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn IsSequentialOneByte(self) -> bool {
        IsSeqString(self.map_or_type()) && IsOneByteString(self.map_or_type())
    }

    #[inline(always)]
    pub unsafe fn IsSequentialTwoByte(self) -> bool {
        IsSeqString(self.map_or_type()) && IsTwoByteString(self.map_or_type())
    }

    #[inline(always)]
    pub unsafe fn IsExternalOneByte(self) -> bool {
        IsExternalString(self.map_or_type()) && IsOneByteString(self.map_or_type())
    }

    #[inline(always)]
    pub unsafe fn IsExternalTwoByte(self) -> bool {
        IsExternalString(self.map_or_type()) && IsTwoByteString(self.map_or_type())
    }
}

impl String_ {
    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_Lambda(this: *const Self, dispatcher: *mut String__GetImpl_Lambda) -> i32 {
        StringShape::DispatchToSpecificType_Lambda(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_e6ea(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_2a24,
    ) -> FastJsonStringifierResult {
        StringShape::DispatchToSpecificType_5458(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_188d(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_6b78,
    ) -> FastJsonStringifierResult {
        StringShape::DispatchToSpecificType_688b(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_Overload_Lambda_Lambda_Lambda(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_Lambda,
    ) -> bool {
        StringShape::DispatchToSpecificType_Overload_Lambda_Lambda_Lambda(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_466c(
        ret: *mut optional_FlatContent,
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_3d9e,
    ) {
        StringShape::DispatchToSpecificType_2fc4(
            ret,
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        );
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_74a5(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_3b7c,
    ) -> optional_Tagged_ConsString {
        StringShape::DispatchToSpecificType_2125(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_27c0(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_08a6,
    ) -> optional_Tagged_ConsString {
        StringShape::DispatchToSpecificType_7d38(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_4930(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_e500,
    ) -> optional_Tagged_ConsString {
        StringShape::DispatchToSpecificType_bec9(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_bbdd(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_052c,
    ) -> optional_bool {
        StringShape::DispatchToSpecificType_d0e8(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_8224(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_79c0,
    ) -> optional_bool {
        StringShape::DispatchToSpecificType_5a8f(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_82f6(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_73b3,
    ) -> optional_bool {
        StringShape::DispatchToSpecificType_ca20(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_2bce(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_957e,
    ) -> optional_bool {
        StringShape::DispatchToSpecificType_f38c(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_43e2(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_3454,
    ) -> optional_bool {
        StringShape::DispatchToSpecificType_1060(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_b9f1(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_0619,
    ) -> optional_bool {
        StringShape::DispatchToSpecificType_9598(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_3832(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_6d7b,
    ) -> optional_bool {
        StringShape::DispatchToSpecificType_1849(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_5bc0(this: *const Self, dispatcher: *mut Overload_Lambda_Lambda_2ae9) -> bool {
        StringShape::DispatchToSpecificType_f852(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_a650(this: *const Self, dispatcher: *mut Overload_Lambda_Lambda_9449) -> bool {
        StringShape::DispatchToSpecificType_5487(
            &StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            Tagged_String_::new_String__ptr(this),
            dispatcher,
        )
    }

    #[inline]
    pub unsafe fn IsOneByteRepresentation(this: *const Self) -> bool {
        IsOneByteString(HeapObject::map(&raw const (*this).base.base.base))
    }

    #[inline]
    pub unsafe fn IsTwoByteRepresentation(this: *const Self) -> bool {
        IsTwoByteString(HeapObject::map(&raw const (*this).base.base.base))
    }

    // static
    #[inline]
    pub unsafe fn IsOneByteRepresentationUnderneath(mut string: Tagged_String_) -> bool {
        loop {
            let type_ =
                Map::instance_type(HeapObject::map(&raw const (*string.op_arrow()).base.base.base).op_arrow()) as u32;
            match type_ & (kIsIndirectStringMask | kStringEncodingMask) {
                kOneByteStringTag => return true,
                kTwoByteStringTag => return false,
                _ => {
                    string = Self::GetUnderlying(string.op_arrow());
                }
            }
        }
    }
}

impl FlatStringReader {
    #[inline]
    pub unsafe fn Get(this: *const Self, index: u32) -> u32 {
        if (*this).is_one_byte_ { Self::Get_u8(this, index) as u32 } else { Self::Get_u16(this, index) as u32 }
    }

    #[inline]
    pub unsafe fn Get_u8(this: *const Self, index: u32) -> u8 {
        if size_of::<u8>() == 1 {
            *((*this).start_ as *const u8).offset(index as isize)
        } else {
            *((*this).start_ as *const u16).offset(index as isize) as u8
        }
    }

    #[inline]
    pub unsafe fn Get_u16(this: *const Self, index: u32) -> u16 {
        if size_of::<u16>() == 1 {
            *((*this).start_ as *const u8).offset(index as isize) as u16
        } else {
            *((*this).start_ as *const u16).offset(index as isize)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteStringKey {
    pub base: StringTableKey,
    pub chars_: Vector_const_u8,
    pub one_byte_content_: optional_bool,
    pub internalized_string_: DirectHandle_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteStringKey_vtable {
    pub destroy: unsafe fn(*mut OneByteStringKey),
    pub delete: unsafe fn(*mut OneByteStringKey),
    pub IsThinString: unsafe fn(*mut OneByteStringKey) -> bool,
    pub UnwrapThinString: unsafe fn(*mut OneByteStringKey) -> Tagged_InternalizedString,
}

pub static OneByteStringKey_VTABLE: rt::Const<(rt::VTable<OneByteStringKey_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OneByteStringKey_vtable {
        destroy: OneByteStringKey::dtor,
        delete: |p0| unsafe {
            OneByteStringKey::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsThinString: |p0| unsafe { StringTableKey::IsThinString(p0 as *mut StringTableKey) },
        UnwrapThinString: |p0| unsafe { StringTableKey::UnwrapThinString(p0 as *mut StringTableKey) },
    },
},));

impl OneByteStringKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringTableKey::dtor(this as *mut StringTableKey); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TwoByteStringKey {
    pub base: StringTableKey,
    pub chars_: Vector_const_u16,
    pub one_byte_content_: optional_bool,
    pub internalized_string_: DirectHandle_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TwoByteStringKey_vtable {
    pub destroy: unsafe fn(*mut TwoByteStringKey),
    pub delete: unsafe fn(*mut TwoByteStringKey),
    pub IsThinString: unsafe fn(*mut TwoByteStringKey) -> bool,
    pub UnwrapThinString: unsafe fn(*mut TwoByteStringKey) -> Tagged_InternalizedString,
}

pub static TwoByteStringKey_VTABLE: rt::Const<(rt::VTable<TwoByteStringKey_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TwoByteStringKey_vtable {
        destroy: TwoByteStringKey::dtor,
        delete: |p0| unsafe {
            TwoByteStringKey::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsThinString: |p0| unsafe { StringTableKey::IsThinString(p0 as *mut StringTableKey) },
        UnwrapThinString: |p0| unsafe { StringTableKey::UnwrapThinString(p0 as *mut StringTableKey) },
    },
},));

impl TwoByteStringKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringTableKey::dtor(this as *mut StringTableKey); }
}

impl OneByteStringKey {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, chars: Vector_const_u8, seed: HashSeed) {
        *(this as *mut StringTableKey) = StringTableKey::new(0, chars.length() as u32);
        (*this).base.vptr = &raw const OneByteStringKey_VTABLE.0.0.slots as *const rt::Table;
        (*this).chars_ = chars;
        (*this).one_byte_content_ = optional_bool::new();
        (*this).internalized_string_ = DirectHandle_InternalizedString::new();
        let raw_hash_field = StringHasher::HashSequentialString_u8(
            chars.begin(),
            chars.length() as u32,
            seed,
            &raw mut (*this).one_byte_content_,
        );
        StringTableKey::set_raw_hash_field(this as *mut StringTableKey, raw_hash_field);
    }
}

impl TwoByteStringKey {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, chars: Vector_const_u16, seed: HashSeed) {
        *(this as *mut StringTableKey) = StringTableKey::new(0, chars.length() as u32);
        (*this).base.vptr = &raw const TwoByteStringKey_VTABLE.0.0.slots as *const rt::Table;
        (*this).chars_ = chars;
        (*this).one_byte_content_ = optional_bool::new();
        (*this).internalized_string_ = DirectHandle_InternalizedString::new();
        let raw_hash_field = StringHasher::HashSequentialString_u16(
            chars.begin(),
            chars.length() as u32,
            seed,
            &raw mut (*this).one_byte_content_,
        );
        StringTableKey::set_raw_hash_field(this as *mut StringTableKey, raw_hash_field);
    }
}

impl OneByteStringKey {
    #[inline]
    pub unsafe fn new(raw_hash_field: i32, chars: Vector_const_u8, convert: bool) -> Self {
        let mut this = Self {
            base: StringTableKey::new(raw_hash_field as u32, chars.length() as u32),
            chars_: chars,
            one_byte_content_: optional_bool::new_bool_0(size_of::<u8>() == 1 || convert),
            internalized_string_: DirectHandle_InternalizedString::new(),
        };
        this.base.vptr = &raw const OneByteStringKey_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl TwoByteStringKey {
    #[inline]
    pub unsafe fn new(raw_hash_field: i32, chars: Vector_const_u16, convert: bool) -> Self {
        let mut this = Self {
            base: StringTableKey::new(raw_hash_field as u32, chars.length() as u32),
            chars_: chars,
            one_byte_content_: optional_bool::new_bool_0(size_of::<u16>() == 1 || convert),
            internalized_string_: DirectHandle_InternalizedString::new(),
        };
        this.base.vptr = &raw const TwoByteStringKey_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl OneByteStringKey {
    #[inline]
    pub unsafe fn IsMatch_Isolate(this: *mut Self, isolate: *mut Isolate, s: Tagged_String_) -> bool {
        String_::IsEqualTo_2_u8(s.op_arrow(), (*this).chars_, isolate)
    }

    #[inline]
    pub unsafe fn IsMatch_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate, s: Tagged_String_) -> bool {
        String_::IsEqualTo_2_u8_LocalIsolate_ptr(s.op_arrow(), (*this).chars_, isolate)
    }
}

impl TwoByteStringKey {
    #[inline]
    pub unsafe fn IsMatch_Isolate(this: *mut Self, isolate: *mut Isolate, s: Tagged_String_) -> bool {
        String_::IsEqualTo_2_u16(s.op_arrow(), (*this).chars_, isolate)
    }

    #[inline]
    pub unsafe fn IsMatch_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate, s: Tagged_String_) -> bool {
        String_::IsEqualTo_2_u16_LocalIsolate_ptr(s.op_arrow(), (*this).chars_, isolate)
    }
}

impl OneByteStringKey {
    #[inline]
    pub unsafe fn PrepareForInsertion_Isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).internalized_string_ =
            DirectHandle_InternalizedString::new_InternalizedString(FactoryBase_Factory::NewOneByteInternalizedString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                Vector_const_u8::cast_const_u8((*this).chars_),
                StringTableKey::raw_hash_field(this as *const StringTableKey),
            ));
    }

    #[inline]
    pub unsafe fn PrepareForInsertion_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) {
        (*this).internalized_string_ = DirectHandle_InternalizedString::new_InternalizedString(
            FactoryBase_LocalFactory::NewOneByteInternalizedString(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                Vector_const_u8::cast_const_u8((*this).chars_),
                StringTableKey::raw_hash_field(this as *const StringTableKey),
            ),
        );
    }
}

impl TwoByteStringKey {
    #[inline]
    pub unsafe fn PrepareForInsertion_Isolate(this: *mut Self, isolate: *mut Isolate) {
        let is_one_byte: bool = if (*this).one_byte_content_.base.base.base.base.base.has_value() {
            *optional_bool::__Cr_op_deref_978b4(&raw mut (*this).one_byte_content_)
        } else {
            IsOnly8Bit((*this).chars_.begin(), (*this).chars_.length() as u32)
        };
        if is_one_byte {
            (*this).internalized_string_ = FactoryBase_Factory::NewOneByteInternalizedStringFromTwoByte(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                Vector_const_u16::cast_const_u16((*this).chars_),
                StringTableKey::raw_hash_field(this as *const StringTableKey),
            );
        } else {
            (*this).internalized_string_ = DirectHandle_InternalizedString::new_InternalizedString(
                FactoryBase_Factory::NewTwoByteInternalizedString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    Vector_const_u16::cast_const_u16((*this).chars_),
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn PrepareForInsertion_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) {
        let is_one_byte: bool = if (*this).one_byte_content_.base.base.base.base.base.has_value() {
            *optional_bool::__Cr_op_deref_978b4(&raw mut (*this).one_byte_content_)
        } else {
            IsOnly8Bit((*this).chars_.begin(), (*this).chars_.length() as u32)
        };
        if is_one_byte {
            (*this).internalized_string_ = FactoryBase_LocalFactory::NewOneByteInternalizedStringFromTwoByte(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                Vector_const_u16::cast_const_u16((*this).chars_),
                StringTableKey::raw_hash_field(this as *const StringTableKey),
            );
        } else {
            (*this).internalized_string_ = DirectHandle_InternalizedString::new_InternalizedString(
                FactoryBase_LocalFactory::NewTwoByteInternalizedString(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                    Vector_const_u16::cast_const_u16((*this).chars_),
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
        }
    }
}

impl OneByteStringKey {
    #[inline]
    pub unsafe fn GetHandleForInsertion(this: *mut Self, isolate: *mut Isolate) -> DirectHandle_InternalizedString {
        (*this).internalized_string_
    }
}

impl TwoByteStringKey {
    #[inline]
    pub unsafe fn GetHandleForInsertion(this: *mut Self, isolate: *mut Isolate) -> DirectHandle_InternalizedString {
        (*this).internalized_string_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqOneByteSubStringKey {
    pub base: StringTableKey,
    pub string_: DirectHandle_SeqOneByteString,
    pub from_: i32,
    pub one_byte_content_: optional_bool,
    pub internalized_string_: DirectHandle_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqOneByteSubStringKey_vtable {
    pub destroy: unsafe fn(*mut SeqOneByteSubStringKey),
    pub delete: unsafe fn(*mut SeqOneByteSubStringKey),
    pub IsThinString: unsafe fn(*mut SeqOneByteSubStringKey) -> bool,
    pub UnwrapThinString: unsafe fn(*mut SeqOneByteSubStringKey) -> Tagged_InternalizedString,
}

pub static SeqOneByteSubStringKey_VTABLE: rt::Const<(rt::VTable<SeqOneByteSubStringKey_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SeqOneByteSubStringKey_vtable {
            destroy: SeqOneByteSubStringKey::dtor,
            delete: |p0| unsafe {
                SeqOneByteSubStringKey::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsThinString: |p0| unsafe { StringTableKey::IsThinString(p0 as *mut StringTableKey) },
            UnwrapThinString: |p0| unsafe { StringTableKey::UnwrapThinString(p0 as *mut StringTableKey) },
        },
    },));

impl SeqOneByteSubStringKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringTableKey::dtor(this as *mut StringTableKey); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqTwoByteSubStringKey {
    pub base: StringTableKey,
    pub string_: DirectHandle_SeqTwoByteString,
    pub from_: i32,
    pub one_byte_content_: optional_bool,
    pub internalized_string_: DirectHandle_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqTwoByteSubStringKey_vtable {
    pub destroy: unsafe fn(*mut SeqTwoByteSubStringKey),
    pub delete: unsafe fn(*mut SeqTwoByteSubStringKey),
    pub IsThinString: unsafe fn(*mut SeqTwoByteSubStringKey) -> bool,
    pub UnwrapThinString: unsafe fn(*mut SeqTwoByteSubStringKey) -> Tagged_InternalizedString,
}

pub static SeqTwoByteSubStringKey_VTABLE: rt::Const<(rt::VTable<SeqTwoByteSubStringKey_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SeqTwoByteSubStringKey_vtable {
            destroy: SeqTwoByteSubStringKey::dtor,
            delete: |p0| unsafe {
                SeqTwoByteSubStringKey::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsThinString: |p0| unsafe { StringTableKey::IsThinString(p0 as *mut StringTableKey) },
            UnwrapThinString: |p0| unsafe { StringTableKey::UnwrapThinString(p0 as *mut StringTableKey) },
        },
    },));

impl SeqTwoByteSubStringKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringTableKey::dtor(this as *mut StringTableKey); }
}

impl SeqOneByteSubStringKey {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        string: DirectHandle_SeqOneByteString,
        from: i32,
        len: i32,
    ) {
        *(this as *mut StringTableKey) = StringTableKey::new(0, len as u32);
        (*this).base.vptr = &raw const SeqOneByteSubStringKey_VTABLE.0.0.slots as *const rt::Table;
        (*this).string_ = string;
        (*this).from_ = from;
        (*this).one_byte_content_ = optional_bool::new();
        (*this).internalized_string_ = DirectHandle_InternalizedString::new();
        // We have to set the hash later.
        let no_gc = DisallowGarbageCollection::new();
        let raw_hash_field = StringHasher::HashSequentialString_u8(
            SeqOneByteString::GetChars(string.op_arrow().op_arrow().op_arrow(), no_gc).offset(from as isize),
            len as u32,
            HashSeed::new_Isolate_ptr(isolate),
            &raw mut (*this).one_byte_content_,
        );
        StringTableKey::set_raw_hash_field(this as *mut StringTableKey, raw_hash_field);
    }
}

impl SeqTwoByteSubStringKey {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        string: DirectHandle_SeqTwoByteString,
        from: i32,
        len: i32,
    ) {
        *(this as *mut StringTableKey) = StringTableKey::new(0, len as u32);
        (*this).base.vptr = &raw const SeqTwoByteSubStringKey_VTABLE.0.0.slots as *const rt::Table;
        (*this).string_ = string;
        (*this).from_ = from;
        (*this).one_byte_content_ = optional_bool::new();
        (*this).internalized_string_ = DirectHandle_InternalizedString::new();
        // We have to set the hash later.
        let no_gc = DisallowGarbageCollection::new();
        let raw_hash_field = StringHasher::HashSequentialString_u16(
            SeqTwoByteString::GetChars(string.op_arrow().op_arrow().op_arrow(), no_gc).offset(from as isize),
            len as u32,
            HashSeed::new_Isolate_ptr(isolate),
            &raw mut (*this).one_byte_content_,
        );
        StringTableKey::set_raw_hash_field(this as *mut StringTableKey, raw_hash_field);
    }
}

impl SeqOneByteSubStringKey {
    #[inline]
    pub unsafe fn IsMatch(this: *mut Self, isolate: *mut Isolate, string: Tagged_String_) -> bool {
        let no_gc = DisallowGarbageCollection::new();
        String_::IsEqualTo_2_u8(
            string.op_arrow(),
            Vector_const_u8::new_u8_ptr(
                SeqOneByteString::GetChars((*this).string_.op_arrow().op_arrow().op_arrow(), no_gc)
                    .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            ),
            isolate,
        )
    }
}

impl SeqTwoByteSubStringKey {
    #[inline]
    pub unsafe fn IsMatch(this: *mut Self, isolate: *mut Isolate, string: Tagged_String_) -> bool {
        let no_gc = DisallowGarbageCollection::new();
        String_::IsEqualTo_2_u16(
            string.op_arrow(),
            Vector_const_u16::new_u16_ptr(
                SeqTwoByteString::GetChars((*this).string_.op_arrow().op_arrow().op_arrow(), no_gc)
                    .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            ),
            isolate,
        )
    }
}

impl SeqOneByteSubStringKey {
    #[inline]
    pub unsafe fn PrepareForInsertion(this: *mut Self, isolate: *mut Isolate) {
        let is_one_byte: bool = true;
        if is_one_byte {
            let result = DirectHandle_SeqOneByteString::new_SeqOneByteString(
                FactoryBase_Factory::AllocateRawOneByteInternalizedString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    StringTableKey::length(this as *const StringTableKey) as i32,
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
            let no_gc = DisallowGarbageCollection::new();
            CopyChars_u8_u8(
                SeqOneByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc),
                SeqOneByteString::GetChars((*this).string_.op_arrow().op_arrow().op_arrow(), no_gc)
                    .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            );
            (*this).internalized_string_ = Cast_fa2f(result, SourceLocation::CurrentIfDebug());
        } else {
            let result = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
                FactoryBase_Factory::AllocateRawTwoByteInternalizedString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    StringTableKey::length(this as *const StringTableKey) as i32,
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
            let no_gc = DisallowGarbageCollection::new();
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                SeqTwoByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc),
                SeqOneByteString::GetChars((*this).string_.op_arrow().op_arrow().op_arrow(), no_gc)
                    .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            );
            (*this).internalized_string_ = Cast_75e0(result, SourceLocation::CurrentIfDebug());
        }
    }
}

impl SeqTwoByteSubStringKey {
    #[inline]
    pub unsafe fn PrepareForInsertion(this: *mut Self, isolate: *mut Isolate) {
        let mut is_one_byte = false;
        if (*this).one_byte_content_.base.base.base.base.base.has_value() {
            is_one_byte = *optional_bool::__Cr_op_deref_978b4(&raw mut (*this).one_byte_content_);
        } else {
            let no_gc = DisallowGarbageCollection::new();
            is_one_byte = IsOnly8Bit(
                SeqTwoByteString::GetChars((*this).string_.op_arrow().op_arrow().op_arrow(), no_gc)
                    .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey),
            );
        }
        if is_one_byte {
            let result = DirectHandle_SeqOneByteString::new_SeqOneByteString(
                FactoryBase_Factory::AllocateRawOneByteInternalizedString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    StringTableKey::length(this as *const StringTableKey) as i32,
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
            let no_gc = DisallowGarbageCollection::new();
            CopyChars_u16_u8(
                SeqOneByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc),
                SeqTwoByteString::GetChars((*this).string_.op_arrow().op_arrow().op_arrow(), no_gc)
                    .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            );
            (*this).internalized_string_ = Cast_fa2f(result, SourceLocation::CurrentIfDebug());
        } else {
            let result = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
                FactoryBase_Factory::AllocateRawTwoByteInternalizedString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    StringTableKey::length(this as *const StringTableKey) as i32,
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
            let no_gc = DisallowGarbageCollection::new();
            CopyChars_u16_u16(
                SeqTwoByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc),
                SeqTwoByteString::GetChars((*this).string_.op_arrow().op_arrow().op_arrow(), no_gc)
                    .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            );
            (*this).internalized_string_ = Cast_75e0(result, SourceLocation::CurrentIfDebug());
        }
    }
}

impl SeqOneByteSubStringKey {
    #[inline]
    pub unsafe fn GetHandleForInsertion(this: *mut Self, isolate: *mut Isolate) -> DirectHandle_InternalizedString {
        (*this).internalized_string_
    }
}

impl SeqTwoByteSubStringKey {
    #[inline]
    pub unsafe fn GetHandleForInsertion(this: *mut Self, isolate: *mut Isolate) -> DirectHandle_InternalizedString {
        (*this).internalized_string_
    }
}

impl String_ {
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: Tagged_String_) -> bool {
        if op_eq_TaggedImpl_1_usize(other.base.base, &raw const (*this).base.base.base) {
            return true;
        }
        if Is_InternalizedString(&raw const (*this).base.base.base) && Is_InternalizedString_String_(other) {
            return false;
        }
        Self::SlowEquals(this, other)
    }

    // static
    #[inline]
    pub unsafe fn Equals_Isolate_ptr(
        isolate: *mut Isolate,
        one: DirectHandle_String_,
        two: DirectHandle_String_,
    ) -> bool {
        if one.is_identical_to_String_(two) {
            return true;
        }
        if IsInternalizedString_Tagged_HeapObject(one.op_deref().base)
            && IsInternalizedString_Tagged_HeapObject(two.op_deref().base)
        {
            return false;
        }
        Self::SlowEquals_Isolate_ptr(isolate, one, two)
    }

    #[inline]
    pub unsafe fn IsEqualTo_2_u8(this: *const Self, str_: Vector_const_u8, isolate: *mut Isolate) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::IsEqualToImpl_2_u8(this, str_, t_1.live())
    }

    #[inline]
    pub unsafe fn IsEqualTo_2_u16(this: *const Self, str_: Vector_const_u16, isolate: *mut Isolate) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::IsEqualToImpl_2_u16(this, str_, t_1.live())
    }

    #[inline]
    pub unsafe fn IsEqualTo_0_i8_Isolate_ptr(this: *const Self, str_: Vector_const_i8, isolate: *mut Isolate) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::IsEqualToImpl_0_i8(this, str_, t_1.live())
    }

    #[inline]
    pub unsafe fn IsEqualTo_0_Isolate_ptr(this: *const Self, str_: string_view, isolate: *mut Isolate) -> bool {
        Self::IsEqualTo_0_i8_Isolate_ptr(
            this,
            Vector_const_i8::new(str_.__Cr_data_const_6cc5d(), str_.__Cr_size_const_ed89c()),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn IsEqualTo_1_i8(this: *const Self, str_: Vector_const_i8) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::IsEqualToImpl_1_i8(this, str_, t_1.live())
    }

    #[inline]
    pub unsafe fn IsEqualTo_0_i8(this: *const Self, str_: Vector_const_i8) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::IsEqualToImpl_0_i8(this, str_, t_1.live())
    }

    #[inline]
    pub unsafe fn IsEqualTo_0_u8(this: *const Self, str_: Vector_const_u8) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::IsEqualToImpl_0_u8(this, str_, t_1.live())
    }

    #[inline]
    pub unsafe fn IsEqualTo_0_u16(this: *const Self, str_: Vector_const_u16) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::IsEqualToImpl_0_u16(this, str_, t_1.live())
    }

    #[inline]
    pub unsafe fn IsEqualTo_1(this: *const Self, str_: string_view) -> bool {
        Self::IsEqualTo_1_i8(this, Vector_const_i8::new(str_.__Cr_data_const_6cc5d(), str_.__Cr_size_const_ed89c()))
    }

    #[inline]
    pub unsafe fn IsEqualTo_0(this: *const Self, str_: string_view) -> bool {
        Self::IsEqualTo_0_i8(this, Vector_const_i8::new(str_.__Cr_data_const_6cc5d(), str_.__Cr_size_const_ed89c()))
    }

    #[inline]
    pub unsafe fn IsEqualTo_2_u8_LocalIsolate_ptr(
        this: *const Self,
        str_: Vector_const_u8,
        isolate: *mut LocalIsolate,
    ) -> bool {
        let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(&raw mut access_guard, isolate);
        let _access_guard = rt::guard(&raw mut access_guard);
        Self::IsEqualToImpl_2_u8(this, str_, &raw const access_guard)
    }

    #[inline]
    pub unsafe fn IsEqualTo_2_u16_LocalIsolate_ptr(
        this: *const Self,
        str_: Vector_const_u16,
        isolate: *mut LocalIsolate,
    ) -> bool {
        let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(&raw mut access_guard, isolate);
        let _access_guard = rt::guard(&raw mut access_guard);
        Self::IsEqualToImpl_2_u16(this, str_, &raw const access_guard)
    }

    #[inline]
    pub unsafe fn IsEqualTo_0_i8_LocalIsolate_ptr(
        this: *const Self,
        str_: Vector_const_i8,
        isolate: *mut LocalIsolate,
    ) -> bool {
        let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(&raw mut access_guard, isolate);
        let _access_guard = rt::guard(&raw mut access_guard);
        Self::IsEqualToImpl_0_i8(this, str_, &raw const access_guard)
    }

    #[inline(always)]
    pub unsafe fn IsEqualToImpl_2_i8(
        this: *const Self,
        mut str_: Vector_const_i8,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let mut len: usize = str_.size();
        match 2 as String__EqualityType {
            string__equality_type::kWholeString => {
                if Self::length(this) as usize != len {
                    return false;
                }
            }
            string__equality_type::kPrefix => {
                if (Self::length(this) as usize) < len {
                    return false;
                }
            }
            string__equality_type::kNoLengthCheck => {}
            _ => {}
        }
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset: u32 = 0;
        let mut string = Tagged_String_::new_String__ptr(this);
        let mut data: *const i8 = str_.data();
        loop {
            let mut ret_: optional_bool = {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_0619);
                Self::DispatchToSpecificType_b9f1(string.op_arrow(), {
                    Overload_Lambda_Lambda_0619::ctor(
                        &raw mut t_1,
                        String__IsEqualToImpl_2_i8_Lambda_771 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_2_i8_Lambda_775 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_2_i8_Lambda_779 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_2_i8_Lambda_782 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_2_i8_Lambda_785 {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                        },
                        String__IsEqualToImpl_2_i8_Lambda_790 { str_: &raw mut str_, access_guard },
                        String__IsEqualToImpl_2_i8_Lambda_798 { string: &raw mut string },
                    );
                    &raw mut t_1
                })
            };
            if ret_.to_bool() {
                return *optional_bool::__Cr_value_e195a(&raw mut ret_);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn IsEqualToImpl_2_u8(
        this: *const Self,
        mut str_: Vector_const_u8,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let mut len: usize = str_.size();
        match 2 as String__EqualityType {
            string__equality_type::kWholeString => {
                if Self::length(this) as usize != len {
                    return false;
                }
            }
            string__equality_type::kPrefix => {
                if (Self::length(this) as usize) < len {
                    return false;
                }
            }
            string__equality_type::kNoLengthCheck => {}
            _ => {}
        }
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset: u32 = 0;
        let mut string = Tagged_String_::new_String__ptr(this);
        let mut data: *const u8 = str_.data();
        loop {
            let mut ret_: optional_bool = {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_3454);
                Self::DispatchToSpecificType_43e2(string.op_arrow(), {
                    Overload_Lambda_Lambda_3454::ctor(
                        &raw mut t_1,
                        String__IsEqualToImpl_2_u8_Lambda_771 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_2_u8_Lambda_775 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_2_u8_Lambda_779 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_2_u8_Lambda_782 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_2_u8_Lambda_785 {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                        },
                        String__IsEqualToImpl_2_u8_Lambda_790 { str_: &raw mut str_, access_guard },
                        String__IsEqualToImpl_2_u8_Lambda_798 { string: &raw mut string },
                    );
                    &raw mut t_1
                })
            };
            if ret_.to_bool() {
                return *optional_bool::__Cr_value_e195a(&raw mut ret_);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn IsEqualToImpl_2_u16(
        this: *const Self,
        mut str_: Vector_const_u16,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let mut len: usize = str_.size();
        match 2 as String__EqualityType {
            string__equality_type::kWholeString => {
                if Self::length(this) as usize != len {
                    return false;
                }
            }
            string__equality_type::kPrefix => {
                if (Self::length(this) as usize) < len {
                    return false;
                }
            }
            string__equality_type::kNoLengthCheck => {}
            _ => {}
        }
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset: u32 = 0;
        let mut string = Tagged_String_::new_String__ptr(this);
        let mut data: *const u16 = str_.data();
        loop {
            let mut ret_: optional_bool = {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_052c);
                Self::DispatchToSpecificType_bbdd(string.op_arrow(), {
                    Overload_Lambda_Lambda_052c::ctor(
                        &raw mut t_1,
                        String__IsEqualToImpl_2_u16_Lambda_771 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_2_u16_Lambda_775 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_2_u16_Lambda_779 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_2_u16_Lambda_782 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_2_u16_Lambda_785 {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                        },
                        String__IsEqualToImpl_2_u16_Lambda_790 { str_: &raw mut str_, access_guard },
                        String__IsEqualToImpl_2_u16_Lambda_798 { string: &raw mut string },
                    );
                    &raw mut t_1
                })
            };
            if ret_.to_bool() {
                return *optional_bool::__Cr_value_e195a(&raw mut ret_);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn IsEqualToImpl_1_i8(
        this: *const Self,
        mut str_: Vector_const_i8,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let mut len: usize = str_.size();
        match 1 as String__EqualityType {
            string__equality_type::kWholeString => {
                if Self::length(this) as usize != len {
                    return false;
                }
            }
            string__equality_type::kPrefix => {
                if (Self::length(this) as usize) < len {
                    return false;
                }
            }
            string__equality_type::kNoLengthCheck => {}
            _ => {}
        }
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset: u32 = 0;
        let mut string = Tagged_String_::new_String__ptr(this);
        let mut data: *const i8 = str_.data();
        loop {
            let mut ret_: optional_bool = {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_79c0);
                Self::DispatchToSpecificType_8224(string.op_arrow(), {
                    Overload_Lambda_Lambda_79c0::ctor(
                        &raw mut t_1,
                        String__IsEqualToImpl_1_i8_Lambda_771 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_1_i8_Lambda_775 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_1_i8_Lambda_779 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_1_i8_Lambda_782 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_1_i8_Lambda_785 {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                        },
                        String__IsEqualToImpl_1_i8_Lambda_790 { str_: &raw mut str_, access_guard },
                        String__IsEqualToImpl_1_i8_Lambda_798 { string: &raw mut string },
                    );
                    &raw mut t_1
                })
            };
            if ret_.to_bool() {
                return *optional_bool::__Cr_value_e195a(&raw mut ret_);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn IsEqualToImpl_0_i8(
        this: *const Self,
        mut str_: Vector_const_i8,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let mut len: usize = str_.size();
        match 0 as String__EqualityType {
            string__equality_type::kWholeString => {
                if Self::length(this) as usize != len {
                    return false;
                }
            }
            string__equality_type::kPrefix => {
                if (Self::length(this) as usize) < len {
                    return false;
                }
            }
            string__equality_type::kNoLengthCheck => {}
            _ => {}
        }
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset: u32 = 0;
        let mut string = Tagged_String_::new_String__ptr(this);
        let mut data: *const i8 = str_.data();
        loop {
            let mut ret_: optional_bool = {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_957e);
                Self::DispatchToSpecificType_2bce(string.op_arrow(), {
                    Overload_Lambda_Lambda_957e::ctor(
                        &raw mut t_1,
                        String__IsEqualToImpl_0_i8_Lambda_771 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_0_i8_Lambda_775 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_0_i8_Lambda_779 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_0_i8_Lambda_782 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_0_i8_Lambda_785 {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                        },
                        String__IsEqualToImpl_0_i8_Lambda_790 { str_: &raw mut str_, access_guard },
                        String__IsEqualToImpl_0_i8_Lambda_798 { string: &raw mut string },
                    );
                    &raw mut t_1
                })
            };
            if ret_.to_bool() {
                return *optional_bool::__Cr_value_e195a(&raw mut ret_);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn IsEqualToImpl_0_u8(
        this: *const Self,
        mut str_: Vector_const_u8,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let mut len: usize = str_.size();
        match 0 as String__EqualityType {
            string__equality_type::kWholeString => {
                if Self::length(this) as usize != len {
                    return false;
                }
            }
            string__equality_type::kPrefix => {
                if (Self::length(this) as usize) < len {
                    return false;
                }
            }
            string__equality_type::kNoLengthCheck => {}
            _ => {}
        }
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset: u32 = 0;
        let mut string = Tagged_String_::new_String__ptr(this);
        let mut data: *const u8 = str_.data();
        loop {
            let mut ret_: optional_bool = {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_6d7b);
                Self::DispatchToSpecificType_3832(string.op_arrow(), {
                    Overload_Lambda_Lambda_6d7b::ctor(
                        &raw mut t_1,
                        String__IsEqualToImpl_0_u8_Lambda_771 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_0_u8_Lambda_775 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_0_u8_Lambda_779 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_0_u8_Lambda_782 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_0_u8_Lambda_785 {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                        },
                        String__IsEqualToImpl_0_u8_Lambda_790 { str_: &raw mut str_, access_guard },
                        String__IsEqualToImpl_0_u8_Lambda_798 { string: &raw mut string },
                    );
                    &raw mut t_1
                })
            };
            if ret_.to_bool() {
                return *optional_bool::__Cr_value_e195a(&raw mut ret_);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn IsEqualToImpl_0_u16(
        this: *const Self,
        mut str_: Vector_const_u16,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let mut len: usize = str_.size();
        match 0 as String__EqualityType {
            string__equality_type::kWholeString => {
                if Self::length(this) as usize != len {
                    return false;
                }
            }
            string__equality_type::kPrefix => {
                if (Self::length(this) as usize) < len {
                    return false;
                }
            }
            string__equality_type::kNoLengthCheck => {}
            _ => {}
        }
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset: u32 = 0;
        let mut string = Tagged_String_::new_String__ptr(this);
        let mut data: *const u16 = str_.data();
        loop {
            let mut ret_: optional_bool = {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_73b3);
                Self::DispatchToSpecificType_82f6(string.op_arrow(), {
                    Overload_Lambda_Lambda_73b3::ctor(
                        &raw mut t_1,
                        String__IsEqualToImpl_0_u16_Lambda_771 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_0_u16_Lambda_775 {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_0_u16_Lambda_779 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_0_u16_Lambda_782 {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_0_u16_Lambda_785 {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                        },
                        String__IsEqualToImpl_0_u16_Lambda_790 { str_: &raw mut str_, access_guard },
                        String__IsEqualToImpl_0_u16_Lambda_798 { string: &raw mut string },
                    );
                    &raw mut t_1
                })
            };
            if ret_.to_bool() {
                return *optional_bool::__Cr_value_e195a(&raw mut ret_);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_i8_Lambda_771 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const i8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_i8_Lambda_771 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const i8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_1_i8_Lambda_771 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const i8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u16_Lambda_771 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const u16,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u16_Lambda_771 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const u16,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u8_Lambda_771 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const u8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u8_Lambda_771 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const u8,
    pub len: *mut usize,
}

impl String__IsEqualToImpl_2_i8_Lambda_771 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqOneByteString) -> bool {
        CompareCharsEqual_u8_i8(
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_0_i8_Lambda_771 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqOneByteString) -> bool {
        CompareCharsEqual_u8_i8(
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_1_i8_Lambda_771 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqOneByteString) -> bool {
        CompareCharsEqual_u8_i8(
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_0_u8_Lambda_771 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqOneByteString) -> bool {
        CompareCharsEqual_u8_u8(
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_2_u8_Lambda_771 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqOneByteString) -> bool {
        CompareCharsEqual_u8_u8(
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_2_u16_Lambda_771 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqOneByteString) -> bool {
        CompareCharsEqual_u8_u16(
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_0_u16_Lambda_771 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqOneByteString) -> bool {
        CompareCharsEqual_u8_u16(
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_i8_Lambda_775 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const i8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_i8_Lambda_775 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const i8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_1_i8_Lambda_775 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const i8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u16_Lambda_775 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const u16,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u16_Lambda_775 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const u16,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u8_Lambda_775 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const u8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u8_Lambda_775 {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const u8,
    pub len: *mut usize,
}

impl String__IsEqualToImpl_2_i8_Lambda_775 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqTwoByteString) -> bool {
        CompareCharsEqual_u16_i8(
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_0_i8_Lambda_775 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqTwoByteString) -> bool {
        CompareCharsEqual_u16_i8(
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_1_i8_Lambda_775 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqTwoByteString) -> bool {
        CompareCharsEqual_u16_i8(
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_2_u8_Lambda_775 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqTwoByteString) -> bool {
        CompareCharsEqual_u16_u8(
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_0_u8_Lambda_775 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqTwoByteString) -> bool {
        CompareCharsEqual_u16_u8(
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_2_u16_Lambda_775 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqTwoByteString) -> bool {
        CompareCharsEqual_u16_u16(
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_0_u16_Lambda_775 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqTwoByteString) -> bool {
        CompareCharsEqual_u16_u16(
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_i8_Lambda_779 {
    pub slice_offset: *mut u32,
    pub data: *mut *const i8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_1_i8_Lambda_779 {
    pub slice_offset: *mut u32,
    pub data: *mut *const i8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_i8_Lambda_779 {
    pub slice_offset: *mut u32,
    pub data: *mut *const i8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u16_Lambda_779 {
    pub slice_offset: *mut u32,
    pub data: *mut *const u16,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u16_Lambda_779 {
    pub slice_offset: *mut u32,
    pub data: *mut *const u16,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u8_Lambda_779 {
    pub slice_offset: *mut u32,
    pub data: *mut *const u8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u8_Lambda_779 {
    pub slice_offset: *mut u32,
    pub data: *mut *const u8,
    pub len: *mut usize,
}

impl String__IsEqualToImpl_0_i8_Lambda_779 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalOneByteString) -> bool {
        CompareCharsEqual_u8_i8(
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_1_i8_Lambda_779 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalOneByteString) -> bool {
        CompareCharsEqual_u8_i8(
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_2_i8_Lambda_779 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalOneByteString) -> bool {
        CompareCharsEqual_u8_i8(
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_0_u8_Lambda_779 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalOneByteString) -> bool {
        CompareCharsEqual_u8_u8(
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_2_u8_Lambda_779 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalOneByteString) -> bool {
        CompareCharsEqual_u8_u8(
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_2_u16_Lambda_779 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalOneByteString) -> bool {
        CompareCharsEqual_u8_u16(
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_0_u16_Lambda_779 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalOneByteString) -> bool {
        CompareCharsEqual_u8_u16(
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_i8_Lambda_782 {
    pub slice_offset: *mut u32,
    pub data: *mut *const i8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_1_i8_Lambda_782 {
    pub slice_offset: *mut u32,
    pub data: *mut *const i8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_i8_Lambda_782 {
    pub slice_offset: *mut u32,
    pub data: *mut *const i8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u16_Lambda_782 {
    pub slice_offset: *mut u32,
    pub data: *mut *const u16,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u16_Lambda_782 {
    pub slice_offset: *mut u32,
    pub data: *mut *const u16,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u8_Lambda_782 {
    pub slice_offset: *mut u32,
    pub data: *mut *const u8,
    pub len: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u8_Lambda_782 {
    pub slice_offset: *mut u32,
    pub data: *mut *const u8,
    pub len: *mut usize,
}

impl String__IsEqualToImpl_0_i8_Lambda_782 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalTwoByteString) -> bool {
        CompareCharsEqual_u16_i8(
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_1_i8_Lambda_782 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalTwoByteString) -> bool {
        CompareCharsEqual_u16_i8(
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_2_i8_Lambda_782 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalTwoByteString) -> bool {
        CompareCharsEqual_u16_i8(
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_0_u8_Lambda_782 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalTwoByteString) -> bool {
        CompareCharsEqual_u16_u8(
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_2_u8_Lambda_782 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalTwoByteString) -> bool {
        CompareCharsEqual_u16_u8(
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_0_u16_Lambda_782 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalTwoByteString) -> bool {
        CompareCharsEqual_u16_u16(
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl String__IsEqualToImpl_2_u16_Lambda_782 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalTwoByteString) -> bool {
        CompareCharsEqual_u16_u16(
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_i8_Lambda_785 {
    pub slice_offset: *mut u32,
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u8_Lambda_785 {
    pub slice_offset: *mut u32,
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u16_Lambda_785 {
    pub slice_offset: *mut u32,
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u16_Lambda_785 {
    pub slice_offset: *mut u32,
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_1_i8_Lambda_785 {
    pub slice_offset: *mut u32,
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_i8_Lambda_785 {
    pub slice_offset: *mut u32,
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u8_Lambda_785 {
    pub slice_offset: *mut u32,
    pub string: *mut Tagged_String_,
}

impl String__IsEqualToImpl_2_i8_Lambda_785 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SlicedString) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.op_arrow()) as u32);
        *(*this).string = SlicedString::parent(s.op_arrow());
        nullopt
    }
}

impl String__IsEqualToImpl_1_i8_Lambda_785 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SlicedString) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.op_arrow()) as u32);
        *(*this).string = SlicedString::parent(s.op_arrow());
        nullopt
    }
}

impl String__IsEqualToImpl_0_i8_Lambda_785 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SlicedString) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.op_arrow()) as u32);
        *(*this).string = SlicedString::parent(s.op_arrow());
        nullopt
    }
}

impl String__IsEqualToImpl_2_u8_Lambda_785 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SlicedString) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.op_arrow()) as u32);
        *(*this).string = SlicedString::parent(s.op_arrow());
        nullopt
    }
}

impl String__IsEqualToImpl_0_u8_Lambda_785 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SlicedString) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.op_arrow()) as u32);
        *(*this).string = SlicedString::parent(s.op_arrow());
        nullopt
    }
}

impl String__IsEqualToImpl_2_u16_Lambda_785 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SlicedString) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.op_arrow()) as u32);
        *(*this).string = SlicedString::parent(s.op_arrow());
        nullopt
    }
}

impl String__IsEqualToImpl_0_u16_Lambda_785 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SlicedString) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.op_arrow()) as u32);
        *(*this).string = SlicedString::parent(s.op_arrow());
        nullopt
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_i8_Lambda_790 {
    pub str_: *mut Vector_const_i8,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_i8_Lambda_790 {
    pub str_: *mut Vector_const_i8,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_1_i8_Lambda_790 {
    pub str_: *mut Vector_const_i8,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u8_Lambda_790 {
    pub str_: *mut Vector_const_u8,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u8_Lambda_790 {
    pub str_: *mut Vector_const_u8,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u16_Lambda_790 {
    pub str_: *mut Vector_const_u16,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u16_Lambda_790 {
    pub str_: *mut Vector_const_u16,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
}

impl String__IsEqualToImpl_0_i8_Lambda_790 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ConsString) -> bool {
        String_::IsConsStringEqualToImpl_i8(s, *(*this).str_, (*this).access_guard)
    }
}

impl String__IsEqualToImpl_2_i8_Lambda_790 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ConsString) -> bool {
        String_::IsConsStringEqualToImpl_i8(s, *(*this).str_, (*this).access_guard)
    }
}

impl String__IsEqualToImpl_1_i8_Lambda_790 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ConsString) -> bool {
        String_::IsConsStringEqualToImpl_i8(s, *(*this).str_, (*this).access_guard)
    }
}

impl String__IsEqualToImpl_2_u8_Lambda_790 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ConsString) -> bool {
        String_::IsConsStringEqualToImpl_u8(s, *(*this).str_, (*this).access_guard)
    }
}

impl String__IsEqualToImpl_0_u8_Lambda_790 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ConsString) -> bool {
        String_::IsConsStringEqualToImpl_u8(s, *(*this).str_, (*this).access_guard)
    }
}

impl String__IsEqualToImpl_0_u16_Lambda_790 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ConsString) -> bool {
        String_::IsConsStringEqualToImpl_u16(s, *(*this).str_, (*this).access_guard)
    }
}

impl String__IsEqualToImpl_2_u16_Lambda_790 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ConsString) -> bool {
        String_::IsConsStringEqualToImpl_u16(s, *(*this).str_, (*this).access_guard)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_1_i8_Lambda_798 {
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u16_Lambda_798 {
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u16_Lambda_798 {
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_u8_Lambda_798 {
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_i8_Lambda_798 {
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_0_u8_Lambda_798 {
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_2_i8_Lambda_798 {
    pub string: *mut Tagged_String_,
}

impl String__IsEqualToImpl_1_i8_Lambda_798 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ThinString) -> nullopt_t {
        Tagged_String_::op_assign_InternalizedString((*this).string, ThinString::actual(s.op_arrow()));
        nullopt
    }
}

impl String__IsEqualToImpl_0_i8_Lambda_798 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ThinString) -> nullopt_t {
        Tagged_String_::op_assign_InternalizedString((*this).string, ThinString::actual(s.op_arrow()));
        nullopt
    }
}

impl String__IsEqualToImpl_2_i8_Lambda_798 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ThinString) -> nullopt_t {
        Tagged_String_::op_assign_InternalizedString((*this).string, ThinString::actual(s.op_arrow()));
        nullopt
    }
}

impl String__IsEqualToImpl_2_u8_Lambda_798 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ThinString) -> nullopt_t {
        Tagged_String_::op_assign_InternalizedString((*this).string, ThinString::actual(s.op_arrow()));
        nullopt
    }
}

impl String__IsEqualToImpl_0_u8_Lambda_798 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ThinString) -> nullopt_t {
        Tagged_String_::op_assign_InternalizedString((*this).string, ThinString::actual(s.op_arrow()));
        nullopt
    }
}

impl String__IsEqualToImpl_0_u16_Lambda_798 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ThinString) -> nullopt_t {
        Tagged_String_::op_assign_InternalizedString((*this).string, ThinString::actual(s.op_arrow()));
        nullopt
    }
}

impl String__IsEqualToImpl_2_u16_Lambda_798 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ThinString) -> nullopt_t {
        Tagged_String_::op_assign_InternalizedString((*this).string, ThinString::actual(s.op_arrow()));
        nullopt
    }
}

impl String_ {
    // static
    #[inline(never)]
    pub unsafe fn IsConsStringEqualToImpl_i8(
        string: Tagged_ConsString,
        str_: Vector_const_i8,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        rt::large!(iter, ConsStringIterator);
        ConsStringIterator::ctor_Tagged_ConsString(
            iter,
            Cast_ConsString_ConsString_Tagged(string, SourceLocation::CurrentIfDebug()),
            0,
        );
        let mut remaining_str = str_;
        let mut offset: u32 = 0;
        let mut segment = ConsStringIterator::Next(iter, &raw mut offset);
        while !segment.base.is_null() {
            // Compare the individual segment against the appropriate subvector of the
            // remaining string.
            let len: usize = (Self::length(segment.op_arrow()) as usize).min(remaining_str.size());
            let sub_str: Vector_const_i8 = remaining_str.SubVector(0, len);
            if !Self::IsEqualToImpl_2_i8(segment.op_arrow(), sub_str, access_guard) {
                return false;
            }
            Vector_const_i8::op_add_assign(&raw mut remaining_str, len);
            if remaining_str.empty() {
                break;
            }
            segment = ConsStringIterator::Next(iter, &raw mut offset);
        }
        true
    }

    #[inline(never)]
    pub unsafe fn IsConsStringEqualToImpl_u8(
        string: Tagged_ConsString,
        str_: Vector_const_u8,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        rt::large!(iter, ConsStringIterator);
        ConsStringIterator::ctor_Tagged_ConsString(
            iter,
            Cast_ConsString_ConsString_Tagged(string, SourceLocation::CurrentIfDebug()),
            0,
        );
        let mut remaining_str = str_;
        let mut offset: u32 = 0;
        let mut segment = ConsStringIterator::Next(iter, &raw mut offset);
        while !segment.base.is_null() {
            // Compare the individual segment against the appropriate subvector of the
            // remaining string.
            let len: usize = (Self::length(segment.op_arrow()) as usize).min(remaining_str.size());
            let sub_str: Vector_const_u8 = remaining_str.SubVector(0, len);
            if !Self::IsEqualToImpl_2_u8(segment.op_arrow(), sub_str, access_guard) {
                return false;
            }
            Vector_const_u8::op_add_assign(&raw mut remaining_str, len);
            if remaining_str.empty() {
                break;
            }
            segment = ConsStringIterator::Next(iter, &raw mut offset);
        }
        true
    }

    #[inline(never)]
    pub unsafe fn IsConsStringEqualToImpl_u16(
        string: Tagged_ConsString,
        str_: Vector_const_u16,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        rt::large!(iter, ConsStringIterator);
        ConsStringIterator::ctor_Tagged_ConsString(
            iter,
            Cast_ConsString_ConsString_Tagged(string, SourceLocation::CurrentIfDebug()),
            0,
        );
        let mut remaining_str = str_;
        let mut offset: u32 = 0;
        let mut segment = ConsStringIterator::Next(iter, &raw mut offset);
        while !segment.base.is_null() {
            // Compare the individual segment against the appropriate subvector of the
            // remaining string.
            let len: usize = (Self::length(segment.op_arrow()) as usize).min(remaining_str.size());
            let sub_str: Vector_const_u16 = remaining_str.SubVector(0, len);
            if !Self::IsEqualToImpl_2_u16(segment.op_arrow(), sub_str, access_guard) {
                return false;
            }
            Vector_const_u16::op_add_assign(&raw mut remaining_str, len);
            if remaining_str.empty() {
                break;
            }
            segment = ConsStringIterator::Next(iter, &raw mut offset);
        }
        true
    }

    #[inline]
    pub unsafe fn IsOneByteEqualTo(this: *mut Self, str_: string_view) -> bool { Self::IsEqualTo_0(this, str_) }

    #[inline]
    pub unsafe fn GetDirectStringChars_u8(
        this: *const Self,
        no_gc: *const DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *const u8 {
        Self::GetDirectStringChars_u8_StringShape(
            this,
            StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            *no_gc,
            access_guard,
        )
    }

    #[inline]
    pub unsafe fn GetDirectStringChars_u16(
        this: *const Self,
        no_gc: *const DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *const u16 {
        Self::GetDirectStringChars_u16_StringShape(
            this,
            StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)),
            *no_gc,
            access_guard,
        )
    }

    #[inline]
    pub unsafe fn GetDirectStringChars_u8_StringShape(
        this: *const Self,
        shape: StringShape,
        no_gc: DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *const u8 {
        if shape.IsExternal() {
            ExternalOneByteString::GetChars(
                Cast_ExternalOneByteString_String_(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
        } else {
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                Cast_SeqOneByteString_String_(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                no_gc,
                access_guard,
            )
        }
    }

    #[inline]
    pub unsafe fn GetDirectStringChars_u16_StringShape(
        this: *const Self,
        shape: StringShape,
        no_gc: DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *const u16 {
        if shape.IsExternal() {
            ExternalTwoByteString::GetChars(
                Cast_ExternalTwoByteString_String_(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
        } else {
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                Cast_SeqTwoByteString_String_(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                no_gc,
                access_guard,
            )
        }
    }

    // Note this function is reimplemented by StringSlowFlatten in string.tq.
    // Keep them in sync.
    // Note: This is an inline method template and exporting it for windows
    // component builds works only without the EXPORT_TEMPLATE_DECLARE macro.
    //
    // static
    #[inline]
    pub unsafe fn SlowFlatten_DirectHandle(
        isolate: *mut Isolate,
        cons: DirectHandle_ConsString,
        mut allocation: AllocationType,
    ) -> DirectHandle_String_ {
        let raw_cons: Tagged_ConsString = cons.op_deref();
        // TurboFan can create cons strings with empty first parts. Make sure the
        // cons shape is canonicalized by the end of this function (either here, if
        // returning early, or below). Note this case is very rare in practice.
        if Self::length(ConsString::first(raw_cons.op_arrow()).op_arrow()) == 0 {
            let second = ConsString::second(raw_cons.op_arrow());
            if StringShape::new_Tagged_String_(second).IsSequential() {
                ConsString::set_first(raw_cons.op_arrow(), second, UPDATE_WRITE_BARRIER);
                ConsString::set_second(
                    raw_cons.op_arrow(),
                    Tagged_String_::new_ReadOnly_InternalizedString(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                return DirectHandle_String_::new_Tagged_String__Isolate_ptr(second, isolate);
            }
        }
        if allocation != allocation_type::kSharedOld {
            if !HeapLayout::InYoungGeneration_Tagged_HeapObject(raw_cons.base) {
                allocation = allocation_type::kOld;
            }
        }
        let length: u32 = Self::length(raw_cons.op_arrow() as *const Self);
        let is_one_byte_representation: bool =
            Self::IsOneByteRepresentation(cons.op_arrow().op_arrow().op_arrow() as *const Self);
        let mut result = DirectHandle_SeqString::new();
        if is_one_byte_representation {
            let flat = DirectHandle_SeqOneByteString::new_SeqOneByteString(
                FactoryBase_Factory::NewRawOneByteString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    length,
                    allocation,
                    AllocationHint::new(),
                )
                .ToHandleChecked(),
            );
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = DisallowGarbageCollection::new();
            let raw_cons: Tagged_ConsString = cons.op_deref();
            {
                rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
                Self::WriteToFlat2_u8(
                    SeqOneByteString::GetChars(flat.op_arrow().op_arrow().op_arrow(), no_gc),
                    raw_cons,
                    0,
                    length,
                    {
                        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
                        t_1.live()
                    },
                    &raw const no_gc,
                );
            }
            ConsString::set_first(
                raw_cons.op_arrow(),
                Tagged_String_::new_SeqOneByteString(flat.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
            ConsString::set_second(
                raw_cons.op_arrow(),
                Tagged_String_::new_ReadOnly_InternalizedString(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string()),
                UPDATE_WRITE_BARRIER,
            );
            result = DirectHandle_SeqString::new_SeqOneByteString(flat);
        } else {
            let flat = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
                FactoryBase_Factory::NewRawTwoByteString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    length,
                    allocation,
                    AllocationHint::new(),
                )
                .ToHandleChecked(),
            );
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = DisallowGarbageCollection::new();
            let raw_cons: Tagged_ConsString = cons.op_deref();
            {
                rt::temp!(t_2, SharedStringAccessGuardIfNeeded);
                Self::WriteToFlat2_u16(
                    SeqTwoByteString::GetChars(flat.op_arrow().op_arrow().op_arrow(), no_gc),
                    raw_cons,
                    0,
                    length,
                    {
                        SharedStringAccessGuardIfNeeded::NotNeeded(t_2.p());
                        t_2.live()
                    },
                    &raw const no_gc,
                );
            }
            ConsString::set_first(
                raw_cons.op_arrow(),
                Tagged_String_::new_SeqTwoByteString(flat.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
            ConsString::set_second(
                raw_cons.op_arrow(),
                Tagged_String_::new_ReadOnly_InternalizedString(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string()),
                UPDATE_WRITE_BARRIER,
            );
            result = DirectHandle_SeqString::new_SeqTwoByteString(flat);
        }
        DirectHandle_String_::new_SeqString(result)
    }

    #[inline]
    pub unsafe fn SlowFlatten_Handle(
        isolate: *mut Isolate,
        cons: Handle_ConsString,
        mut allocation: AllocationType,
    ) -> Handle_String_ {
        let raw_cons: Tagged_ConsString = cons.op_deref();
        // TurboFan can create cons strings with empty first parts. Make sure the
        // cons shape is canonicalized by the end of this function (either here, if
        // returning early, or below). Note this case is very rare in practice.
        if Self::length(ConsString::first(raw_cons.op_arrow()).op_arrow()) == 0 {
            let second = ConsString::second(raw_cons.op_arrow());
            if StringShape::new_Tagged_String_(second).IsSequential() {
                ConsString::set_first(raw_cons.op_arrow(), second, UPDATE_WRITE_BARRIER);
                ConsString::set_second(
                    raw_cons.op_arrow(),
                    Tagged_String_::new_ReadOnly_InternalizedString(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                return Handle_String_::new_Tagged_String__Isolate_ptr(second, isolate);
            }
        }
        if allocation != allocation_type::kSharedOld {
            if !HeapLayout::InYoungGeneration_Tagged_HeapObject(raw_cons.base) {
                allocation = allocation_type::kOld;
            }
        }
        let length: u32 = Self::length(raw_cons.op_arrow() as *const Self);
        let is_one_byte_representation: bool = Self::IsOneByteRepresentation(cons.op_arrow().op_arrow() as *const Self);
        let mut result = Handle_SeqString::new();
        if is_one_byte_representation {
            let flat: Handle_SeqOneByteString = FactoryBase_Factory::NewRawOneByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                length,
                allocation,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = DisallowGarbageCollection::new();
            let raw_cons: Tagged_ConsString = cons.op_deref();
            {
                rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
                Self::WriteToFlat2_u8(
                    SeqOneByteString::GetChars(flat.op_arrow().op_arrow(), no_gc),
                    raw_cons,
                    0,
                    length,
                    {
                        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
                        t_1.live()
                    },
                    &raw const no_gc,
                );
            }
            ConsString::set_first(
                raw_cons.op_arrow(),
                Tagged_String_::new_SeqOneByteString(flat.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
            ConsString::set_second(
                raw_cons.op_arrow(),
                Tagged_String_::new_ReadOnly_InternalizedString(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string()),
                UPDATE_WRITE_BARRIER,
            );
            result = Handle_SeqString::new_SeqOneByteString(flat);
        } else {
            let flat: Handle_SeqTwoByteString = FactoryBase_Factory::NewRawTwoByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                length,
                allocation,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = DisallowGarbageCollection::new();
            let raw_cons: Tagged_ConsString = cons.op_deref();
            {
                rt::temp!(t_2, SharedStringAccessGuardIfNeeded);
                Self::WriteToFlat2_u16(
                    SeqTwoByteString::GetChars(flat.op_arrow().op_arrow(), no_gc),
                    raw_cons,
                    0,
                    length,
                    {
                        SharedStringAccessGuardIfNeeded::NotNeeded(t_2.p());
                        t_2.live()
                    },
                    &raw const no_gc,
                );
            }
            ConsString::set_first(
                raw_cons.op_arrow(),
                Tagged_String_::new_SeqTwoByteString(flat.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
            ConsString::set_second(
                raw_cons.op_arrow(),
                Tagged_String_::new_ReadOnly_InternalizedString(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string()),
                UPDATE_WRITE_BARRIER,
            );
            result = Handle_SeqString::new_SeqTwoByteString(flat);
        }
        Handle_String_::new_SeqString(result)
    }

    // Note that RegExpExecInternal currently relies on this to in-place flatten
    // the input `string`.
    // static
    #[inline(always)]
    pub unsafe fn Flatten_String__DirectHandle(
        isolate: *mut Isolate,
        string: DirectHandle_String_,
        allocation: AllocationType,
    ) -> DirectHandle_String_ {
        let mut s: Tagged_String_ = string.op_deref();
        let mut shape = StringShape::new_Tagged_String_(s);
        // Shortcut already-flat strings.
        if shape.IsDirect() {
            return string;
        }
        if shape.IsCons() {
            let cons = Cast_ConsString_String__Tagged(s, SourceLocation::CurrentIfDebug());
            if !ConsString::IsFlat(cons.op_arrow()) {
                let result = Self::SlowFlatten_DirectHandle(
                    isolate,
                    Cast_ConsString_String__DirectHandle(string, SourceLocation::CurrentIfDebug()),
                    allocation,
                );
                return result;
            }
            s = ConsString::first(cons.op_arrow());
            shape = StringShape::new_Tagged_String_(s);
        }
        if shape.IsThin() {
            Tagged_String_::op_assign_InternalizedString(
                &raw mut s,
                ThinString::actual(Cast_ThinString_String__Tagged(s, SourceLocation::CurrentIfDebug()).op_arrow()),
            );
        }
        DirectHandle_String_::new_Tagged_String__Isolate_ptr(s, isolate)
    }

    #[inline(always)]
    pub unsafe fn Flatten_String__Handle(
        isolate: *mut Isolate,
        string: Handle_String_,
        allocation: AllocationType,
    ) -> Handle_String_ {
        let mut s: Tagged_String_ = string.op_deref();
        let mut shape = StringShape::new_Tagged_String_(s);
        // Shortcut already-flat strings.
        if shape.IsDirect() {
            return string;
        }
        if shape.IsCons() {
            let cons = Cast_ConsString_String__Tagged(s, SourceLocation::CurrentIfDebug());
            if !ConsString::IsFlat(cons.op_arrow()) {
                let result = Self::SlowFlatten_Handle(
                    isolate,
                    Cast_ConsString_String__Handle(string, SourceLocation::CurrentIfDebug()),
                    allocation,
                );
                return result;
            }
            s = ConsString::first(cons.op_arrow());
            shape = StringShape::new_Tagged_String_(s);
        }
        if shape.IsThin() {
            Tagged_String_::op_assign_InternalizedString(
                &raw mut s,
                ThinString::actual(Cast_ThinString_String__Tagged(s, SourceLocation::CurrentIfDebug()).op_arrow()),
            );
        }
        Handle_String_::new_Tagged_String__Isolate_ptr(s, isolate)
    }

    // static
    #[inline(always)]
    pub unsafe fn Flatten_String__DirectHandle_LocalIsolate_ptr(
        isolate: *mut LocalIsolate,
        string: DirectHandle_String_,
        allocation: AllocationType,
    ) -> DirectHandle_String_ {
        string
    }

    // static
    #[inline(always)]
    pub unsafe fn TryGetFlatContentFromDirectString(
        ret: *mut optional_FlatContent,
        no_gc: *const DisallowGarbageCollection,
        string: Tagged_String_,
        mut offset: u32,
        mut length: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        Self::DispatchToSpecificType_466c(
            ret,
            string.op_arrow(),
            &mut Overload_Lambda_Lambda_3d9e::new(
                String__TryGetFlatContentFromDirectString_Lambda_1026 {
                    no_gc,
                    access_guard,
                    offset: &raw mut offset,
                    length: &raw mut length,
                },
                String__TryGetFlatContentFromDirectString_Lambda_1030 {
                    no_gc,
                    access_guard,
                    offset: &raw mut offset,
                    length: &raw mut length,
                },
                String__TryGetFlatContentFromDirectString_Lambda_1034 {
                    offset: &raw mut offset,
                    length: &raw mut length,
                    no_gc,
                },
                String__TryGetFlatContentFromDirectString_Lambda_1037 {
                    offset: &raw mut offset,
                    length: &raw mut length,
                    no_gc,
                },
                String__TryGetFlatContentFromDirectString_Lambda_1040 { _empty: 0 },
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__TryGetFlatContentFromDirectString_Lambda_1026 {
    pub no_gc: *const DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub offset: *mut u32,
    pub length: *mut u32,
}

impl String__TryGetFlatContentFromDirectString_Lambda_1026 {
    #[inline]
    pub unsafe fn call(ret: *mut String__FlatContent, this: *const Self, s: Tagged_SeqOneByteString) {
        *ret = String__FlatContent::new_u8_ptr(
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).offset as isize),
            *(*this).length,
            (*this).no_gc,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__TryGetFlatContentFromDirectString_Lambda_1030 {
    pub no_gc: *const DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub offset: *mut u32,
    pub length: *mut u32,
}

impl String__TryGetFlatContentFromDirectString_Lambda_1030 {
    #[inline]
    pub unsafe fn call(ret: *mut String__FlatContent, this: *const Self, s: Tagged_SeqTwoByteString) {
        *ret = String__FlatContent::new_u16_ptr(
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).offset as isize),
            *(*this).length,
            (*this).no_gc,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__TryGetFlatContentFromDirectString_Lambda_1034 {
    pub offset: *mut u32,
    pub length: *mut u32,
    pub no_gc: *const DisallowGarbageCollection,
}

impl String__TryGetFlatContentFromDirectString_Lambda_1034 {
    #[inline]
    pub unsafe fn call(ret: *mut String__FlatContent, this: *const Self, s: Tagged_ExternalOneByteString) {
        *ret = String__FlatContent::new_u8_ptr(
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).offset as isize),
            *(*this).length,
            (*this).no_gc,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__TryGetFlatContentFromDirectString_Lambda_1037 {
    pub offset: *mut u32,
    pub length: *mut u32,
    pub no_gc: *const DisallowGarbageCollection,
}

impl String__TryGetFlatContentFromDirectString_Lambda_1037 {
    #[inline]
    pub unsafe fn call(ret: *mut String__FlatContent, this: *const Self, s: Tagged_ExternalTwoByteString) {
        *ret = String__FlatContent::new_u16_ptr(
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).offset as isize),
            *(*this).length,
            (*this).no_gc,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__TryGetFlatContentFromDirectString_Lambda_1040 {
    pub _empty: u8,
}

impl String__TryGetFlatContentFromDirectString_Lambda_1040 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_String_) -> nullopt_t { nullopt }
}

impl String_ {
    #[inline(always)]
    pub unsafe fn GetFlatContent(
        ret: *mut String__FlatContent,
        this: *mut Self,
        no_gc: *const DisallowGarbageCollection,
    ) {
        {
            rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
            SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
            Self::GetFlatContent_SharedStringAccessGuardIfNeeded_ref(ret, this, no_gc, t_1.live());
        }
    }
}

impl String__FlatContent {
    #[inline]
    pub unsafe fn new_u8_ptr(start: *const u8, length: u32, no_gc: *const DisallowGarbageCollection) -> Self {
        Self { onebyte_start: start, length_: length, state_: Self::ONE_BYTE, no_gc_: no_gc }
    }

    #[inline]
    pub unsafe fn new_u16_ptr(start: *const u16, length: u32, no_gc: *const DisallowGarbageCollection) -> Self {
        let mut this =
            Self { onebyte_start: std::ptr::null::<u8>(), length_: length, state_: Self::TWO_BYTE, no_gc_: no_gc };
        *this.twobyte_start() = start;
        this
    }
}

impl String_ {
    #[inline(always)]
    pub unsafe fn GetFlatContent_SharedStringAccessGuardIfNeeded_ref(
        ret: *mut String__FlatContent,
        this: *mut Self,
        no_gc: *const DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        let mut flat_content = rt::room!(optional_FlatContent);
        Self::TryGetFlatContentFromDirectString(
            &raw mut flat_content,
            no_gc,
            Tagged_String_::new_String__ptr(this),
            0,
            Self::length(this),
            access_guard,
        );
        let _flat_content = rt::guard(&raw mut flat_content);
        if __optional_storage_base_FlatContent::has_value(&raw const flat_content.base.base.base.base.base) {
            *ret = *optional_FlatContent::__Cr_value_9ed21(&raw mut flat_content);
            return;
        }
        Self::SlowGetFlatContent(ret, this, no_gc, access_guard);
    }

    #[inline]
    pub unsafe fn Share_String__DirectHandle(
        isolate: *mut Isolate,
        string: DirectHandle_String_,
    ) -> DirectHandle_String_ {
        let mut new_map = MaybeDirectHandle_Map::new();
        match Factory::ComputeSharingStrategyForString(Isolate::factory(isolate), string, &raw mut new_map) {
            string_transition_strategy::kCopy => return Self::SlowShare_DirectHandle(isolate, string),
            string_transition_strategy::kInPlace => {
                HeapObject::set_map_no_write_barrier(
                    &raw mut (*string.op_arrow().op_arrow().op_arrow()).base.base.base,
                    isolate,
                    new_map.ToHandleChecked().op_deref(),
                    kRelaxedStore,
                );
                return string;
            }
            string_transition_strategy::kAlreadyTransitioned => return string,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Share_String__Handle(isolate: *mut Isolate, string: Handle_String_) -> Handle_String_ {
        let mut new_map = MaybeDirectHandle_Map::new();
        match Factory::ComputeSharingStrategyForString(
            Isolate::factory(isolate),
            DirectHandle_String_::new_String_(string),
            &raw mut new_map,
        ) {
            string_transition_strategy::kCopy => return Self::SlowShare_Handle(isolate, string),
            string_transition_strategy::kInPlace => {
                HeapObject::set_map_no_write_barrier(
                    &raw mut (*string.op_arrow().op_arrow()).base.base.base,
                    isolate,
                    new_map.ToHandleChecked().op_deref(),
                    kRelaxedStore,
                );
                return string;
            }
            string_transition_strategy::kAlreadyTransitioned => return string,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Unshare_String__DirectHandle(
        isolate: *mut Isolate,
        string: DirectHandle_String_,
    ) -> DirectHandle_String_ {
        let length = Self::length(string.op_arrow().op_arrow().op_arrow());
        if Self::IsOneByteRepresentation(string.op_arrow().op_arrow().op_arrow()) {
            let copy = DirectHandle_SeqOneByteString::new_SeqOneByteString(
                FactoryBase_Factory::NewRawOneByteString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    length,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                )
                .ToHandleChecked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            Self::WriteToFlat_u8(
                string.op_deref(),
                SeqOneByteString::GetChars(copy.op_arrow().op_arrow().op_arrow(), no_gc),
                0,
                length,
            );
            DirectHandle_String_::new_SeqOneByteString_DirectHandle_SeqOneByteString(copy)
        } else {
            let copy = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
                FactoryBase_Factory::NewRawTwoByteString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    length,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                )
                .ToHandleChecked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            Self::WriteToFlat_u16(
                string.op_deref(),
                SeqTwoByteString::GetChars(copy.op_arrow().op_arrow().op_arrow(), no_gc),
                0,
                length,
            );
            DirectHandle_String_::new_SeqTwoByteString_DirectHandle_SeqTwoByteString(copy)
        }
    }

    #[inline(always)]
    pub unsafe fn Get(this: *const Self, index: u32) -> u16 {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::GetImpl(this, index, t_1.live())
    }

    #[inline(always)]
    pub unsafe fn Get_Isolate_ptr(this: *const Self, index: u32, isolate: *mut Isolate) -> u16 {
        let mut scope = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate);
        let _scope = rt::guard(&raw mut scope);
        Self::GetImpl(this, index, &raw const scope)
    }

    #[inline(always)]
    pub unsafe fn Get_LocalIsolate_ptr(this: *const Self, index: u32, local_isolate: *mut LocalIsolate) -> u16 {
        let mut scope = rt::room!(SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(&raw mut scope, local_isolate);
        let _scope = rt::guard(&raw mut scope);
        Self::GetImpl(this, index, &raw const scope)
    }

    #[inline(always)]
    pub unsafe fn Get_SharedStringAccessGuardIfNeeded_ref(
        this: *const Self,
        index: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> u16 {
        Self::GetImpl(this, index, access_guard)
    }

    #[inline(always)]
    pub unsafe fn GetImpl(
        this: *const Self,
        mut index: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> u16 {
        Self::DispatchToSpecificType_Lambda(this, &mut String__GetImpl_Lambda { index: &raw mut index, access_guard })
            as u16
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__GetImpl_Lambda {
    pub index: *mut u32,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
}

impl String__GetImpl_Lambda {
    #[inline]
    pub unsafe fn call_Tagged_ConsString(this: *const Self, str_: Tagged_ConsString) -> u16 {
        ConsString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }

    #[inline]
    pub unsafe fn call_Tagged_ExternalOneByteString(this: *const Self, str_: Tagged_ExternalOneByteString) -> u8 {
        ExternalOneByteString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }

    #[inline]
    pub unsafe fn call_Tagged_ExternalTwoByteString(this: *const Self, str_: Tagged_ExternalTwoByteString) -> u16 {
        ExternalTwoByteString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }

    #[inline]
    pub unsafe fn call_Tagged_SeqOneByteString(this: *const Self, str_: Tagged_SeqOneByteString) -> u8 {
        SeqOneByteString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }

    #[inline]
    pub unsafe fn call_Tagged_SeqTwoByteString(this: *const Self, str_: Tagged_SeqTwoByteString) -> u16 {
        SeqTwoByteString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }

    #[inline]
    pub unsafe fn call_Tagged_SlicedString(this: *const Self, str_: Tagged_SlicedString) -> u16 {
        SlicedString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }

    #[inline]
    pub unsafe fn call_Tagged_ThinString(this: *const Self, str_: Tagged_ThinString) -> u16 {
        ThinString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }
}

impl String_ {
    #[inline]
    pub unsafe fn IsFlat(this: *const Self) -> bool {
        if !StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)).IsCons() {
            return true;
        }
        ConsString::IsFlat(Cast_ConsString_String_(this, SourceLocation::CurrentIfDebug()).op_arrow())
    }

    #[inline]
    pub unsafe fn IsShared(this: *const Self) -> bool {
        let result: bool = StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)).IsShared();
        result
    }

    #[inline]
    pub unsafe fn GetUnderlying(this: *const Self) -> Tagged_String_ {
        SlicedString::parent(this as *const SlicedString)
    }

    #[inline]
    pub unsafe fn VisitFlat_ContainsOnlyOneByteHelper(
        visitor: *mut ContainsOnlyOneByteHelper,
        string: Tagged_String_,
        offset: u32,
    ) -> Tagged_ConsString {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::VisitFlat_ContainsOnlyOneByteHelper_SharedStringAccessGuardIfNeeded_ref(
            visitor,
            string,
            offset,
            t_1.live(),
        )
    }

    #[inline]
    pub unsafe fn VisitFlat_ContainsOnlyOneByteHelper_SharedStringAccessGuardIfNeeded_ref(
        mut visitor: *mut ContainsOnlyOneByteHelper,
        mut string: Tagged_String_,
        mut offset: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> Tagged_ConsString {
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset = offset;
        let length = Self::length(string.op_arrow());
        loop {
            let mut ret_: optional_Tagged_ConsString = {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_3b7c);
                Self::DispatchToSpecificType_74a5(string.op_arrow(), {
                    Overload_Lambda_Lambda_3b7c::ctor(
                        &raw mut t_1,
                        String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1225 {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw mut offset,
                        },
                        String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1231 {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw mut offset,
                        },
                        String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1237 {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw mut offset,
                        },
                        String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1242 {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw mut offset,
                        },
                        String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1247 {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                        },
                        String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1252 { string: &raw mut string },
                        String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1256 { _empty: 0 },
                    );
                    &raw mut t_1
                })
            };
            if ret_.to_bool() {
                return *optional_Tagged_ConsString::value(&raw mut ret_);
            }
        }
    }

    #[inline]
    pub unsafe fn VisitFlat_StringCharacterStream(
        mut visitor: *mut StringCharacterStream,
        mut string: Tagged_String_,
        offset: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> Tagged_ConsString {
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset = offset;
        let length = Self::length(string.op_arrow());
        loop {
            let mut ret_: optional_Tagged_ConsString = {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_08a6);
                Self::DispatchToSpecificType_27c0(string.op_arrow(), {
                    Overload_Lambda_Lambda_08a6::ctor(
                        &raw mut t_1,
                        String__VisitFlat_StringCharacterStream_Lambda_1225 {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_StringCharacterStream_Lambda_1231 {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_StringCharacterStream_Lambda_1237 {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_StringCharacterStream_Lambda_1242 {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_StringCharacterStream_Lambda_1247 {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                        },
                        String__VisitFlat_StringCharacterStream_Lambda_1252 { string: &raw mut string },
                        String__VisitFlat_StringCharacterStream_Lambda_1256 { _empty: 0 },
                    );
                    &raw mut t_1
                })
            };
            if ret_.to_bool() {
                return *optional_Tagged_ConsString::value(&raw mut ret_);
            }
        }
    }

    #[inline]
    pub unsafe fn VisitFlat_State(
        mut visitor: *mut StringComparator_State,
        mut string: Tagged_String_,
        offset: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> Tagged_ConsString {
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset = offset;
        let length = Self::length(string.op_arrow());
        loop {
            let mut ret_: optional_Tagged_ConsString = {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_e500);
                Self::DispatchToSpecificType_4930(string.op_arrow(), {
                    Overload_Lambda_Lambda_e500::ctor(
                        &raw mut t_1,
                        String__VisitFlat_State_Lambda_1225 {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_State_Lambda_1231 {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_State_Lambda_1237 {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_State_Lambda_1242 {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_State_Lambda_1247 {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                        },
                        String__VisitFlat_State_Lambda_1252 { string: &raw mut string },
                        String__VisitFlat_State_Lambda_1256 { _empty: 0 },
                    );
                    &raw mut t_1
                })
            };
            if ret_.to_bool() {
                return *optional_Tagged_ConsString::value(&raw mut ret_);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1225 {
    pub visitor: *mut *mut ContainsOnlyOneByteHelper,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_StringCharacterStream_Lambda_1225 {
    pub visitor: *mut *mut StringCharacterStream,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: *const u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_State_Lambda_1225 {
    pub visitor: *mut *mut StringComparator_State,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: *const u32,
}

impl String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1225 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqOneByteString) -> Tagged_ConsString { Tagged_ConsString::new() }
}

impl String__VisitFlat_StringCharacterStream_Lambda_1225 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqOneByteString) -> Tagged_ConsString {
        StringCharacterStream::VisitOneByteString(
            *(*this).visitor,
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged_ConsString::new()
    }
}

impl String__VisitFlat_State_Lambda_1225 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqOneByteString) -> Tagged_ConsString {
        StringComparator_State::VisitOneByteString(
            *(*this).visitor,
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged_ConsString::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1231 {
    pub visitor: *mut *mut ContainsOnlyOneByteHelper,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_StringCharacterStream_Lambda_1231 {
    pub visitor: *mut *mut StringCharacterStream,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: *const u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_State_Lambda_1231 {
    pub visitor: *mut *mut StringComparator_State,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: *const u32,
}

impl String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1231 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqTwoByteString) -> Tagged_ConsString {
        ContainsOnlyOneByteHelper::VisitTwoByteString(
            *(*this).visitor,
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged_ConsString::new()
    }
}

impl String__VisitFlat_StringCharacterStream_Lambda_1231 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqTwoByteString) -> Tagged_ConsString {
        StringCharacterStream::VisitTwoByteString(
            *(*this).visitor,
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged_ConsString::new()
    }
}

impl String__VisitFlat_State_Lambda_1231 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqTwoByteString) -> Tagged_ConsString {
        StringComparator_State::VisitTwoByteString(
            *(*this).visitor,
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged_ConsString::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1237 {
    pub visitor: *mut *mut ContainsOnlyOneByteHelper,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_StringCharacterStream_Lambda_1237 {
    pub visitor: *mut *mut StringCharacterStream,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: *const u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_State_Lambda_1237 {
    pub visitor: *mut *mut StringComparator_State,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: *const u32,
}

impl String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1237 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalOneByteString) -> Tagged_ConsString {
        ContainsOnlyOneByteHelper::VisitOneByteString(
            *(*this).visitor,
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged_ConsString::new()
    }
}

impl String__VisitFlat_StringCharacterStream_Lambda_1237 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalOneByteString) -> Tagged_ConsString {
        StringCharacterStream::VisitOneByteString(
            *(*this).visitor,
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged_ConsString::new()
    }
}

impl String__VisitFlat_State_Lambda_1237 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalOneByteString) -> Tagged_ConsString {
        StringComparator_State::VisitOneByteString(
            *(*this).visitor,
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged_ConsString::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1242 {
    pub visitor: *mut *mut ContainsOnlyOneByteHelper,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_StringCharacterStream_Lambda_1242 {
    pub visitor: *mut *mut StringCharacterStream,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: *const u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_State_Lambda_1242 {
    pub visitor: *mut *mut StringComparator_State,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: *const u32,
}

impl String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1242 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalTwoByteString) -> Tagged_ConsString {
        ContainsOnlyOneByteHelper::VisitTwoByteString(
            *(*this).visitor,
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged_ConsString::new()
    }
}

impl String__VisitFlat_StringCharacterStream_Lambda_1242 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalTwoByteString) -> Tagged_ConsString {
        StringCharacterStream::VisitTwoByteString(
            *(*this).visitor,
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged_ConsString::new()
    }
}

impl String__VisitFlat_State_Lambda_1242 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalTwoByteString) -> Tagged_ConsString {
        StringComparator_State::VisitTwoByteString(
            *(*this).visitor,
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged_ConsString::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_State_Lambda_1247 {
    pub slice_offset: *mut u32,
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1247 {
    pub slice_offset: *mut u32,
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_StringCharacterStream_Lambda_1247 {
    pub slice_offset: *mut u32,
    pub string: *mut Tagged_String_,
}

impl String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1247 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SlicedString) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.op_arrow()) as u32);
        *(*this).string = SlicedString::parent(s.op_arrow());
        nullopt
    }
}

impl String__VisitFlat_StringCharacterStream_Lambda_1247 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SlicedString) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.op_arrow()) as u32);
        *(*this).string = SlicedString::parent(s.op_arrow());
        nullopt
    }
}

impl String__VisitFlat_State_Lambda_1247 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SlicedString) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.op_arrow()) as u32);
        *(*this).string = SlicedString::parent(s.op_arrow());
        nullopt
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1252 {
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_StringCharacterStream_Lambda_1252 {
    pub string: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_State_Lambda_1252 {
    pub string: *mut Tagged_String_,
}

impl String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1252 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ThinString) -> nullopt_t {
        Tagged_String_::op_assign_InternalizedString((*this).string, ThinString::actual(s.op_arrow()));
        nullopt
    }
}

impl String__VisitFlat_StringCharacterStream_Lambda_1252 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ThinString) -> nullopt_t {
        Tagged_String_::op_assign_InternalizedString((*this).string, ThinString::actual(s.op_arrow()));
        nullopt
    }
}

impl String__VisitFlat_State_Lambda_1252 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ThinString) -> nullopt_t {
        Tagged_String_::op_assign_InternalizedString((*this).string, ThinString::actual(s.op_arrow()));
        nullopt
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_State_Lambda_1256 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_StringCharacterStream_Lambda_1256 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1256 {
    pub _empty: u8,
}

impl String__VisitFlat_ContainsOnlyOneByteHelper_Lambda_1256 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ConsString) -> Tagged_ConsString { s }
}

impl String__VisitFlat_StringCharacterStream_Lambda_1256 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ConsString) -> Tagged_ConsString { s }
}

impl String__VisitFlat_State_Lambda_1256 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ConsString) -> Tagged_ConsString { s }
}

impl String_ {
    // static
    #[inline]
    pub unsafe fn Utf8Length(isolate: *mut Isolate, mut string: DirectHandle_String_) -> usize {
        string = Self::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut content, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        if String__FlatContent::IsOneByte(&raw const content) {
            let vec = String__FlatContent::ToOneByteVector(&raw const content);
            return utf8_length_from_latin1(vec.begin() as *const i8, vec.size());
        }
        let vec = String__FlatContent::ToUC16Vector(&raw const content);
        let data: *const u16 = vec.begin();
        if validate_utf16(data, vec.size()) {
            return utf8_length_from_utf16(data, vec.size());
        }
        // TODO(419496232): Use simdutf once upstream bug is resolved.
        let mut utf8_length: usize = 0;
        let mut last_character = Utf16::kNoPreviousCharacter as u16;
        let range_1 = String__FlatContent::ToUC16Vector(&raw const content);
        for c in rt::values(range_1.begin(), range_1.end()) {
            utf8_length = utf8_length.wrapping_add(Utf8::Length(c as u32, last_character as i32) as usize);
            last_character = c;
        }
        utf8_length
    }

    #[inline]
    pub unsafe fn IsWellFormedUnicode(isolate: *mut Isolate, mut string: DirectHandle_String_) -> bool {
        // One-byte strings are definitionally well formed and cannot have unpaired
        // surrogates.
        if Self::IsOneByteRepresentation(string.op_arrow().op_arrow().op_arrow()) {
            return true;
        }
        // TODO(v8:13557): The two-byte case can be optimized by extending the
        // InstanceType. See
        // https://docs.google.com/document/d/15f-1c_Ysw3lvjy_Gx0SmmD9qeO8UuXuAbWIpWCnTDO8/
        string = Self::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
        if Self::IsOneByteRepresentationUnderneath(string.op_deref()) {
            return true;
        }
        let no_gc = DisallowGarbageCollection::new();
        let mut flat = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut flat, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let data: *const u16 = String__FlatContent::ToUC16Vector(&raw const flat).begin();
        !Utf16::HasUnpairedSurrogate(data, Self::length(string.op_arrow().op_arrow().op_arrow()) as usize)
    }

    #[inline]
    pub unsafe fn GetCharVector_u8(this: *mut Self, no_gc: *const DisallowGarbageCollection) -> Vector_const_u8 {
        let mut flat = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut flat, this, no_gc);
        String__FlatContent::ToOneByteVector(&raw const flat)
    }

    #[inline]
    pub unsafe fn GetCharVector_u16(this: *mut Self, no_gc: *const DisallowGarbageCollection) -> Vector_const_u16 {
        let mut flat = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut flat, this, no_gc);
        String__FlatContent::ToUC16Vector(&raw const flat)
    }
}

impl SeqOneByteString {
    #[inline]
    pub unsafe fn Get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u8 {
        *(Self::chars_const(this) as *const u8).offset(index as isize)
    }

    #[inline]
    pub unsafe fn SeqOneByteStringSet(this: *mut Self, index: u32, value: u16) {
        *(Self::chars(this) as *mut u8).offset(index as isize) = value as u8;
    }

    #[inline]
    pub unsafe fn SeqOneByteStringSetChars(this: *mut Self, index: u32, string: *const u8, string_length: u32) {
        let address = (Self::chars(this) as *mut u8).offset(index as isize) as *mut rt::c_void;
        rt::memcpy(address, string as *const rt::c_void, string_length as usize);
    }

    #[inline]
    pub unsafe fn GetCharsAddress(this: *const Self) -> usize { (Self::chars_const(this) as *const u8).add(0) as usize }

    #[inline(always)]
    pub unsafe fn GetChars(this: *mut Self, no_gc: DisallowGarbageCollection) -> *mut u8 {
        Self::chars(this) as *mut u8
    }

    #[inline(always)]
    pub unsafe fn GetChars_SharedStringAccessGuardIfNeeded_ref(
        this: *mut Self,
        no_gc: DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *mut u8 {
        Self::chars(this) as *mut u8
    }
}

impl SeqTwoByteString {
    #[inline]
    pub unsafe fn GetCharsAddress(this: *const Self) -> usize {
        (Self::chars_const(this) as *const u16).add(0) as usize
    }

    #[inline]
    pub unsafe fn GetChars(this: *mut Self, no_gc: DisallowGarbageCollection) -> *mut u16 {
        Self::chars(this) as *mut u16
    }

    #[inline]
    pub unsafe fn GetChars_SharedStringAccessGuardIfNeeded_ref(
        this: *mut Self,
        no_gc: DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *mut u16 {
        Self::chars(this) as *mut u16
    }

    #[inline]
    pub unsafe fn Get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 {
        *(Self::chars_const(this) as *const u16).offset(index as isize)
    }

    #[inline]
    pub unsafe fn SeqTwoByteStringSet(this: *mut Self, index: u32, value: u16) {
        *(Self::chars(this) as *mut u16).offset(index as isize) = value;
    }
}

impl SeqOneByteString {
    #[inline(always)]
    pub unsafe fn DataSizeFor(length: i32) -> i32 {
        size_of::<Self>().wrapping_add((length as usize).wrapping_mul(size_of::<u8>())) as i32
    }
}

impl SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn DataSizeFor(length: i32) -> i32 {
        size_of::<Self>().wrapping_add((length as usize).wrapping_mul(size_of::<u16>())) as i32
    }
}

impl SeqOneByteString {
    #[inline(always)]
    pub unsafe fn SizeFor(length: i32) -> i32 {
        ((Self::DataSizeFor(length) as isize).wrapping_add(kObjectAlignmentMask) & !kObjectAlignmentMask) as i32
    }
}

impl SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn SizeFor(length: i32) -> i32 {
        ((Self::DataSizeFor(length) as isize).wrapping_add(kObjectAlignmentMask) & !kObjectAlignmentMask) as i32
    }
}

impl SeqOneByteString {
    // Due to ThinString rewriting, concurrent visitors need to read the length with
    // acquire semantics.
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(String_::length_AcquireLoadTag(&raw const (*this).base.base, kAcquireLoad) as i32)
    }
}

impl SeqTwoByteString {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(String_::length_AcquireLoadTag(&raw const (*this).base.base, kAcquireLoad) as i32)
    }
}

impl SlicedString {
    #[inline]
    pub unsafe fn parent(this: *const Self) -> Tagged_String_ { (*this).parent_.load() }

    #[inline]
    pub unsafe fn set_parent(this: *mut Self, parent: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).parent_, &raw mut (*this).base.base.base.base, parent, mode);
    }

    #[inline]
    pub unsafe fn offset(this: *const Self) -> i32 { (*this).offset_.load().value() }

    #[inline]
    pub unsafe fn set_offset(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).offset_,
            &raw mut (*this).base.base.base.base,
            Smi::FromInt(value),
            SKIP_WRITE_BARRIER,
        );
    }
}

impl ConsString {
    #[inline]
    pub unsafe fn first(this: *const Self) -> Tagged_String_ { (*this).first_.load() }

    #[inline]
    pub unsafe fn set_first(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).first_, &raw mut (*this).base.base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn second(this: *const Self) -> Tagged_String_ { (*this).second_.load() }

    #[inline]
    pub unsafe fn set_second(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).second_, &raw mut (*this).base.base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn unchecked_first(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize((*this).first_.load().base.base)
    }

    #[inline]
    pub unsafe fn unchecked_second(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize(TaggedMember_String_::Relaxed_Load(&raw const (*this).second_).base.base)
    }

    #[inline(always)]
    pub unsafe fn IsFlat(this: *const Self) -> bool { String_::length(Self::second(this).op_arrow()) == 0 }
}

impl ThinString {
    #[inline]
    pub unsafe fn actual(this: *const Self) -> Tagged_InternalizedString { (*this).actual_.load() }

    #[inline]
    pub unsafe fn set_actual(this: *mut Self, value: Tagged_InternalizedString, mode: WriteBarrierMode) {
        TaggedMember_InternalizedString::store(
            &raw mut (*this).actual_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn unchecked_actual(this: *const Self) -> Tagged_HeapObject { (*this).actual_.load().base }
}

impl ExternalString {
    #[inline]
    pub unsafe fn is_uncached(this: *const Self) -> bool {
        let type_ = Map::instance_type(HeapObject::map(&raw const (*this).base.base.base.base.base).op_arrow());
        (type_ as u32 & kUncachedExternalStringMask) == kUncachedExternalStringTag
    }

    #[inline]
    pub unsafe fn InitPointerTableFields(this: *mut Self, isolate: *mut Isolate) {
        CppHeapPointerMember::SetupLazilyInitialized(&raw mut (*this).base.resource_);
        if Self::is_uncached(this) {
            return;
        }
        ExternalPointerMember_1_1::Init(
            &raw mut (*this).resource_data_,
            HeapObject::address(&raw const (*this).base.base.base.base.base),
            IsolateForSandbox::new_Isolate(isolate),
            kNullAddress,
        );
    }

    #[inline]
    pub unsafe fn VisitExternalPointers(this: *mut Self, visitor: *mut ObjectVisitor) {
        if Self::is_uncached(this) {
            return;
        }
        ((**(visitor as *const *const ObjectVisitor_vtable)).VisitExternalPointer)(
            visitor,
            rt::same_bytes(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base.base.base)),
            ExternalPointerSlot::new_1_1(&raw mut (*this).resource_data_),
        );
    }

    #[inline]
    pub unsafe fn resource_wrapper(this: *const Self, isolate: *mut Isolate) -> *mut ExternalStringResourceWrapper {
        CppHeapPointerMember::load(
            &raw const (*this).base.resource_,
            IsolateForPointerCompression::new_Isolate(isolate),
            CppHeapPointerTagRange::new(kExternalStringResourceTag),
        ) as *mut ExternalStringResourceWrapper
    }

    #[inline]
    pub unsafe fn resource(this: *const Self, isolate: *mut Isolate) -> *mut String__ExternalStringResourceBase {
        let wrapper = Self::resource_wrapper(this, isolate);
        if !wrapper.is_null() {
            ExternalStringResourceWrapper::resource(wrapper)
        } else {
            std::ptr::null_mut::<String__ExternalStringResourceBase>()
        }
    }

    #[inline]
    pub unsafe fn InitResourceDataAfterDeserialization(this: *mut Self, isolate: *mut Isolate) {
        if !Self::is_uncached(this) {
            ExternalPointerMember_1_1::Init(
                &raw mut (*this).resource_data_,
                HeapObject::address(&raw const (*this).base.base.base.base.base),
                IsolateForSandbox::new_Isolate(isolate),
                kNullAddress,
            );
        }
        let value = Self::resource(this, isolate);
        Self::UpdateDataCache(this, isolate, value);
    }

    #[inline]
    pub unsafe fn SetResourceWrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        wrapper: *mut ExternalStringResourceWrapper,
    ) {
        CppHeapPointerMember::StoreLazy(
            &raw mut (*this).base.resource_,
            IsolateForPointerCompression::new_Isolate(isolate),
            wrapper as usize,
            kExternalStringResourceTag,
        );
        // TODO(crbug.com/42203417): Find a better solution for
        // cppgc-young-generation, as the string added to the remembered set might
        // become a thin string by the time of the GC.
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_ExternalString(Tagged_ExternalString::new_ExternalString_ptr(this)),
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*this).base.resource_),
            wrapper as *mut rt::c_void,
        );
        Self::UpdateDataCache(this, isolate, ExternalStringResourceWrapper::resource(wrapper));
    }

    #[inline]
    pub unsafe fn UpdateDataCache(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut String__ExternalStringResourceBase,
    ) {
        if Is_ExternalOneByteString(&raw const (*this).base.base.base.base.base) {
            Self::UpdateDataCacheImpl_ExternalOneByteStringResource(
                this,
                isolate,
                resource as *mut String__ExternalOneByteStringResource,
            );
        } else {
            Self::UpdateDataCacheImpl_ExternalStringResource(
                this,
                isolate,
                resource as *mut String__ExternalStringResource,
            );
        }
    }

    #[inline]
    pub unsafe fn UpdateDataCacheImpl_ExternalOneByteStringResource(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut String__ExternalOneByteStringResource,
    ) {
        if Self::is_uncached(this) {
            if ((**(resource as *const *const String__ExternalStringResourceBase_vtable)).IsCacheable)(
                resource as *const String__ExternalStringResourceBase,
            ) {
                String__ExternalOneByteStringResource::UpdateDataCache(resource);
            }
        } else {
            ExternalPointerMember_1_1::store(
                &raw mut (*this).resource_data_,
                IsolateForSandbox::new_Isolate(isolate),
                ((**(resource as *const *const String__ExternalOneByteStringResource_vtable)).data)(resource) as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn UpdateDataCacheImpl_ExternalStringResource(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut String__ExternalStringResource,
    ) {
        if Self::is_uncached(this) {
            if ((**(resource as *const *const String__ExternalStringResourceBase_vtable)).IsCacheable)(
                resource as *const String__ExternalStringResourceBase,
            ) {
                String__ExternalStringResource::UpdateDataCache(resource);
            }
        } else {
            ExternalPointerMember_1_1::store(
                &raw mut (*this).resource_data_,
                IsolateForSandbox::new_Isolate(isolate),
                ((**(resource as *const *const String__ExternalStringResource_vtable)).data)(resource) as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn ReleaseResourceForTesting(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> *mut String__ExternalStringResourceBase {
        let wrapper = Self::resource_wrapper(this, isolate);
        if !wrapper.is_null() {
            ExternalStringResourceWrapper::ReleaseResource(wrapper)
        } else {
            std::ptr::null_mut::<String__ExternalStringResourceBase>()
        }
    }
}

impl ExternalOneByteString {
    #[inline]
    pub unsafe fn resource(this: *const Self) -> *const String__ExternalOneByteStringResource {
        ExternalString::resource(this as *const ExternalString, Isolate::Current())
            as *const String__ExternalOneByteStringResource
    }

    #[inline]
    pub unsafe fn GetChars(this: *const Self) -> *const u8 {
        let res = Self::resource(this);
        if ExternalString::is_uncached(this as *const ExternalString) {
            if ((**(res as *const *const String__ExternalStringResourceBase_vtable)).IsCacheable)(
                res as *const String__ExternalStringResourceBase,
            ) {
                // TODO(solanes): Teach TurboFan/CSA to not bailout to the runtime to
                // avoid this call.
                return String__ExternalOneByteStringResource::cached_data(res) as *const u8;
            }
        }
        ((**(res as *const *const String__ExternalOneByteStringResource_vtable)).data)(res) as *const u8
    }

    #[inline]
    pub unsafe fn Get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u8 {
        *Self::GetChars(this).offset(index as isize)
    }
}

impl ExternalTwoByteString {
    #[inline]
    pub unsafe fn resource(this: *const Self) -> *const String__ExternalStringResource {
        ExternalString::resource(this as *const ExternalString, Isolate::Current())
            as *const String__ExternalStringResource
    }

    #[inline]
    pub unsafe fn GetChars(this: *const Self) -> *const u16 {
        let res = Self::resource(this);
        if ExternalString::is_uncached(this as *const ExternalString) {
            if ((**(res as *const *const String__ExternalStringResourceBase_vtable)).IsCacheable)(
                res as *const String__ExternalStringResourceBase,
            ) {
                // TODO(solanes): Teach TurboFan/CSA to not bailout to the runtime to
                // avoid this call.
                return String__ExternalStringResource::cached_data(res);
            }
        }
        ((**(res as *const *const String__ExternalStringResource_vtable)).data)(res)
    }

    #[inline]
    pub unsafe fn Get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 {
        *Self::GetChars(this).offset(index as isize)
    }
}

impl ConsStringIterator {
    #[inline]
    pub unsafe fn OffsetForDepth(depth: i32) -> i32 { depth & Self::kDepthMask }

    #[inline]
    pub unsafe fn PushLeft(this: *mut Self, string: Tagged_ConsString) {
        let v_1 = (*this).depth_;
        (*this).depth_ = v_1.wrapping_add(1);
        *(&raw mut (*this).frames_ as *mut Tagged_ConsString).offset((v_1 & Self::kDepthMask) as isize) = string;
    }

    #[inline]
    pub unsafe fn PushRight(this: *mut Self, string: Tagged_ConsString) {
        // Inplace update.
        *(&raw mut (*this).frames_ as *mut Tagged_ConsString)
            .offset(((*this).depth_.wrapping_sub(1) & Self::kDepthMask) as isize) = string;
    }

    #[inline]
    pub unsafe fn AdjustMaximumDepth(this: *mut Self) {
        if (*this).depth_ > (*this).maximum_depth_ {
            (*this).maximum_depth_ = (*this).depth_;
        }
    }

    #[inline]
    pub unsafe fn Pop(this: *mut Self) { (*this).depth_ = (*this).depth_.wrapping_sub(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringCharacterStream {
    pub iter_: ConsStringIterator,
    pub is_one_byte_: bool,
    pub buffer8_: *const u8,
    pub end_: *const u8,
    pub access_guard_: SharedStringAccessGuardIfNeeded,
}

impl StringCharacterStream {
    #[inline(always)]
    pub unsafe fn buffer16_(&self) -> *mut *const u16 { (&raw const *self as *mut u8).add(288) as *mut *const u16 }
}

impl rt::Destroy for StringCharacterStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringCharacterStream) { StringCharacterStream::dtor(this) }
}

impl StringCharacterStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedStringAccessGuardIfNeeded::dtor(&raw mut (*this).access_guard_); }

    #[inline]
    pub unsafe fn GetNext(this: *mut Self) -> u16 {
        // Advance cursor if needed.
        if (*this).buffer8_ == (*this).end_ {
            Self::HasMore(this);
        }
        (if (*this).is_one_byte_ {
            let v_1 = (*this).buffer8_;
            (*this).buffer8_ = v_1.add(1);
            *v_1 as i32
        } else {
            let p_2 = (*this).buffer16_();
            let v_3 = *p_2;
            *p_2 = v_3.add(1);
            *v_3 as i32
        }) as u16
    }

    // TODO(solanes, v8:7790, chromium:1166095): Assess if we need to use
    // Isolate/LocalIsolate and pipe them through, instead of using the slow
    // version of the SharedStringAccessGuardIfNeeded.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, string: Tagged_String_, offset: u32) {
        ConsStringIterator::ctor(&raw mut (*this).iter_);
        (*this).is_one_byte_ = false;
        SharedStringAccessGuardIfNeeded::ctor(&raw mut (*this).access_guard_, string);
        Self::Reset(this, string, offset);
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self, mut string: Tagged_String_, mut offset: u32) {
        (*this).buffer8_ = std::ptr::null::<u8>();
        (*this).end_ = std::ptr::null::<u8>();
        let cons_string =
            String_::VisitFlat_StringCharacterStream(this, string, offset, &raw const (*this).access_guard_);
        ConsStringIterator::Reset(&raw mut (*this).iter_, cons_string, offset);
        if !cons_string.base.is_null() {
            string = ConsStringIterator::Next(&raw mut (*this).iter_, &raw mut offset);
            if !string.base.is_null() {
                String_::VisitFlat_StringCharacterStream(this, string, offset, &raw const (*this).access_guard_);
            }
        }
    }

    #[inline]
    pub unsafe fn HasMore(this: *mut Self) -> bool {
        if (*this).buffer8_ != (*this).end_ {
            return true;
        }
        let mut offset: u32 = 0;
        let string = ConsStringIterator::Next(&raw mut (*this).iter_, &raw mut offset);
        if string.base.is_null() {
            return false;
        }
        String_::VisitFlat_StringCharacterStream(this, string, 0, &raw const (*this).access_guard_);
        true
    }

    #[inline]
    pub unsafe fn VisitOneByteString(this: *mut Self, chars: *const u8, length: i32) {
        (*this).is_one_byte_ = true;
        (*this).buffer8_ = chars;
        (*this).end_ = chars.offset(length as isize);
    }

    #[inline]
    pub unsafe fn VisitTwoByteString(this: *mut Self, chars: *const u16, length: i32) {
        (*this).is_one_byte_ = false;
        *(*this).buffer16_() = chars;
        (*this).end_ = chars.offset(length as isize) as *const u8;
    }

    #[inline]
    pub unsafe fn CountUtf8Bytes(this: *mut Self, n_chars: u32) -> usize {
        let mut utf8_bytes: usize = 0;
        let mut remaining_chars = n_chars;
        let mut last = Utf16::kNoPreviousCharacter as u16;
        while Self::HasMore(this) && {
            let v_1 = remaining_chars;
            remaining_chars = v_1.wrapping_sub(1);
            v_1
        } != 0
        {
            let character = Self::GetNext(this);
            utf8_bytes = utf8_bytes.wrapping_add(Utf8::Length(character as u32, last as i32) as usize);
            last = character;
        }
        utf8_bytes
    }

    #[inline]
    pub unsafe fn WriteUtf8Bytes(this: *mut Self, n_chars: u32, output: *mut i8, output_capacity: usize) -> usize {
        let mut pos: usize = 0;
        let mut remaining_chars = n_chars;
        let mut last = Utf16::kNoPreviousCharacter as u16;
        while Self::HasMore(this) && {
            let v_1 = remaining_chars;
            remaining_chars = v_1.wrapping_sub(1);
            v_1
        } != 0
        {
            let mut character = Self::GetNext(this);
            if character == 0 {
                character = b' ' as u16;
            }
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp =
                CmpLEImpl_u32_usize(Utf8::Length(character as u32, last as i32), output_capacity.wrapping_sub(pos));
            rt::check!(_cmp, V8_Fatal, c"unibrow::Utf8::Length(character, last) <= output_capacity - pos");
            pos = pos.wrapping_add(Utf8::Encode(output.add(pos), character as u32, last as i32, false) as usize);
            last = character;
        }
        pos
    }
}

impl String_ {
    #[inline]
    pub unsafe fn AsArrayIndex(this: *mut Self, index: *mut u32) -> bool {
        let field = Name::raw_hash_field(this as *const Name);
        if Name::ContainsCachedArrayIndex(field) {
            *index = StringHasher::DecodeArrayIndexFromHashField_HashSeed(
                field,
                HashSeed::new_ReadOnlyRoots(
                    ReadOnlyHeap::EarlyGetReadOnlyRoots(Tagged_HeapObject::new_HeapObject_ptr(
                        &raw const (*this).base.base.base,
                    ))
                    .base,
                ),
            );
            return true;
        }
        if Name::IsHashFieldComputed(field) && !Name::IsIntegerIndex(field) {
            return false;
        }
        Self::SlowAsArrayIndex(this, index)
    }

    #[inline]
    pub unsafe fn AsIntegerIndex(this: *mut Self, index: *mut usize) -> bool {
        let field = Name::raw_hash_field(this as *const Name);
        if Name::ContainsCachedArrayIndex(field) {
            *index = StringHasher::DecodeArrayIndexFromHashField_HashSeed(
                field,
                HashSeed::new_ReadOnlyRoots(
                    ReadOnlyHeap::EarlyGetReadOnlyRoots(Tagged_HeapObject::new_HeapObject_ptr(
                        &raw const (*this).base.base.base,
                    ))
                    .base,
                ),
            ) as usize;
            return true;
        }
        if Name::IsHashFieldComputed(field) && !Name::IsIntegerIndex(field) {
            return false;
        }
        Self::SlowAsIntegerIndex(this, index)
    }
}

impl Name {
    // The following methods are defined on the Name class for convenience,
    // but implemented here because they depend on String methods defined
    // in this file.
    #[inline]
    pub unsafe fn IsArrayIndex(this: *mut Self) -> bool {
        let mut index: u32 = 0;
        Self::AsArrayIndex(this, &raw mut index)
    }

    #[inline]
    pub unsafe fn AsArrayIndex(this: *mut Self, index: *mut u32) -> bool {
        Is_String_(&raw const (*this).base.base)
            && String_::AsArrayIndex(Cast_String__Name(this, SourceLocation::CurrentIfDebug()).op_arrow(), index)
    }

    #[inline]
    pub unsafe fn AsIntegerIndex(this: *mut Self, index: *mut usize) -> bool {
        Is_String_(&raw const (*this).base.base)
            && String_::AsIntegerIndex(Cast_String__Name(this, SourceLocation::CurrentIfDebug()).op_arrow(), index)
    }
}

impl SubStringRange {
    #[inline]
    pub unsafe fn new(
        string: Tagged_String_,
        no_gc: *const DisallowGarbageCollection,
        first: i32,
        length: i32,
    ) -> Self {
        Self {
            string_: string,
            first_: first,
            length_: if length == -1 { String_::length(string.op_arrow()) } else { length as u32 } as i32,
            no_gc_: no_gc,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubStringRange_iterator {
    pub content_: String__FlatContent,
    pub offset_: i32,
}

impl SubStringRange_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> u16 {
        String__FlatContent::Get(&raw const (*this).content_, (*this).offset_ as u32)
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool {
        !String__FlatContent::UsesSameString(&raw const (*this).content_, &raw const (*other).content_)
            || (*this).offset_ != (*other).offset_
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).offset_ = (*this).offset_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn new(from: Tagged_String_, offset: i32, no_gc: *const DisallowGarbageCollection) -> Self {
        let mut this = Self { content_: rt::room!(String__FlatContent), offset_: 0 };
        String_::GetFlatContent(&raw mut this.content_, from.op_arrow(), no_gc);
        this.offset_ = offset;
        this
    }
}

impl SubStringRange {
    #[inline]
    pub unsafe fn begin(ret: *mut SubStringRange_iterator, this: *mut Self) {
        *ret = SubStringRange_iterator::new((*this).string_, (*this).first_, (*this).no_gc_);
    }

    #[inline]
    pub unsafe fn end(ret: *mut SubStringRange_iterator, this: *mut Self) {
        *ret =
            SubStringRange_iterator::new((*this).string_, (*this).first_.wrapping_add((*this).length_), (*this).no_gc_);
    }
}

impl SeqOneByteString {
    #[inline]
    pub unsafe fn clear_padding_destructively(this: *mut Self, length: u32) {
        // Ensure we are not killing the map word, which is already set at this point
        rt::memset_inline(
            (this as *mut i8).offset(Self::SizeFor(length as i32) as isize).offset(kObjectAlignment.wrapping_neg())
                as *mut rt::c_void,
            0i32,
            kObjectAlignment as usize,
        );
    }
}

impl SeqTwoByteString {
    #[inline]
    pub unsafe fn clear_padding_destructively(this: *mut Self, length: u32) {
        // Ensure we are not killing the map word, which is already set at this point
        rt::memset_inline(
            (this as *mut i8).offset(Self::SizeFor(length as i32) as isize).offset(kObjectAlignment.wrapping_neg())
                as *mut rt::c_void,
            0i32,
            kObjectAlignment as usize,
        );
    }
}

impl String_ {
    // static
    #[inline]
    pub unsafe fn IsInPlaceInternalizable_Tagged_String_(string: Tagged_String_) -> bool {
        Self::IsInPlaceInternalizable(Map::instance_type(
            HeapObject::map(&raw const (*string.op_arrow()).base.base.base).op_arrow(),
        ))
    }

    // static
    #[inline]
    pub unsafe fn IsInPlaceInternalizable(instance_type: InstanceType) -> bool {
        match instance_type {
            SEQ_TWO_BYTE_STRING_TYPE
            | SEQ_ONE_BYTE_STRING_TYPE
            | SHARED_SEQ_TWO_BYTE_STRING_TYPE
            | SHARED_SEQ_ONE_BYTE_STRING_TYPE
            | EXTERNAL_TWO_BYTE_STRING_TYPE
            | EXTERNAL_ONE_BYTE_STRING_TYPE
            | SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE
            | SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE => true,
            _ => false,
        }
    }

    // static
    #[inline]
    pub unsafe fn IsInPlaceInternalizableExcludingExternal(instance_type: InstanceType) -> bool {
        Self::IsInPlaceInternalizable(instance_type) && !IsExternalString_InstanceType(instance_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqOneByteString_BodyDescriptor {
    pub _empty: u8,
}

impl SeqOneByteString_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: Tagged_Map, raw_object: Tagged_HeapObject) -> i32 {
        SeqOneByteString::AllocatedSize(
            UncheckedCast_SeqOneByteString_HeapObject_Tagged_HeapObject(raw_object).op_arrow(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqTwoByteString_BodyDescriptor {
    pub _empty: u8,
}

impl SeqTwoByteString_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: Tagged_Map, raw_object: Tagged_HeapObject) -> i32 {
        SeqTwoByteString::AllocatedSize(
            UncheckedCast_SeqTwoByteString_HeapObject_Tagged_HeapObject(raw_object).op_arrow(),
        )
    }
}

impl String_ {
    pub unsafe fn SlowShare_DirectHandle(isolate: *mut Isolate, source: DirectHandle_String_) -> DirectHandle_String_ {
        let flat = Self::Flatten_String__DirectHandle(isolate, source, allocation_type::kSharedOld);
        // Do not recursively call Share, so directly compute the sharing strategy for
        // the flat string, which could already be a copy or an existing string from
        // e.g. a shortcut ConsString.
        let mut new_map = MaybeDirectHandle_Map::new();
        match Factory::ComputeSharingStrategyForString(Isolate::factory(isolate), flat, &raw mut new_map) {
            string_transition_strategy::kCopy => {}
            string_transition_strategy::kInPlace => {
                HeapObject::set_map_no_write_barrier(
                    &raw mut (*flat.op_arrow().op_arrow().op_arrow()).base.base.base,
                    isolate,
                    new_map.ToHandleChecked().op_deref(),
                    kRelaxedStore,
                );
                return flat;
            }
            string_transition_strategy::kAlreadyTransitioned => return flat,
            _ => {}
        }
        let length = Self::length(flat.op_arrow().op_arrow().op_arrow());
        if Self::IsOneByteRepresentation(flat.op_arrow().op_arrow().op_arrow()) {
            let copy = DirectHandle_SeqOneByteString::new_SeqOneByteString(
                FactoryBase_Factory::NewRawSharedOneByteString(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    length,
                )
                .ToHandleChecked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            Self::WriteToFlat_u8(
                flat.op_deref(),
                SeqOneByteString::GetChars(copy.op_arrow().op_arrow().op_arrow(), no_gc),
                0,
                length,
            );
            return DirectHandle_String_::new_SeqOneByteString_DirectHandle_SeqOneByteString(copy);
        }
        let copy = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
            FactoryBase_Factory::NewRawSharedTwoByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                length,
            )
            .ToHandleChecked(),
        );
        let no_gc = DisallowGarbageCollection::new();
        Self::WriteToFlat_u16(
            flat.op_deref(),
            SeqTwoByteString::GetChars(copy.op_arrow().op_arrow().op_arrow(), no_gc),
            0,
            length,
        );
        DirectHandle_String_::new_SeqTwoByteString_DirectHandle_SeqTwoByteString(copy)
    }

    pub unsafe fn SlowShare_Handle(isolate: *mut Isolate, source: Handle_String_) -> Handle_String_ {
        let flat = Self::Flatten_String__Handle(isolate, source, allocation_type::kSharedOld);
        // Do not recursively call Share, so directly compute the sharing strategy for
        // the flat string, which could already be a copy or an existing string from
        // e.g. a shortcut ConsString.
        let mut new_map = MaybeDirectHandle_Map::new();
        match Factory::ComputeSharingStrategyForString(
            Isolate::factory(isolate),
            DirectHandle_String_::new_String_(flat),
            &raw mut new_map,
        ) {
            string_transition_strategy::kCopy => {}
            string_transition_strategy::kInPlace => {
                HeapObject::set_map_no_write_barrier(
                    &raw mut (*flat.op_arrow().op_arrow()).base.base.base,
                    isolate,
                    new_map.ToHandleChecked().op_deref(),
                    kRelaxedStore,
                );
                return flat;
            }
            string_transition_strategy::kAlreadyTransitioned => return flat,
            _ => {}
        }
        let length = Self::length(flat.op_arrow().op_arrow());
        if Self::IsOneByteRepresentation(flat.op_arrow().op_arrow()) {
            let copy: Handle_SeqOneByteString = FactoryBase_Factory::NewRawSharedOneByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                length,
            )
            .ToHandleChecked();
            let no_gc = DisallowGarbageCollection::new();
            Self::WriteToFlat_u8(
                flat.op_deref(),
                SeqOneByteString::GetChars(copy.op_arrow().op_arrow(), no_gc),
                0,
                length,
            );
            return Handle_String_::new_SeqOneByteString(copy);
        }
        let copy: Handle_SeqTwoByteString = FactoryBase_Factory::NewRawSharedTwoByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            length,
        )
        .ToHandleChecked();
        let no_gc = DisallowGarbageCollection::new();
        Self::WriteToFlat_u16(
            flat.op_deref(),
            SeqTwoByteString::GetChars(copy.op_arrow().op_arrow(), no_gc),
            0,
            length,
        );
        Handle_String_::new_SeqTwoByteString(copy)
    }
}

pub unsafe fn MigrateExternalString(isolate: *mut Isolate, string: Tagged_String_, internalized: Tagged_String_) {
    let from_wrapper = ExternalString::resource_wrapper(
        Cast_ExternalString_String__Tagged(string, SourceLocation::CurrentIfDebug()).op_arrow(),
        isolate,
    );
    let mut to = Tagged_ExternalString::new();
    if !TryCast_ExternalString_String__Tagged(internalized, &raw mut to) {
        // Duped into an existing non-external string.
        return;
    }
    if !ExternalString::resource_wrapper(to.op_arrow(), isolate).is_null() {
        // Duped into an existing external string.
        return;
    }
    // |internalized| is a new copy of |string|; hand over the wrapper.
    ExternalString::SetResourceWrapper(to.op_arrow(), isolate, from_wrapper);
}

impl ExternalString {
    pub unsafe fn InitPointerTableFieldsDuringExternalization(
        this: *mut Self,
        new_map: Tagged_Map,
        isolate: *mut Isolate,
    ) {
        CppHeapPointerMember::SetupLazilyInitialized(&raw mut (*this).base.resource_);
        let is_uncached: bool =
            (Map::instance_type(new_map.op_arrow()) as u32 & kUncachedExternalStringMask) == kUncachedExternalStringTag;
        if !is_uncached {
            ExternalPointerMember_1_1::Init(
                &raw mut (*this).resource_data_,
                HeapObject::address(&raw const (*this).base.base.base.base.base),
                IsolateForSandbox::new_Isolate(isolate),
                kNullAddress,
            );
        }
    }
}

impl String_ {
    pub unsafe fn MakeThin_Isolate(this: *mut Self, isolate: *mut Isolate, internalized: Tagged_InternalizedString) {
        let no_gc = DisallowGarbageCollection::new();
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"MakeThinString".as_ptr(), __size_: 14 },
        );
        let initial_map = HeapObject::map_AcquireLoadTag(&raw const (*this).base.base.base, kAcquireLoad);
        let initial_shape = StringShape::new(initial_map);
        let mut may_contain_recorded_slots: bool = initial_shape.IsIndirect();
        // Recorded slots never live on young-generation pages, so for a young string
        // there is nothing to remove. Checking that here lets
        // Heap::NotifyObjectSizeChange() skip its call to
        // Heap::ClearRecordedSlotRange() for a sizable fraction of all transitions: a
        // freshly built cons or sliced string that gets internalized has often never
        // been promoted.
        if may_contain_recorded_slots
            && HeapLayout::InYoungGeneration_Tagged_HeapObject(Tagged_String_::new_String__ptr(this).base)
        {
            may_contain_recorded_slots = false;
        }
        let old_size = HeapObject::SizeFromMap(&raw const (*this).base.base.base, initial_map);
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let target_map =
            Tagged_Map::new_ReadOnly_Map(if Self::IsOneByteRepresentation(internalized.op_arrow() as *const Self) {
                roots.thin_one_byte_string_map()
            } else {
                roots.thin_two_byte_string_map()
            });
        if initial_shape.IsExternal() {
            // Notify GC about the layout change before the transition to avoid
            // concurrent marking from observing any in-between state (e.g.
            // ExternalString map where the resource_ field is overwritten with a
            // tagged pointer).
            // ExternalString -> ThinString transitions can only happen on the
            // main-thread.
            Heap::NotifyObjectLayoutChange(
                Isolate::heap(Isolate::AsIsolate(isolate)),
                Tagged_String_::new_String__ptr(this).base,
                &raw const no_gc,
                InvalidateRecordedSlots::new(true),
                InvalidateExternalPointerSlots::new(true),
                size_of::<ThinString>() as i32,
            );
            MigrateExternalString(
                Isolate::AsIsolate(isolate),
                Tagged_String_::new_String__ptr(this),
                Tagged_String_::new_InternalizedString(internalized),
            );
        }
        // Update actual first and then do release store on the map word. This ensures
        // that the concurrent marker will read the pointer when visiting a
        // ThinString.
        let thin = UncheckedCast_ThinString_String_(Tagged_String_::new_String__ptr(this));
        ThinString::set_actual(thin.op_arrow(), internalized, UPDATE_WRITE_BARRIER);
        let size_delta: i32 = old_size.wrapping_sub(size_of::<ThinString>() as i32);
        if size_delta != 0 {
            if !HeapLayout::InAnyLargeSpace(thin.base) {
                Heap::NotifyObjectSizeChange(
                    Isolate::heap(isolate),
                    thin.base,
                    old_size,
                    size_of::<ThinString>() as i32,
                    if may_contain_recorded_slots {
                        ClearRecordedSlots::new(true)
                    } else {
                        ClearRecordedSlots::new(false)
                    },
                );
            }
        }
        if initial_shape.IsExternal() {
            HeapObject::set_map_Isolate(&raw mut (*this).base.base.base, isolate, target_map, kReleaseStore);
        } else {
            HeapObject::set_map_safe_transition_Isolate(
                &raw mut (*this).base.base.base,
                isolate,
                target_map,
                kReleaseStore,
            );
        }
    }

    pub unsafe fn MakeThin_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        internalized: Tagged_InternalizedString,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"MakeThinString".as_ptr(), __size_: 14 },
        );
        let initial_map = HeapObject::map_AcquireLoadTag(&raw const (*this).base.base.base, kAcquireLoad);
        let initial_shape = StringShape::new(initial_map);
        let mut may_contain_recorded_slots: bool = initial_shape.IsIndirect();
        // Recorded slots never live on young-generation pages, so for a young string
        // there is nothing to remove. Checking that here lets
        // Heap::NotifyObjectSizeChange() skip its call to
        // Heap::ClearRecordedSlotRange() for a sizable fraction of all transitions: a
        // freshly built cons or sliced string that gets internalized has often never
        // been promoted.
        if may_contain_recorded_slots
            && HeapLayout::InYoungGeneration_Tagged_HeapObject(Tagged_String_::new_String__ptr(this).base)
        {
            may_contain_recorded_slots = false;
        }
        let old_size = HeapObject::SizeFromMap(&raw const (*this).base.base.base, initial_map);
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let target_map =
            Tagged_Map::new_ReadOnly_Map(if Self::IsOneByteRepresentation(internalized.op_arrow() as *const Self) {
                roots.thin_one_byte_string_map()
            } else {
                roots.thin_two_byte_string_map()
            });
        if initial_shape.IsExternal() {
            // Notify GC about the layout change before the transition to avoid
            // concurrent marking from observing any in-between state (e.g.
            // ExternalString map where the resource_ field is overwritten with a
            // tagged pointer).
            // ExternalString -> ThinString transitions can only happen on the
            // main-thread.
            Heap::NotifyObjectLayoutChange(
                Isolate::heap(LocalIsolate::AsIsolate(isolate)),
                Tagged_String_::new_String__ptr(this).base,
                &raw const no_gc,
                InvalidateRecordedSlots::new(true),
                InvalidateExternalPointerSlots::new(true),
                size_of::<ThinString>() as i32,
            );
            MigrateExternalString(
                LocalIsolate::AsIsolate(isolate),
                Tagged_String_::new_String__ptr(this),
                Tagged_String_::new_InternalizedString(internalized),
            );
        }
        // Update actual first and then do release store on the map word. This ensures
        // that the concurrent marker will read the pointer when visiting a
        // ThinString.
        let thin = UncheckedCast_ThinString_String_(Tagged_String_::new_String__ptr(this));
        ThinString::set_actual(thin.op_arrow(), internalized, UPDATE_WRITE_BARRIER);
        let size_delta: i32 = old_size.wrapping_sub(size_of::<ThinString>() as i32);
        if size_delta != 0 {
            if !HeapLayout::InAnyLargeSpace(thin.base) {
                LocalHeap::NotifyObjectSizeChange(
                    LocalIsolate::heap(isolate),
                    thin.base,
                    old_size,
                    size_of::<ThinString>() as i32,
                    if may_contain_recorded_slots {
                        ClearRecordedSlots::new(true)
                    } else {
                        ClearRecordedSlots::new(false)
                    },
                );
            }
        }
        if initial_shape.IsExternal() {
            HeapObject::set_map_LocalIsolate(&raw mut (*this).base.base.base, isolate, target_map, kReleaseStore);
        } else {
            HeapObject::set_map_safe_transition_LocalIsolate(
                &raw mut (*this).base.base.base,
                isolate,
                target_map,
                kReleaseStore,
            );
        }
    }

    pub unsafe fn MarkForExternalizationDuringGC_ExternalOneByteStringResource(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut String__ExternalOneByteStringResource,
    ) -> bool {
        let mut raw_hash = Name::raw_hash_field_AcquireLoadTag(this as *const Name, kAcquireLoad);
        if Name::IsExternalForwardingIndex(raw_hash) {
            return false;
        }
        if Name::IsInternalizedForwardingIndex(raw_hash) {
            let forwarding_index = BitField_u32_4_28::decode(raw_hash) as i32;
            if !StringForwardingTable::TryUpdateExternalResource_ExternalOneByteStringResource(
                Isolate::string_forwarding_table(isolate),
                forwarding_index,
                resource,
            ) {
                // The external resource was concurrently updated by another thread.
                return false;
            }
            String__ExternalStringResourceBase::Unaccount(
                resource as *mut String__ExternalStringResourceBase,
                isolate as *mut crate::include::v8_isolate::Isolate,
            );
            raw_hash = BitField_bool_3_1::update(raw_hash, true);
            Name::set_raw_hash_field_ReleaseStoreTag(this as *mut Name, raw_hash, kReleaseStore);
            return true;
        }
        // We need to store the hash in the forwarding table, as all non-external
        // shared strings are in-place internalizable. In case the string gets
        // internalized, we have to ensure that we can get the hash from the
        // forwarding table to satisfy the invariant that all internalized strings
        // have a computed hash value.
        if !Name::IsHashFieldComputed(raw_hash) {
            raw_hash = Name::EnsureRawHash(this as *mut Name);
        }
        String__ExternalStringResourceBase::Unaccount(
            resource as *mut String__ExternalStringResourceBase,
            isolate as *mut crate::include::v8_isolate::Isolate,
        );
        let forwarding_index = StringForwardingTable::AddExternalResourceAndHash_ExternalOneByteStringResource(
            Isolate::string_forwarding_table(isolate),
            Tagged_String_::new_String__ptr(this),
            resource,
            raw_hash,
        );
        Name::set_raw_hash_field_ReleaseStoreTag(
            this as *mut Name,
            Name::CreateExternalForwardingIndex(forwarding_index as u32),
            kReleaseStore,
        );
        true
    }

    pub unsafe fn MarkForExternalizationDuringGC_ExternalStringResource(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut String__ExternalStringResource,
    ) -> bool {
        let mut raw_hash = Name::raw_hash_field_AcquireLoadTag(this as *const Name, kAcquireLoad);
        if Name::IsExternalForwardingIndex(raw_hash) {
            return false;
        }
        if Name::IsInternalizedForwardingIndex(raw_hash) {
            let forwarding_index = BitField_u32_4_28::decode(raw_hash) as i32;
            if !StringForwardingTable::TryUpdateExternalResource_ExternalStringResource(
                Isolate::string_forwarding_table(isolate),
                forwarding_index,
                resource,
            ) {
                // The external resource was concurrently updated by another thread.
                return false;
            }
            String__ExternalStringResourceBase::Unaccount(
                resource as *mut String__ExternalStringResourceBase,
                isolate as *mut crate::include::v8_isolate::Isolate,
            );
            raw_hash = BitField_bool_3_1::update(raw_hash, true);
            Name::set_raw_hash_field_ReleaseStoreTag(this as *mut Name, raw_hash, kReleaseStore);
            return true;
        }
        // We need to store the hash in the forwarding table, as all non-external
        // shared strings are in-place internalizable. In case the string gets
        // internalized, we have to ensure that we can get the hash from the
        // forwarding table to satisfy the invariant that all internalized strings
        // have a computed hash value.
        if !Name::IsHashFieldComputed(raw_hash) {
            raw_hash = Name::EnsureRawHash(this as *mut Name);
        }
        String__ExternalStringResourceBase::Unaccount(
            resource as *mut String__ExternalStringResourceBase,
            isolate as *mut crate::include::v8_isolate::Isolate,
        );
        let forwarding_index = StringForwardingTable::AddExternalResourceAndHash_ExternalStringResource(
            Isolate::string_forwarding_table(isolate),
            Tagged_String_::new_String__ptr(this),
            resource,
            raw_hash,
        );
        Name::set_raw_hash_field_ReleaseStoreTag(
            this as *mut Name,
            Name::CreateExternalForwardingIndex(forwarding_index as u32),
            kReleaseStore,
        );
        true
    }
}

pub unsafe fn ComputeExternalStringMap_0(isolate: *mut Isolate, string: Tagged_String_, size: i32) -> Tagged_Map {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let shape = StringShape::new_Tagged_String_(string);
    let is_internalized: bool = shape.IsInternalized();
    let is_shared: bool = shape.IsShared();
    if size < size_of::<ExternalString>() as i32 {
        if is_internalized {
            Tagged_Map::new_ReadOnly_Map(roots.uncached_external_internalized_two_byte_string_map())
        } else {
            Tagged_Map::new_ReadOnly_Map(if is_shared {
                roots.shared_uncached_external_two_byte_string_map()
            } else {
                roots.uncached_external_two_byte_string_map()
            })
        }
    } else if is_internalized {
        Tagged_Map::new_ReadOnly_Map(roots.external_internalized_two_byte_string_map())
    } else {
        Tagged_Map::new_ReadOnly_Map(if is_shared {
            roots.shared_external_two_byte_string_map()
        } else {
            roots.external_two_byte_string_map()
        })
    }
}

pub unsafe fn ComputeExternalStringMap_1(isolate: *mut Isolate, string: Tagged_String_, size: i32) -> Tagged_Map {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let shape = StringShape::new_Tagged_String_(string);
    let is_internalized: bool = shape.IsInternalized();
    let is_shared: bool = shape.IsShared();
    if size < size_of::<ExternalString>() as i32 {
        if is_internalized {
            Tagged_Map::new_ReadOnly_Map(roots.uncached_external_internalized_one_byte_string_map())
        } else {
            Tagged_Map::new_ReadOnly_Map(if is_shared {
                roots.shared_uncached_external_one_byte_string_map()
            } else {
                roots.uncached_external_one_byte_string_map()
            })
        }
    } else if is_internalized {
        Tagged_Map::new_ReadOnly_Map(roots.external_internalized_one_byte_string_map())
    } else {
        Tagged_Map::new_ReadOnly_Map(if is_shared {
            roots.shared_external_one_byte_string_map()
        } else {
            roots.external_one_byte_string_map()
        })
    }
}

impl String_ {
    // TODO(crbug.com/40096219): Unreachable, see SupportsExternalization().
    pub unsafe fn MakeExternalDuringGC_ExternalOneByteStringResource(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut String__ExternalOneByteStringResource,
    ) {
        let size = HeapObject::Size(&raw const (*this).base.base.base);
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = ComputeExternalStringMap_1(isolate, Tagged_String_::new_String__ptr(this), size);
        // Byte size of the external String object.
        let new_size = HeapObject::SizeFromMap(&raw const (*this).base.base.base, new_map);
        if !HeapLayout::InAnyLargeSpace(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base)) {
            Heap::NotifyObjectSizeChange(
                Isolate::heap(isolate),
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                size,
                new_size,
                ClearRecordedSlots::new(false),
            );
        }
        // The pointer table slots must be initialized before the new map is
        // installed. Otherwise, a GC marking thread may see the new map before the
        // slots are initialized and attempt to mark the (invalid) table entries as
        // alive.
        ExternalString::InitPointerTableFieldsDuringExternalization(this as *mut ExternalString, new_map, isolate);
        // This is run during GC when no sweeping is running, so updating the map can
        // be relaxed.
        HeapObject::set_map_no_write_barrier(&raw mut (*this).base.base.base, isolate, new_map, kRelaxedStore);
        let wrapper = ExternalStringResourceWrapper::New(isolate);
        ExternalStringResourceWrapper::SetResource(wrapper, resource as *mut String__ExternalStringResourceBase);
        let self_ = Cast_ExternalOneByteString_String_(this, SourceLocation::CurrentIfDebug());
        ExternalString::SetResourceWrapper(self_.op_arrow() as *mut ExternalString, isolate, wrapper);
        Heap::RegisterExternalString(Isolate::heap(isolate), Tagged_String_::new_String__ptr(this));
    }

    pub unsafe fn MakeExternalDuringGC_ExternalStringResource(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut String__ExternalStringResource,
    ) {
        let size = HeapObject::Size(&raw const (*this).base.base.base);
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = ComputeExternalStringMap_0(isolate, Tagged_String_::new_String__ptr(this), size);
        // Byte size of the external String object.
        let new_size = HeapObject::SizeFromMap(&raw const (*this).base.base.base, new_map);
        if !HeapLayout::InAnyLargeSpace(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base)) {
            Heap::NotifyObjectSizeChange(
                Isolate::heap(isolate),
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                size,
                new_size,
                ClearRecordedSlots::new(false),
            );
        }
        // The pointer table slots must be initialized before the new map is
        // installed. Otherwise, a GC marking thread may see the new map before the
        // slots are initialized and attempt to mark the (invalid) table entries as
        // alive.
        ExternalString::InitPointerTableFieldsDuringExternalization(this as *mut ExternalString, new_map, isolate);
        // This is run during GC when no sweeping is running, so updating the map can
        // be relaxed.
        HeapObject::set_map_no_write_barrier(&raw mut (*this).base.base.base, isolate, new_map, kRelaxedStore);
        let wrapper = ExternalStringResourceWrapper::New(isolate);
        ExternalStringResourceWrapper::SetResource(wrapper, resource as *mut String__ExternalStringResourceBase);
        let self_ = Cast_ExternalTwoByteString_String_(this, SourceLocation::CurrentIfDebug());
        ExternalString::SetResourceWrapper(self_.op_arrow() as *mut ExternalString, isolate, wrapper);
        Heap::RegisterExternalString(Isolate::heap(isolate), Tagged_String_::new_String__ptr(this));
    }

    // static
    pub unsafe fn MakeExternal(
        isolate: *mut Isolate,
        string: DirectHandle_String_,
        resource: *mut String__ExternalStringResource,
    ) -> bool {
        // The wrapper is allocated up front, as this may trigger a GC, which isn't
        // allowed anymore once the transition starts. It takes over the resource only
        // if the transition happens.
        let wrapper = ExternalStringResourceWrapper::New(isolate);
        Self::MakeExternalWithWrapper(string.op_arrow().op_arrow().op_arrow(), isolate, resource, wrapper)
    }

    // static
    pub unsafe fn MakeExternal_ExternalOneByteStringResource_ptr(
        isolate: *mut Isolate,
        string: DirectHandle_String_,
        resource: *mut String__ExternalOneByteStringResource,
    ) -> bool {
        // See above.
        let wrapper = ExternalStringResourceWrapper::New(isolate);
        Self::MakeExternalWithWrapper_ExternalOneByteStringResource_ptr(
            string.op_arrow().op_arrow().op_arrow(),
            isolate,
            resource,
            wrapper,
        )
    }

    pub unsafe fn MakeExternalWithWrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut String__ExternalStringResource,
        wrapper: *mut ExternalStringResourceWrapper,
    ) -> bool {
        // Disallow garbage collection to avoid possible GC vs string access deadlock.
        let no_gc = DisallowGarbageCollection::new();
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"MakeExternalTwoByteString".as_ptr(), __size_: 25 },
        );
        let size = HeapObject::Size(&raw const (*this).base.base.base);
        // Abort if size does not allow in-place conversion.
        if size < size_of::<UncachedExternalString>() as i32 {
            return false;
        }
        // Read-only strings cannot be made external, since that would mutate the
        // string.
        if HeapLayout::InReadOnlySpace(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base)) {
            return false;
        }
        if Self::IsShared(this) {
            return Self::MarkForExternalizationDuringGC_ExternalStringResource(this, isolate, resource);
        }
        let is_internalized = Is_InternalizedString(&raw const (*this).base.base.base);
        let has_pointers: bool = StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)).IsIndirect();
        let mut mutex_guard = rt::room!(MutexGuardIf);
        MutexGuardIf::ctor(&raw mut mutex_guard, Isolate::internalized_string_access(isolate), is_internalized);
        let _mutex_guard = rt::guard(&raw mut mutex_guard);
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = ComputeExternalStringMap_0(isolate, Tagged_String_::new_String__ptr(this), size);
        // Byte size of the external String object.
        let new_size = HeapObject::SizeFromMap(&raw const (*this).base.base.base, new_map);
        if has_pointers {
            Heap::NotifyObjectLayoutChange(
                Isolate::heap(isolate),
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                &raw const no_gc,
                InvalidateRecordedSlots::new(true),
                InvalidateExternalPointerSlots::new(false),
                new_size,
            );
        }
        if !HeapLayout::InAnyLargeSpace(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base)) {
            Heap::NotifyObjectSizeChange(
                Isolate::heap(isolate),
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                size,
                new_size,
                if has_pointers { ClearRecordedSlots::new(true) } else { ClearRecordedSlots::new(false) },
            );
        }
        // The pointer table slots must be initialized before the new map is
        // installed. Otherwise, a GC marking thread may see the new map before the
        // slots are initialized and attempt to mark the (invalid) table entries as
        // alive.
        ExternalString::InitPointerTableFieldsDuringExternalization(this as *mut ExternalString, new_map, isolate);
        // We are storing the new map using release store after creating a filler in
        // the NotifyObjectSizeChange call for the left-over space to avoid races with
        // the sweeper thread.
        HeapObject::set_map_Isolate(&raw mut (*this).base.base.base, isolate, new_map, kReleaseStore);
        let self_ = Cast_ExternalTwoByteString_String_(this, SourceLocation::CurrentIfDebug());
        ExternalStringResourceWrapper::SetResource(wrapper, resource as *mut String__ExternalStringResourceBase);
        ExternalString::SetResourceWrapper(self_.op_arrow() as *mut ExternalString, isolate, wrapper);
        Heap::RegisterExternalString(Isolate::heap(isolate), Tagged_String_::new_String__ptr(this));
        // Force regeneration of the hash value.
        if is_internalized {
            Name::EnsureHash(&raw mut (*self_.op_arrow()).base.base.base.base);
        }
        true
    }

    pub unsafe fn MakeExternalWithWrapper_ExternalOneByteStringResource_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut String__ExternalOneByteStringResource,
        wrapper: *mut ExternalStringResourceWrapper,
    ) -> bool {
        // Disallow garbage collection to avoid possible GC vs string access deadlock.
        let no_gc = DisallowGarbageCollection::new();
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"MakeExternalOneByteString".as_ptr(), __size_: 25 },
        );
        let size = HeapObject::Size(&raw const (*this).base.base.base);
        // Abort if size does not allow in-place conversion.
        if size < size_of::<UncachedExternalString>() as i32 {
            return false;
        }
        // Read-only strings cannot be made external, since that would mutate the
        // string.
        if HeapLayout::InReadOnlySpace(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base)) {
            return false;
        }
        if Self::IsShared(this) {
            return Self::MarkForExternalizationDuringGC_ExternalOneByteStringResource(this, isolate, resource);
        }
        let is_internalized = Is_InternalizedString(&raw const (*this).base.base.base);
        let has_pointers: bool = StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this)).IsIndirect();
        let mut mutex_guard = rt::room!(MutexGuardIf);
        MutexGuardIf::ctor(&raw mut mutex_guard, Isolate::internalized_string_access(isolate), is_internalized);
        let _mutex_guard = rt::guard(&raw mut mutex_guard);
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = ComputeExternalStringMap_1(isolate, Tagged_String_::new_String__ptr(this), size);
        if !HeapLayout::InAnyLargeSpace(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base)) {
            // Byte size of the external String object.
            let new_size = HeapObject::SizeFromMap(&raw const (*this).base.base.base, new_map);
            if has_pointers {
                Heap::NotifyObjectLayoutChange(
                    Isolate::heap(isolate),
                    Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                    &raw const no_gc,
                    InvalidateRecordedSlots::new(true),
                    InvalidateExternalPointerSlots::new(false),
                    new_size,
                );
            }
            Heap::NotifyObjectSizeChange(
                Isolate::heap(isolate),
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                size,
                new_size,
                if has_pointers { ClearRecordedSlots::new(true) } else { ClearRecordedSlots::new(false) },
            );
        }
        // The pointer table slots must be initialized before the new map is
        // installed. Otherwise, a GC marking thread may see the new map before the
        // slots are initialized and attempt to mark the (invalid) table entries as
        // alive.
        ExternalString::InitPointerTableFieldsDuringExternalization(this as *mut ExternalString, new_map, isolate);
        // We are storing the new map using release store after creating a filler in
        // the NotifyObjectSizeChange call for the left-over space to avoid races with
        // the sweeper thread.
        HeapObject::set_map_Isolate(&raw mut (*this).base.base.base, isolate, new_map, kReleaseStore);
        let self_ = Cast_ExternalOneByteString_String_(this, SourceLocation::CurrentIfDebug());
        ExternalStringResourceWrapper::SetResource(wrapper, resource as *mut String__ExternalStringResourceBase);
        ExternalString::SetResourceWrapper(self_.op_arrow() as *mut ExternalString, isolate, wrapper);
        Heap::RegisterExternalString(Isolate::heap(isolate), Tagged_String_::new_String__ptr(this));
        // Force regeneration of the hash value.
        if is_internalized {
            Name::EnsureHash(&raw mut (*self_.op_arrow()).base.base.base.base);
        }
        true
    }

    pub unsafe fn SupportsExternalization(
        this: *mut Self,
        encoding: crate::include::v8_primitive::String__Encoding,
    ) -> bool {
        if Is_ThinString(&raw const (*this).base.base.base) {
            return Self::SupportsExternalization(
                ThinString::actual(Cast_ThinString_String_(this, SourceLocation::CurrentIfDebug()).op_arrow())
                    .op_arrow() as *mut Self,
                encoding,
            );
        }
        // RO_SPACE strings cannot be externalized.
        if HeapLayout::InReadOnlySpace(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base)) {
            return false;
        }
        let shape = StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this));
        // Already an external string.
        if shape.IsExternal() {
            return false;
        }
        // Only strings in old space can be externalized.
        if HeapLayout::InYoungGeneration_Tagged_HeapObject(Tagged_String_::new_String__ptr(this).base) {
            return false;
        }
        let page = MemoryChunk::MetadataNoIsolateCheck(MemoryChunk::FromHeapObject_String_(
            Tagged_String_::new_String__ptr(this),
        ));
        if BasePage::is_writable_shared(page) {
            return false;
        }
        if Isolate::is_executing_api_interrupt(Isolate::FromHeap(BasePage::heap(page))) {
            // Disallow externalizing strings during API interrupts. In-place
            // externalization shrinks SeqStrings and changes their representation,
            // which would invalidate cached StringPrepareForGetCodeUnit pointers in
            // compiled Wasm loops.
            return false;
        }
        // Encoding changes are not supported.
        (shape.IsOneByte() as u32) << 3 == encoding
    }

    pub unsafe fn PrefixForDebugPrint(this: *const Self) -> *const i8 {
        let shape = StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this));
        if Self::IsTwoByteRepresentation(this) {
            if shape.IsInternalized() {
                c"u#".as_ptr()
            } else if shape.IsCons() {
                c"uc\"".as_ptr()
            } else if shape.IsThin() {
                c"u>\"".as_ptr()
            } else if shape.IsExternal() {
                c"ue\"".as_ptr()
            } else {
                c"u\"".as_ptr()
            }
        } else if shape.IsInternalized() {
            c"#".as_ptr()
        } else if shape.IsCons() {
            c"c\"".as_ptr()
        } else if shape.IsThin() {
            c">\"".as_ptr()
        } else if shape.IsExternal() {
            c"e\"".as_ptr()
        } else {
            c"\"".as_ptr()
        }
    }

    pub unsafe fn SuffixForDebugPrint(this: *const Self) -> *const i8 {
        let shape = StringShape::new_Tagged_String_(Tagged_String_::new_String__ptr(this));
        if shape.IsInternalized() {
            return rt::EMPTY.as_ptr();
        }
        c"\"".as_ptr()
    }

    pub unsafe fn StringShortPrint(this: *mut Self, accumulator: *mut StringStream) {
        let len = Self::length(this);
        StringStream::Add_u32(accumulator, string_view { __data_: c"<String[%u]: ".as_ptr(), __size_: 13 }, len);
        StringStream::Add(accumulator, string_view::__Cr_new_i8_ptr_1bb49(Self::PrefixForDebugPrint(this)));
        if len > Self::kMaxShortPrintLength {
            StringStream::Add(accumulator, string_view { __data_: c"...<truncated>>".as_ptr(), __size_: 15 });
            StringStream::Add(accumulator, string_view::__Cr_new_i8_ptr_1bb49(Self::SuffixForDebugPrint(this)));
            StringStream::Put(accumulator, b'>' as i8);
            return;
        }
        Self::PrintUC16_StringStream_ptr(this, accumulator, 0, len as i32);
        StringStream::Add(accumulator, string_view::__Cr_new_i8_ptr_1bb49(Self::SuffixForDebugPrint(this)));
        StringStream::Put(accumulator, b'>' as i8);
    }

    pub unsafe fn PrintUC16(this: *mut Self, os: *mut ostream, start: i32, mut end: i32) {
        if end < 0 {
            end = Self::length(this) as i32;
        }
        rt::large!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, Tagged_String_::new_String__ptr(this), start as u32);
        let _stream = rt::guard(stream);
        let mut i = start;
        while i < end && StringCharacterStream::HasMore(stream) {
            op_shl_AsUC16_ref(os, &AsUC16::new(StringCharacterStream::GetNext(stream)));
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn PrintUC16_StringStream_ptr(
        this: *mut Self,
        accumulator: *mut StringStream,
        start: i32,
        mut end: i32,
    ) {
        if end < 0 {
            end = Self::length(this) as i32;
        }
        rt::large!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, Tagged_String_::new_String__ptr(this), start as u32);
        let _stream = rt::guard(stream);
        let mut i = start;
        while i < end && StringCharacterStream::HasMore(stream) {
            let c = StringCharacterStream::GetNext(stream);
            if c == b'\n' as u16 {
                StringStream::Add(accumulator, string_view { __data_: c"\\n".as_ptr(), __size_: 2 });
            } else if c == 13 {
                StringStream::Add(accumulator, string_view { __data_: c"\\r".as_ptr(), __size_: 2 });
            } else if c == 92 {
                StringStream::Add(accumulator, string_view { __data_: c"\\\\".as_ptr(), __size_: 2 });
            } else if isprint(c as i32) == 0 {
                StringStream::Add_u16(accumulator, string_view { __data_: c"\\x%02x".as_ptr(), __size_: 6 }, c);
            } else {
                StringStream::Put(accumulator, c as i8);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn ToArrayIndex(addr: usize) -> i32 {
        let key = Tagged_String_::new_usize(addr);
        let mut index: u32 = 0;
        if !Self::AsArrayIndex(key.op_arrow(), &raw mut index) {
            return -1;
        }
        if index <= 2147483647 {
            return index as i32;
        }
        -1
    }

    // static
    pub unsafe fn ToNumber_DirectHandle(isolate: *mut Isolate, subject: DirectHandle_String_) -> DirectHandle_Number {
        DirectHandle_Number::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            StringToDouble_Isolate_ptr(isolate, subject, ALLOW_NON_DECIMAL_PREFIX, 0.0),
        ))
    }

    pub unsafe fn ToNumber_Handle(isolate: *mut Isolate, subject: Handle_String_) -> Handle_Number {
        FactoryBase_Factory::NewNumber_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            StringToDouble_Isolate_ptr(
                isolate,
                DirectHandle_String_::new_String_(subject),
                ALLOW_NON_DECIMAL_PREFIX,
                0.0,
            ),
        )
    }

    pub unsafe fn SlowGetFlatContent(
        ret: *mut String__FlatContent,
        this: *mut Self,
        no_gc: *const DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        let mut string = Tagged_String_::new_String__ptr(this);
        let mut shape = StringShape::new_Tagged_String_(string);
        let mut offset: u32 = 0;
        // Extract cons- and sliced strings.
        if shape.IsCons() {
            let cons = Cast_ConsString_String__Tagged(string, SourceLocation::CurrentIfDebug());
            if !ConsString::IsFlat(cons.op_arrow()) {
                *ret = String__FlatContent::new(no_gc);
                return;
            }
            string = ConsString::first(cons.op_arrow());
            shape = StringShape::new_Tagged_String_(string);
        } else if shape.IsSliced() {
            let slice = Cast_SlicedString_String__Tagged(string, SourceLocation::CurrentIfDebug());
            offset = SlicedString::offset(slice.op_arrow()) as u32;
            string = SlicedString::parent(slice.op_arrow());
            shape = StringShape::new_Tagged_String_(string);
        }
        // Extract thin strings.
        if shape.IsThin() {
            let thin = Cast_ThinString_String__Tagged(string, SourceLocation::CurrentIfDebug());
            Tagged_String_::op_assign_InternalizedString(&raw mut string, ThinString::actual(thin.op_arrow()));
            shape = StringShape::new_Tagged_String_(string);
        }
        *ret = {
            rt::temp!(t_1, optional_FlatContent);
            Self::TryGetFlatContentFromDirectString(t_1.p(), no_gc, string, offset, Self::length(this), access_guard);
            *optional_FlatContent::__Cr_value_f81c7(t_1.live())
        };
    }

    pub unsafe fn ToCString_u32(
        this: *mut Self,
        offset: u32,
        length: u32,
        length_return: *mut usize,
    ) -> unique_ptr_i8_array {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_u32_u32(length, Self::kMaxLength);
        rt::check!(_cmp, V8_Fatal, c"length <= String::kMaxLength");
        rt::large!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, Tagged_String_::new_String__ptr(this), offset);
        let _stream = rt::guard(stream);
        // First, compute the required size of the output buffer.
        let utf8_bytes = StringCharacterStream::CountUtf8Bytes(stream, length);
        if !length_return.is_null() {
            *length_return = utf8_bytes;
        }
        // Second, allocate the output buffer.
        let capacity: usize = utf8_bytes.wrapping_add(1);
        let result = NewArray_i8(capacity);
        // Third, encode the string into the output buffer.
        StringCharacterStream::Reset(stream, Tagged_String_::new_String__ptr(this), offset);
        let pos = StringCharacterStream::WriteUtf8Bytes(stream, length, result, utf8_bytes);
        *result.add(pos) = 0;
        unique_ptr_i8_array::new_i8_ptr_496f(result)
    }

    pub unsafe fn ToCString(this: *mut Self, length_return: *mut usize) -> unique_ptr_i8_array {
        Self::ToCString_u32(this, 0, Self::length(this), length_return)
    }

    pub unsafe fn ToStdString(ret: *mut string, this: *mut Self) {
        let length = Self::length(this);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_u32_u32(length, Self::kMaxLength);
        rt::check!(_cmp, V8_Fatal, c"length <= String::kMaxLength");
        rt::large!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, Tagged_String_::new_String__ptr(this), 0);
        let _stream = rt::guard(stream);
        let utf8_bytes = StringCharacterStream::CountUtf8Bytes(stream, length);
        string::ctor(ret);
        let _result = rt::guard(ret);
        string::resize(ret, utf8_bytes);
        StringCharacterStream::Reset(stream, Tagged_String_::new_String__ptr(this), 0);
        StringCharacterStream::WriteUtf8Bytes(stream, length, string::data(ret), utf8_bytes);
        _result.forget();
    }

    // static
    pub unsafe fn WriteToFlat_u8(source: Tagged_String_, sink: *mut u8, start: u32, length: u32) {
        {
            rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
            SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
            Self::WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(source, sink, start, length, t_1.live());
        }
    }

    pub unsafe fn WriteToFlat_u16(source: Tagged_String_, sink: *mut u16, start: u32, length: u32) {
        {
            rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
            SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
            Self::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(source, sink, start, length, t_1.live());
        }
    }

    // static
    pub unsafe fn WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(
        mut source: Tagged_String_,
        mut sink: *mut u8,
        mut start: u32,
        mut length: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        let mut no_gc = DisallowGarbageCollection::new();
        if length == 0 {
            return;
        }
        loop {
            if {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_2ae9);
                Self::DispatchToSpecificType_5bc0(source.op_arrow(), {
                    Overload_Lambda_Lambda_2ae9::ctor(
                        &raw mut t_1,
                        String__WriteToFlat_u8_Lambda_821 {
                            sink: &raw mut sink,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_u8_Lambda_828 {
                            sink: &raw mut sink,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_u8_Lambda_835 {
                            sink: &raw mut sink,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_u8_Lambda_841 {
                            sink: &raw mut sink,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_u8_Lambda_847 {
                            start: &raw mut start,
                            length: &raw mut length,
                            sink: &raw mut sink,
                            access_guard,
                            source: &raw mut source,
                            no_gc: &raw mut no_gc,
                        },
                        String__WriteToFlat_u8_Lambda_910 { source: &raw mut source, start: &raw mut start },
                        String__WriteToFlat_u8_Lambda_917 { source: &raw mut source },
                    );
                    &raw mut t_1
                })
            } {
                return;
            }
        }
    }

    pub unsafe fn WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
        mut source: Tagged_String_,
        mut sink: *mut u16,
        mut start: u32,
        mut length: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        let mut no_gc = DisallowGarbageCollection::new();
        if length == 0 {
            return;
        }
        loop {
            if {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_9449);
                Self::DispatchToSpecificType_a650(source.op_arrow(), {
                    Overload_Lambda_Lambda_9449::ctor(
                        &raw mut t_1,
                        String__WriteToFlat_u16_Lambda_821 {
                            sink: &raw mut sink,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_u16_Lambda_828 {
                            sink: &raw mut sink,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_u16_Lambda_835 {
                            sink: &raw mut sink,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_u16_Lambda_841 {
                            sink: &raw mut sink,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_u16_Lambda_847 {
                            start: &raw mut start,
                            length: &raw mut length,
                            sink: &raw mut sink,
                            access_guard,
                            source: &raw mut source,
                            no_gc: &raw mut no_gc,
                        },
                        String__WriteToFlat_u16_Lambda_910 { source: &raw mut source, start: &raw mut start },
                        String__WriteToFlat_u16_Lambda_917 { source: &raw mut source },
                    );
                    &raw mut t_1
                })
            } {
                return;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u16_Lambda_821 {
    pub sink: *mut *mut u16,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub start: *mut u32,
    pub length: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u8_Lambda_821 {
    pub sink: *mut *mut u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl String__WriteToFlat_u8_Lambda_821 {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged_SeqOneByteString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatSeqOneByteString".as_ptr(), __size_: 33 },
        );
        CopyChars_u8_u8(
            *(*this).sink,
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                str_.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

impl String__WriteToFlat_u16_Lambda_821 {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged_SeqOneByteString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatSeqOneByteString".as_ptr(), __size_: 33 },
        );
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
            *(*this).sink,
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                str_.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u16_Lambda_828 {
    pub sink: *mut *mut u16,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub start: *mut u32,
    pub length: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u8_Lambda_828 {
    pub sink: *mut *mut u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl String__WriteToFlat_u8_Lambda_828 {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged_SeqTwoByteString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatSeqTwoByteString".as_ptr(), __size_: 33 },
        );
        CopyChars_u16_u8(
            *(*this).sink,
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                str_.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

impl String__WriteToFlat_u16_Lambda_828 {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged_SeqTwoByteString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatSeqTwoByteString".as_ptr(), __size_: 33 },
        );
        CopyChars_u16_u16(
            *(*this).sink,
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                str_.op_arrow(),
                *(*this).no_gc,
                (*this).access_guard,
            )
            .offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u16_Lambda_835 {
    pub sink: *mut *mut u16,
    pub start: *mut u32,
    pub length: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u8_Lambda_835 {
    pub sink: *mut *mut u8,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl String__WriteToFlat_u8_Lambda_835 {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged_ExternalOneByteString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatExternalOneByteString".as_ptr(), __size_: 38 },
        );
        CopyChars_u8_u8(
            *(*this).sink,
            ExternalOneByteString::GetChars(str_.op_arrow()).offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

impl String__WriteToFlat_u16_Lambda_835 {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged_ExternalOneByteString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatExternalOneByteString".as_ptr(), __size_: 38 },
        );
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
            *(*this).sink,
            ExternalOneByteString::GetChars(str_.op_arrow()).offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u16_Lambda_841 {
    pub sink: *mut *mut u16,
    pub start: *mut u32,
    pub length: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u8_Lambda_841 {
    pub sink: *mut *mut u8,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl String__WriteToFlat_u8_Lambda_841 {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged_ExternalTwoByteString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatExternalTwoByteString".as_ptr(), __size_: 38 },
        );
        CopyChars_u16_u8(
            *(*this).sink,
            ExternalTwoByteString::GetChars(str_.op_arrow()).offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

impl String__WriteToFlat_u16_Lambda_841 {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged_ExternalTwoByteString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatExternalTwoByteString".as_ptr(), __size_: 38 },
        );
        CopyChars_u16_u16(
            *(*this).sink,
            ExternalTwoByteString::GetChars(str_.op_arrow()).offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u16_Lambda_847 {
    pub start: *mut u32,
    pub length: *mut u32,
    pub sink: *mut *mut u16,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub source: *mut Tagged_String_,
    pub no_gc: *mut DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u8_Lambda_847 {
    pub start: *mut u32,
    pub length: *mut u32,
    pub sink: *mut *mut u8,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub source: *mut Tagged_String_,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl String__WriteToFlat_u8_Lambda_847 {
    #[inline]
    pub unsafe fn call(this: *const Self, cons_string: Tagged_ConsString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatConsString".as_ptr(), __size_: 27 },
        );
        let first = ConsString::first(cons_string.op_arrow());
        let boundary = String_::length(first.op_arrow());
        // Here we explicitly use signed ints as the values can become
        // negative. The sum of {first_length} and {second_length} is
        // always {length}, but the values can become negative, in which
        // case no characters of the respective string are needed.
        let first_length = boundary.wrapping_sub(*(*this).start) as i32;
        let second_length = (*(*this).length).wrapping_sub(first_length as u32) as i32;
        if second_length >= first_length {
            // Right hand side is longer.  Recurse over left.
            if first_length > 0 {
                String_::WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(
                    first,
                    *(*this).sink,
                    *(*this).start,
                    first_length as u32,
                    (*this).access_guard,
                );
                if *(*this).start == 0
                    && ConsString::second(cons_string.op_arrow()).base.base.op_eq_1_usize(first.base.base)
                {
                    CopyChars_u8_u8((*(*this).sink).offset(boundary as isize), *(*this).sink, boundary as usize);
                    return true;
                }
                *(*this).sink = (*(*this).sink).offset(first_length as isize);
                *(*this).start = 0;
                *(*this).length = (*(*this).length).wrapping_sub(first_length as u32);
            } else {
                *(*this).start = (*(*this).start).wrapping_sub(boundary);
            }
            *(*this).source = ConsString::second(cons_string.op_arrow());
        } else {
            // Left hand side is longer.  Recurse over right.
            if second_length > 0 {
                let second_start = first_length as u32;
                let second = ConsString::second(cons_string.op_arrow());
                // When repeatedly appending to a string, we get a cons string
                // that is unbalanced to the left, a list, essentially.  We
                // inline the common case of sequential one-byte right child.
                if second_length == 1 {
                    *(*(*this).sink).offset(second_start as isize) =
                        String_::Get_SharedStringAccessGuardIfNeeded_ref(second.op_arrow(), 0, (*this).access_guard)
                            as u8;
                } else if IsSeqOneByteString_Tagged_HeapObject(second.base) {
                    CopyChars_u8_u8(
                        (*(*this).sink).offset(second_start as isize),
                        SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                            Cast_SeqOneByteString_String__Tagged(second, SourceLocation::CurrentIfDebug()).op_arrow(),
                            *(*this).no_gc,
                            (*this).access_guard,
                        ),
                        second_length as usize,
                    );
                } else {
                    String_::WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(
                        second,
                        (*(*this).sink).offset(second_start as isize),
                        0,
                        second_length as u32,
                        (*this).access_guard,
                    );
                }
                *(*this).length = (*(*this).length).wrapping_sub(second_length as u32);
            }
            *(*this).source = first;
        }
        *(*this).length == 0
    }
}

impl String__WriteToFlat_u16_Lambda_847 {
    #[inline]
    pub unsafe fn call(this: *const Self, cons_string: Tagged_ConsString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatConsString".as_ptr(), __size_: 27 },
        );
        let first = ConsString::first(cons_string.op_arrow());
        let boundary = String_::length(first.op_arrow());
        // Here we explicitly use signed ints as the values can become
        // negative. The sum of {first_length} and {second_length} is
        // always {length}, but the values can become negative, in which
        // case no characters of the respective string are needed.
        let first_length = boundary.wrapping_sub(*(*this).start) as i32;
        let second_length = (*(*this).length).wrapping_sub(first_length as u32) as i32;
        if second_length >= first_length {
            // Right hand side is longer.  Recurse over left.
            if first_length > 0 {
                String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                    first,
                    *(*this).sink,
                    *(*this).start,
                    first_length as u32,
                    (*this).access_guard,
                );
                if *(*this).start == 0
                    && ConsString::second(cons_string.op_arrow()).base.base.op_eq_1_usize(first.base.base)
                {
                    CopyChars_u16_u16((*(*this).sink).offset(boundary as isize), *(*this).sink, boundary as usize);
                    return true;
                }
                *(*this).sink = (*(*this).sink).offset(first_length as isize);
                *(*this).start = 0;
                *(*this).length = (*(*this).length).wrapping_sub(first_length as u32);
            } else {
                *(*this).start = (*(*this).start).wrapping_sub(boundary);
            }
            *(*this).source = ConsString::second(cons_string.op_arrow());
        } else {
            // Left hand side is longer.  Recurse over right.
            if second_length > 0 {
                let second_start = first_length as u32;
                let second = ConsString::second(cons_string.op_arrow());
                // When repeatedly appending to a string, we get a cons string
                // that is unbalanced to the left, a list, essentially.  We
                // inline the common case of sequential one-byte right child.
                if second_length == 1 {
                    *(*(*this).sink).offset(second_start as isize) =
                        String_::Get_SharedStringAccessGuardIfNeeded_ref(second.op_arrow(), 0, (*this).access_guard);
                } else if IsSeqOneByteString_Tagged_HeapObject(second.base) {
                    internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                        (*(*this).sink).offset(second_start as isize),
                        SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                            Cast_SeqOneByteString_String__Tagged(second, SourceLocation::CurrentIfDebug()).op_arrow(),
                            *(*this).no_gc,
                            (*this).access_guard,
                        ),
                        second_length as usize,
                    );
                } else {
                    String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                        second,
                        (*(*this).sink).offset(second_start as isize),
                        0,
                        second_length as u32,
                        (*this).access_guard,
                    );
                }
                *(*this).length = (*(*this).length).wrapping_sub(second_length as u32);
            }
            *(*this).source = first;
        }
        *(*this).length == 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u16_Lambda_910 {
    pub source: *mut Tagged_String_,
    pub start: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u8_Lambda_910 {
    pub source: *mut Tagged_String_,
    pub start: *mut u32,
}

impl String__WriteToFlat_u8_Lambda_910 {
    #[inline]
    pub unsafe fn call(this: *const Self, slice: Tagged_SlicedString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatSlicedString".as_ptr(), __size_: 29 },
        );
        let offset = SlicedString::offset(slice.op_arrow()) as u32;
        *(*this).source = SlicedString::parent(slice.op_arrow());
        *(*this).start = (*(*this).start).wrapping_add(offset);
        false
    }
}

impl String__WriteToFlat_u16_Lambda_910 {
    #[inline]
    pub unsafe fn call(this: *const Self, slice: Tagged_SlicedString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatSlicedString".as_ptr(), __size_: 29 },
        );
        let offset = SlicedString::offset(slice.op_arrow()) as u32;
        *(*this).source = SlicedString::parent(slice.op_arrow());
        *(*this).start = (*(*this).start).wrapping_add(offset);
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u16_Lambda_917 {
    pub source: *mut Tagged_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_u8_Lambda_917 {
    pub source: *mut Tagged_String_,
}

impl String__WriteToFlat_u8_Lambda_917 {
    #[inline]
    pub unsafe fn call(this: *const Self, thin_string: Tagged_ThinString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatThinString".as_ptr(), __size_: 27 },
        );
        Tagged_String_::op_assign_InternalizedString((*this).source, ThinString::actual(thin_string.op_arrow()));
        false
    }
}

impl String__WriteToFlat_u16_Lambda_917 {
    #[inline]
    pub unsafe fn call(this: *const Self, thin_string: Tagged_ThinString) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"StringWriteToFlatThinString".as_ptr(), __size_: 27 },
        );
        Tagged_String_::op_assign_InternalizedString((*this).source, ThinString::actual(thin_string.op_arrow()));
        false
    }
}

pub unsafe fn WriteNonConsToFlat2_u8(
    mut src: Tagged_String_,
    shape: StringShape,
    mut dst: *mut u8,
    mut src_index: u32,
    mut length: u32,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const DisallowGarbageCollection,
) -> *mut u8 {
    let mut t_1 = rt::room!(Overload_Lambda_Lambda_6273);
    StringShape::DispatchToSpecificType_7876(&raw const shape, src, {
        Overload_Lambda_Lambda_6273::ctor(
            &raw mut t_1,
            WriteNonConsToFlat2_u8_Lambda_940 {
                dst: &raw mut dst,
                no_gc,
                aguard,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_u8_Lambda_944 {
                dst: &raw mut dst,
                no_gc,
                aguard,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_u8_Lambda_948 {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_u8_Lambda_952 {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_u8_Lambda_956 {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
                aguard,
                no_gc,
            },
            WriteNonConsToFlat2_u8_Lambda_962 {
                src: &raw mut src,
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
                aguard,
                no_gc,
            },
            WriteNonConsToFlat2_u8_Lambda_967 { _empty: 0 },
        );
        &raw mut t_1
    })
}

pub unsafe fn WriteNonConsToFlat2_u16(
    mut src: Tagged_String_,
    shape: StringShape,
    mut dst: *mut u16,
    mut src_index: u32,
    mut length: u32,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const DisallowGarbageCollection,
) -> *mut u16 {
    let mut t_1 = rt::room!(Overload_Lambda_Lambda_4747);
    StringShape::DispatchToSpecificType_050a(&raw const shape, src, {
        Overload_Lambda_Lambda_4747::ctor(
            &raw mut t_1,
            WriteNonConsToFlat2_u16_Lambda_940 {
                dst: &raw mut dst,
                no_gc,
                aguard,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_u16_Lambda_944 {
                dst: &raw mut dst,
                no_gc,
                aguard,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_u16_Lambda_948 {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_u16_Lambda_952 {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_u16_Lambda_956 {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
                aguard,
                no_gc,
            },
            WriteNonConsToFlat2_u16_Lambda_962 {
                src: &raw mut src,
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
                aguard,
                no_gc,
            },
            WriteNonConsToFlat2_u16_Lambda_967 { _empty: 0 },
        );
        &raw mut t_1
    })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u16_Lambda_940 {
    pub dst: *mut *mut u16,
    pub no_gc: *const DisallowGarbageCollection,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u8_Lambda_940 {
    pub dst: *mut *mut u8,
    pub no_gc: *const DisallowGarbageCollection,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

impl WriteNonConsToFlat2_u8_Lambda_940 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqOneByteString) -> *mut u8 {
        CopyChars_u8_u8(
            *(*this).dst,
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).aguard,
            )
            .offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

impl WriteNonConsToFlat2_u16_Lambda_940 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqOneByteString) -> *mut u16 {
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
            *(*this).dst,
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).aguard,
            )
            .offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u16_Lambda_944 {
    pub dst: *mut *mut u16,
    pub no_gc: *const DisallowGarbageCollection,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u8_Lambda_944 {
    pub dst: *mut *mut u8,
    pub no_gc: *const DisallowGarbageCollection,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

impl WriteNonConsToFlat2_u8_Lambda_944 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqTwoByteString) -> *mut u8 {
        CopyChars_u16_u8(
            *(*this).dst,
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).aguard,
            )
            .offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

impl WriteNonConsToFlat2_u16_Lambda_944 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqTwoByteString) -> *mut u16 {
        CopyChars_u16_u16(
            *(*this).dst,
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                s.op_arrow(),
                *(*this).no_gc,
                (*this).aguard,
            )
            .offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u16_Lambda_948 {
    pub dst: *mut *mut u16,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u8_Lambda_948 {
    pub dst: *mut *mut u8,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

impl WriteNonConsToFlat2_u8_Lambda_948 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalOneByteString) -> *mut u8 {
        CopyChars_u8_u8(
            *(*this).dst,
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

impl WriteNonConsToFlat2_u16_Lambda_948 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalOneByteString) -> *mut u16 {
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
            *(*this).dst,
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u16_Lambda_952 {
    pub dst: *mut *mut u16,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u8_Lambda_952 {
    pub dst: *mut *mut u8,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

impl WriteNonConsToFlat2_u8_Lambda_952 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalTwoByteString) -> *mut u8 {
        CopyChars_u16_u8(
            *(*this).dst,
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

impl WriteNonConsToFlat2_u16_Lambda_952 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalTwoByteString) -> *mut u16 {
        CopyChars_u16_u16(
            *(*this).dst,
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u16_Lambda_956 {
    pub dst: *mut *mut u16,
    pub src_index: *mut u32,
    pub length: *mut u32,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub no_gc: *const DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u8_Lambda_956 {
    pub dst: *mut *mut u8,
    pub src_index: *mut u32,
    pub length: *mut u32,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub no_gc: *const DisallowGarbageCollection,
}

impl WriteNonConsToFlat2_u8_Lambda_956 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SlicedString) -> *mut u8 {
        let parent = SlicedString::parent(s.op_arrow());
        WriteNonConsToFlat2_u8(
            parent,
            StringShape::new_Tagged_String_(parent),
            *(*this).dst,
            (*(*this).src_index).wrapping_add(SlicedString::offset(s.op_arrow()) as u32),
            *(*this).length,
            (*this).aguard,
            (*this).no_gc,
        )
    }
}

impl WriteNonConsToFlat2_u16_Lambda_956 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SlicedString) -> *mut u16 {
        let parent = SlicedString::parent(s.op_arrow());
        WriteNonConsToFlat2_u16(
            parent,
            StringShape::new_Tagged_String_(parent),
            *(*this).dst,
            (*(*this).src_index).wrapping_add(SlicedString::offset(s.op_arrow()) as u32),
            *(*this).length,
            (*this).aguard,
            (*this).no_gc,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u16_Lambda_962 {
    pub src: *mut Tagged_String_,
    pub dst: *mut *mut u16,
    pub src_index: *mut u32,
    pub length: *mut u32,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub no_gc: *const DisallowGarbageCollection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u8_Lambda_962 {
    pub src: *mut Tagged_String_,
    pub dst: *mut *mut u8,
    pub src_index: *mut u32,
    pub length: *mut u32,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub no_gc: *const DisallowGarbageCollection,
}

impl WriteNonConsToFlat2_u8_Lambda_962 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ThinString) -> *mut u8 {
        let actual = Tagged_String_::new_InternalizedString(ThinString::actual(
            Cast_ThinString_String__Tagged(*(*this).src, SourceLocation::CurrentIfDebug()).op_arrow(),
        ));
        WriteNonConsToFlat2_u8(
            actual,
            StringShape::new_Tagged_String_(actual),
            *(*this).dst,
            *(*this).src_index,
            *(*this).length,
            (*this).aguard,
            (*this).no_gc,
        )
    }
}

impl WriteNonConsToFlat2_u16_Lambda_962 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ThinString) -> *mut u16 {
        let actual = Tagged_String_::new_InternalizedString(ThinString::actual(
            Cast_ThinString_String__Tagged(*(*this).src, SourceLocation::CurrentIfDebug()).op_arrow(),
        ));
        WriteNonConsToFlat2_u16(
            actual,
            StringShape::new_Tagged_String_(actual),
            *(*this).dst,
            *(*this).src_index,
            *(*this).length,
            (*this).aguard,
            (*this).no_gc,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u16_Lambda_967 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_u8_Lambda_967 {
    pub _empty: u8,
}

impl WriteNonConsToFlat2_u8_Lambda_967 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: Tagged_ConsString) -> *mut u8 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl WriteNonConsToFlat2_u16_Lambda_967 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: Tagged_ConsString) -> *mut u16 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[inline(always)]
pub unsafe fn wtf_push(top: *mut Tagged_String_, stack: *mut SmallVector_Tagged_String__32, value: Tagged_String_) {
    if !(*top).base.is_null() {
        SmallVector_Tagged_String__32::push_back(stack, *top);
    }
    *top = value;
}

#[inline(always)]
pub unsafe fn wtf_try_pop(
    top: *mut Tagged_String_,
    stack: *mut SmallVector_Tagged_String__32,
    value: *mut Tagged_String_,
) -> bool {
    if !(*top).base.is_null() {
        *value = *top;
        *top = Tagged_String_::new();
        return true;
    }
    if !SmallVector_Tagged_String__32::empty(stack) {
        *value = *SmallVector_Tagged_String__32::back(stack);
        SmallVector_Tagged_String__32::pop_back(stack, 1);
        return true;
    }
    false
}

// Omits repeated flattening of one string (based on pointer identity) by
// remembering its first flattened position, and simply copying that region
// when encountering it again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteToFlat_RepeatOptimizer_u8 {
    // Only enable once we've seen a candidate, to reduce overhead.
    pub enabled_: bool,
    // Maps a Tagged<String>::ptr() to its first flattened occurrence.
    pub first_occurrence_: unordered_map_usize_const_u8_ptr,
}

impl rt::Destroy for WriteToFlat_RepeatOptimizer_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WriteToFlat_RepeatOptimizer_u8) { WriteToFlat_RepeatOptimizer_u8::dtor(this) }
}

impl WriteToFlat_RepeatOptimizer_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { enabled_: false, first_occurrence_: unordered_map_usize_const_u8_ptr::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_map_usize_const_u8_ptr::dtor(&raw mut (*this).first_occurrence_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteToFlat_RepeatOptimizer_u16 {
    // Only enable once we've seen a candidate, to reduce overhead.
    pub enabled_: bool,
    // Maps a Tagged<String>::ptr() to its first flattened occurrence.
    pub first_occurrence_: unordered_map_usize_const_u16_ptr,
}

impl rt::Destroy for WriteToFlat_RepeatOptimizer_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WriteToFlat_RepeatOptimizer_u16) { WriteToFlat_RepeatOptimizer_u16::dtor(this) }
}

impl WriteToFlat_RepeatOptimizer_u16 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { enabled_: false, first_occurrence_: unordered_map_usize_const_u16_ptr::new() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_map_usize_const_u16_ptr::dtor(&raw mut (*this).first_occurrence_); }
}

impl WriteToFlat_RepeatOptimizer_u8 {
    #[inline(always)]
    pub unsafe fn RecordFirstOccurrence(this: *mut Self, s: Tagged_String_, position: *const u8) {
        (*this).enabled_ = true;
        let it = unordered_map_usize_const_u8_ptr::find(&raw mut (*this).first_occurrence_, &s.base.base.ptr());
        if op_eq___hash_map_iterator_59a8_ref(
            it,
            unordered_map_usize_const_u8_ptr::end(&raw mut (*this).first_occurrence_),
        ) {
            unordered_map_usize_const_u8_ptr::insert(
                &raw mut (*this).first_occurrence_,
                &mut pair_const_usize_const_u8_ptr::new_usize_u8_ptr_ref_0(s.base.base.ptr(), position),
            );
        }
    }
}

impl WriteToFlat_RepeatOptimizer_u16 {
    #[inline(always)]
    pub unsafe fn RecordFirstOccurrence(this: *mut Self, s: Tagged_String_, position: *const u16) {
        (*this).enabled_ = true;
        let it = unordered_map_usize_const_u16_ptr::find(&raw mut (*this).first_occurrence_, &s.base.base.ptr());
        if op_eq___hash_map_iterator_85c1_ref(
            it,
            unordered_map_usize_const_u16_ptr::end(&raw mut (*this).first_occurrence_),
        ) {
            unordered_map_usize_const_u16_ptr::insert(
                &raw mut (*this).first_occurrence_,
                &mut pair_const_usize_const_u16_ptr::new_usize_u16_ptr_ref_0(s.base.base.ptr(), position),
            );
        }
    }
}

impl WriteToFlat_RepeatOptimizer_u8 {
    #[inline(always)]
    pub unsafe fn TryApply(this: *mut Self, s: Tagged_String_, current_position: *mut *mut u8) -> bool {
        if (*this).enabled_ {
            let it = unordered_map_usize_const_u8_ptr::find(&raw mut (*this).first_occurrence_, &s.base.base.ptr());
            if !op_eq___hash_map_iterator_59a8_ref(
                it,
                unordered_map_usize_const_u8_ptr::end(&raw mut (*this).first_occurrence_),
            ) {
                let mut previous_position = (*it.op_arrow()).second;
                if *current_position as *const u8 != previous_position {
                    let length = String_::length(s.op_arrow());
                    previous_position = previous_position.offset((length as isize).wrapping_neg());
                    *current_position = (*current_position).offset((length as isize).wrapping_neg());
                    CopyChars_u8_u8(*current_position, previous_position, length as usize);
                    return true;
                }
            }
        }
        false
    }
}

impl WriteToFlat_RepeatOptimizer_u16 {
    #[inline(always)]
    pub unsafe fn TryApply(this: *mut Self, s: Tagged_String_, current_position: *mut *mut u16) -> bool {
        if (*this).enabled_ {
            let it = unordered_map_usize_const_u16_ptr::find(&raw mut (*this).first_occurrence_, &s.base.base.ptr());
            if !op_eq___hash_map_iterator_85c1_ref(
                it,
                unordered_map_usize_const_u16_ptr::end(&raw mut (*this).first_occurrence_),
            ) {
                let mut previous_position = (*it.op_arrow()).second;
                if *current_position as *const u16 != previous_position {
                    let length = String_::length(s.op_arrow());
                    previous_position = previous_position.offset((length as isize).wrapping_neg());
                    *current_position = (*current_position).offset((length as isize).wrapping_neg());
                    CopyChars_u16_u16(*current_position, previous_position, length as usize);
                    return true;
                }
            }
        }
        false
    }
}

impl WriteToFlat_RepeatOptimizer_u8 {
    #[inline(always)]
    pub unsafe fn enabled(this: *const Self) -> bool { (*this).enabled_ }
}

impl WriteToFlat_RepeatOptimizer_u16 {
    #[inline(always)]
    pub unsafe fn enabled(this: *const Self) -> bool { (*this).enabled_ }
}

#[inline(always)]
pub unsafe fn WriteToFlat2Impl_1_u8(
    rdst: *mut *mut u8,
    top: *mut Tagged_String_,
    stack: *mut SmallVector_Tagged_String__32,
    ropt: *mut WriteToFlat_RepeatOptimizer_u8,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const DisallowGarbageCollection,
) {
    let mut s = Tagged_String_::new();
    while wtf_try_pop(top, stack, &raw mut s) {
        let mut shape = StringShape::new_Tagged_String_(s);
        if WriteToFlat_RepeatOptimizer_u8::TryApply(ropt, s, rdst) {
            continue;
        }
        // Descend into the rightmost leaf and push left branches onto the stack.
        //
        // Alternatively, we could always flatten the shorter side first, where
        // substring length is used as a heuristic for substring tree depth, in
        // order to minimize stack size. That approach has different trade-offs,
        // for example: the stack would have to store both the string and the
        // current `rdst` value, and the write sequence may be less cache-friendly.
        while shape.IsCons() {
            let cons = Cast_ConsString_String__Tagged(s, SourceLocation::CurrentIfDebug());
            let first = ConsString::first(cons.op_arrow());
            wtf_push(top, stack, first);
            s = ConsString::second(cons.op_arrow());
            if s.base.base.op_eq_1_usize(first.base.base) {
                WriteToFlat_RepeatOptimizer_u8::RecordFirstOccurrence(ropt, s, *rdst);
            }
            shape = StringShape::new_Tagged_String_(s);
        }
        let length = String_::length(s.op_arrow());
        *rdst = (*rdst).offset((length as isize).wrapping_neg());
        WriteNonConsToFlat2_u8(s, shape, *rdst, 0, length, aguard, no_gc);
    }
}

#[inline(always)]
pub unsafe fn WriteToFlat2Impl_1_u16(
    rdst: *mut *mut u16,
    top: *mut Tagged_String_,
    stack: *mut SmallVector_Tagged_String__32,
    ropt: *mut WriteToFlat_RepeatOptimizer_u16,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const DisallowGarbageCollection,
) {
    let mut s = Tagged_String_::new();
    while wtf_try_pop(top, stack, &raw mut s) {
        let mut shape = StringShape::new_Tagged_String_(s);
        if WriteToFlat_RepeatOptimizer_u16::TryApply(ropt, s, rdst) {
            continue;
        }
        // Descend into the rightmost leaf and push left branches onto the stack.
        //
        // Alternatively, we could always flatten the shorter side first, where
        // substring length is used as a heuristic for substring tree depth, in
        // order to minimize stack size. That approach has different trade-offs,
        // for example: the stack would have to store both the string and the
        // current `rdst` value, and the write sequence may be less cache-friendly.
        while shape.IsCons() {
            let cons = Cast_ConsString_String__Tagged(s, SourceLocation::CurrentIfDebug());
            let first = ConsString::first(cons.op_arrow());
            wtf_push(top, stack, first);
            s = ConsString::second(cons.op_arrow());
            if s.base.base.op_eq_1_usize(first.base.base) {
                WriteToFlat_RepeatOptimizer_u16::RecordFirstOccurrence(ropt, s, *rdst);
            }
            shape = StringShape::new_Tagged_String_(s);
        }
        let length = String_::length(s.op_arrow());
        *rdst = (*rdst).offset((length as isize).wrapping_neg());
        WriteNonConsToFlat2_u16(s, shape, *rdst, 0, length, aguard, no_gc);
    }
}

#[inline(always)]
pub unsafe fn WriteToFlat2Impl_0_u8(
    rdst: *mut *mut u8,
    top: *mut Tagged_String_,
    stack: *mut SmallVector_Tagged_String__32,
    ropt: *mut WriteToFlat_RepeatOptimizer_u8,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const DisallowGarbageCollection,
) {
    let mut s = Tagged_String_::new();
    while wtf_try_pop(top, stack, &raw mut s) {
        let mut shape = StringShape::new_Tagged_String_(s);
        // Descend into the rightmost leaf and push left branches onto the stack.
        //
        // Alternatively, we could always flatten the shorter side first, where
        // substring length is used as a heuristic for substring tree depth, in
        // order to minimize stack size. That approach has different trade-offs,
        // for example: the stack would have to store both the string and the
        // current `rdst` value, and the write sequence may be less cache-friendly.
        while shape.IsCons() {
            let cons = Cast_ConsString_String__Tagged(s, SourceLocation::CurrentIfDebug());
            let first = ConsString::first(cons.op_arrow());
            wtf_push(top, stack, first);
            s = ConsString::second(cons.op_arrow());
            if s.base.base.op_eq_1_usize(first.base.base) {
                WriteToFlat_RepeatOptimizer_u8::RecordFirstOccurrence(ropt, s, *rdst);
            }
            shape = StringShape::new_Tagged_String_(s);
        }
        if !shape.IsSequentialOneByte() || WriteToFlat_RepeatOptimizer_u8::enabled(ropt) {
            // Exit the specialized variant. Note the caller MUST follow up with
            // the kGeneric variant.
            wtf_push(top, stack, s);
            return;
        }
        let chars = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
            Cast_SeqOneByteString_String__Tagged(s, SourceLocation::CurrentIfDebug()).op_arrow(),
            *no_gc,
            aguard,
        );
        let length = String_::length(s.op_arrow());
        *rdst = (*rdst).offset((length as isize).wrapping_neg());
        CopyChars_u8_u8(*rdst, chars, length as usize);
    }
}

#[inline(always)]
pub unsafe fn WriteToFlat2Impl_0_u16(
    rdst: *mut *mut u16,
    top: *mut Tagged_String_,
    stack: *mut SmallVector_Tagged_String__32,
    ropt: *mut WriteToFlat_RepeatOptimizer_u16,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const DisallowGarbageCollection,
) {
    let mut s = Tagged_String_::new();
    while wtf_try_pop(top, stack, &raw mut s) {
        let mut shape = StringShape::new_Tagged_String_(s);
        // Descend into the rightmost leaf and push left branches onto the stack.
        //
        // Alternatively, we could always flatten the shorter side first, where
        // substring length is used as a heuristic for substring tree depth, in
        // order to minimize stack size. That approach has different trade-offs,
        // for example: the stack would have to store both the string and the
        // current `rdst` value, and the write sequence may be less cache-friendly.
        while shape.IsCons() {
            let cons = Cast_ConsString_String__Tagged(s, SourceLocation::CurrentIfDebug());
            let first = ConsString::first(cons.op_arrow());
            wtf_push(top, stack, first);
            s = ConsString::second(cons.op_arrow());
            if s.base.base.op_eq_1_usize(first.base.base) {
                WriteToFlat_RepeatOptimizer_u16::RecordFirstOccurrence(ropt, s, *rdst);
            }
            shape = StringShape::new_Tagged_String_(s);
        }
        if !shape.IsSequentialOneByte() || WriteToFlat_RepeatOptimizer_u16::enabled(ropt) {
            // Exit the specialized variant. Note the caller MUST follow up with
            // the kGeneric variant.
            wtf_push(top, stack, s);
            return;
        }
        let chars = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
            Cast_SeqOneByteString_String__Tagged(s, SourceLocation::CurrentIfDebug()).op_arrow(),
            *no_gc,
            aguard,
        );
        let length = String_::length(s.op_arrow());
        *rdst = (*rdst).offset((length as isize).wrapping_neg());
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(*rdst, chars, length as usize);
    }
}

impl String_ {
    // static
    pub unsafe fn WriteToFlat2_u8(
        dst: *mut u8,
        src: Tagged_ConsString,
        src_index: u32,
        length: u32,
        aguard: *const SharedStringAccessGuardIfNeeded,
        no_gc: *const DisallowGarbageCollection,
    ) {
        let mut rdst: *mut u8 = dst.offset(length as isize);
        rt::large!(stack, SmallVector_Tagged_String__32);
        SmallVector_Tagged_String__32::ctor(
            stack,
            initializer_list_Tagged_String_ {
                __begin_: &[ConsString::first(src.op_arrow())] as *const [Tagged_String_; 1] as *const Tagged_String_,
                __size_: 1,
            },
            rt::zeroed!(allocator_Tagged_String_),
        );
        let _stack = rt::guard(stack);
        let mut top = ConsString::second(src.op_arrow());
        let mut ropt = WriteToFlat_RepeatOptimizer_u8::new();
        let _ropt = rt::guard(&raw mut ropt);
        WriteToFlat2Impl_0_u8(&raw mut rdst, &raw mut top, stack, &raw mut ropt, aguard, no_gc);
        WriteToFlat2Impl_1_u8(&raw mut rdst, &raw mut top, stack, &raw mut ropt, aguard, no_gc);
    }

    pub unsafe fn WriteToFlat2_u16(
        dst: *mut u16,
        src: Tagged_ConsString,
        src_index: u32,
        length: u32,
        aguard: *const SharedStringAccessGuardIfNeeded,
        no_gc: *const DisallowGarbageCollection,
    ) {
        let mut rdst: *mut u16 = dst.offset(length as isize);
        rt::large!(stack, SmallVector_Tagged_String__32);
        SmallVector_Tagged_String__32::ctor(
            stack,
            initializer_list_Tagged_String_ {
                __begin_: &[ConsString::first(src.op_arrow())] as *const [Tagged_String_; 1] as *const Tagged_String_,
                __size_: 1,
            },
            rt::zeroed!(allocator_Tagged_String_),
        );
        let _stack = rt::guard(stack);
        let mut top = ConsString::second(src.op_arrow());
        let mut ropt = WriteToFlat_RepeatOptimizer_u16::new();
        let _ropt = rt::guard(&raw mut ropt);
        WriteToFlat2Impl_0_u16(&raw mut rdst, &raw mut top, stack, &raw mut ropt, aguard, no_gc);
        WriteToFlat2Impl_1_u16(&raw mut rdst, &raw mut top, stack, &raw mut ropt, aguard, no_gc);
    }

    // static
    pub unsafe fn WriteUtf8(
        isolate: *mut Isolate,
        mut string: DirectHandle_String_,
        buffer: *mut i8,
        capacity: usize,
        flags: Flags_Utf8EncodingFlag_i32,
        processed_characters_return: *mut usize,
    ) -> usize {
        string = Self::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut content, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let encoding_result: Utf8_EncodingResult = if String__FlatContent::IsOneByte(&raw const content) {
            Utf8::Encode_u8(
                String__FlatContent::ToOneByteVector(&raw const content),
                buffer,
                capacity,
                op_and_Flags_Utf8EncodingFlag_i32_ref_Utf8EncodingFlag(
                    flags,
                    string__utf8_encoding_flag::kNullTerminate,
                )
                .to_i32()
                    != 0,
                op_and_Flags_Utf8EncodingFlag_i32_ref_Utf8EncodingFlag(
                    flags,
                    string__utf8_encoding_flag::kReplaceInvalid,
                )
                .to_i32()
                    != 0,
            )
        } else {
            Utf8::Encode_u16(
                String__FlatContent::ToUC16Vector(&raw const content),
                buffer,
                capacity,
                op_and_Flags_Utf8EncodingFlag_i32_ref_Utf8EncodingFlag(
                    flags,
                    string__utf8_encoding_flag::kNullTerminate,
                )
                .to_i32()
                    != 0,
                op_and_Flags_Utf8EncodingFlag_i32_ref_Utf8EncodingFlag(
                    flags,
                    string__utf8_encoding_flag::kReplaceInvalid,
                )
                .to_i32()
                    != 0,
            )
        };
        if !processed_characters_return.is_null() {
            *processed_characters_return = encoding_result.characters_processed;
        }
        encoding_result.bytes_written
    }

    // LINT.IfChange(StringDoesNotContainEscapeCharacters)
    // static
    pub unsafe fn DoesNotContainEscapeCharacters(string: Tagged_String_) -> bool {
        // This method is not optimized. It is only meant to be used in verification
        // code.
        let mut requires_escape: bool = false;
        rt::large!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, string, 0);
        let _stream = rt::guard(stream);
        while StringCharacterStream::HasMore(stream) && !requires_escape {
            let c = StringCharacterStream::GetNext(stream);
            requires_escape = c < 0x20 || c == 0x22 || c == 0x5c || (c >= 0xD800 && c <= 0xDFFF);
        }
        !requires_escape
    }
}

pub unsafe fn CalculateLineEndsImpl_u8(
    line_ends: *mut SmallVector_i32_32,
    src: Vector_const_u8,
    include_ending_line: bool,
) {
    let src_len: i32 = src.length();
    {
        // SIMD fast path for one-byte (Latin-1/ASCII) strings: scan for \n and \r
        // in 16-byte chunks using Highway.  U+2028/U+2029 cannot occur in
        // one-byte encoding so only \n and \r need to be checked.
        if src_len == 0 {
            if include_ending_line {
                SmallVector_i32_32::push_back(line_ends, 0);
            }
            return;
        }
        let data: *const u8 = src.begin();
        let tag = rt::room!(Simd_u8_16_0);
        let stride: usize = 16;
        let v_lf = Set_Simd_u8_16_0(tag, 0x0A);
        let v_cr = Set_Simd_u8_16_0(tag, 0x0D);
        let mut i: i32 = 0;
        // Ensure every SIMD load is in-bounds AND that the scalar fallback can
        // always peek one character ahead for \r\n detection.
        let simd_end: i32 = src_len.wrapping_sub(1).wrapping_sub(stride as i32);
        while i <= simd_end {
            let chunk = LoadU_Simd_u8_16_0(tag, data.offset(i as isize));
            let is_line_end = Or_u8_16_Mask128_u8_16(Eq_Vec128_u8_16(chunk, v_lf), Eq_Vec128_u8_16(chunk, v_cr));
            if AllFalse_Simd_u8_16_0(tag, is_line_end) {
                i = i.wrapping_add(stride as i32);
                continue;
            }
            // At least one line terminator in this chunk — process scalar.
            let mut j: usize = 0;
            while j < stride {
                if IsLineTerminatorSequence_u8(*data.offset(i as isize), *data.offset(i.wrapping_add(1) as isize)) {
                    SmallVector_i32_32::push_back(line_ends, i);
                }
                j = j.wrapping_add(1);
                i = i.wrapping_add(1);
            }
        }
        // Scalar tail for remaining characters before the last one.
        while i < src_len.wrapping_sub(1) {
            if IsLineTerminatorSequence_u8(*data.offset(i as isize), *data.offset(i.wrapping_add(1) as isize)) {
                SmallVector_i32_32::push_back(line_ends, i);
            }
            i = i.wrapping_add(1);
        }
        // Handle the very last character (the loops above stop one short).
        if IsLineTerminatorSequence_u8(*data.offset(src_len.wrapping_sub(1) as isize), 0) {
            SmallVector_i32_32::push_back(line_ends, src_len.wrapping_sub(1));
        }
    }
    if include_ending_line {
        // Include one character beyond the end of script. The rewriter uses that
        // position for the implicit return statement.
        SmallVector_i32_32::push_back(line_ends, src_len);
    }
}

pub unsafe fn CalculateLineEndsImpl_u16(
    line_ends: *mut SmallVector_i32_32,
    src: Vector_const_u16,
    include_ending_line: bool,
) {
    let src_len: i32 = src.length();
    // UC16 scalar path — must also handle U+2028 and U+2029.
    for i in 0..src_len.wrapping_sub(1) {
        if IsLineTerminatorSequence_u16(*src.op_index(i as usize), *src.op_index(i.wrapping_add(1) as usize)) {
            SmallVector_i32_32::push_back(line_ends, i);
        }
    }
    if src_len > 0 && IsLineTerminatorSequence_u16(*src.op_index(src_len.wrapping_sub(1) as usize), 0) {
        SmallVector_i32_32::push_back(line_ends, src_len.wrapping_sub(1));
    }
    if include_ending_line {
        // Include one character beyond the end of script. The rewriter uses that
        // position for the implicit return statement.
        SmallVector_i32_32::push_back(line_ends, src_len);
    }
}

impl String_ {
    pub unsafe fn CalculateLineEndsVector_Isolate(
        ret: *mut SmallVector_i32_32,
        isolate: *mut Isolate,
        mut src: DirectHandle_String_,
        include_ending_line: bool,
    ) {
        src = Self::Flatten_String__DirectHandle(isolate, src, allocation_type::kYoung);
        let no_gc = DisallowGarbageCollection::new();
        Self::CalculateLineEndsVector(ret, src.op_deref(), include_ending_line, &raw const no_gc);
    }

    pub unsafe fn CalculateLineEndsVector_LocalIsolate(
        ret: *mut SmallVector_i32_32,
        isolate: *mut LocalIsolate,
        mut src: DirectHandle_String_,
        include_ending_line: bool,
    ) {
        src = Self::Flatten_String__DirectHandle_LocalIsolate_ptr(isolate, src, allocation_type::kYoung);
        let no_gc = DisallowGarbageCollection::new();
        Self::CalculateLineEndsVector(ret, src.op_deref(), include_ending_line, &raw const no_gc);
    }

    // static
    pub unsafe fn CalculateLineEndsVector(
        ret: *mut SmallVector_i32_32,
        src: Tagged_String_,
        include_ending_line: bool,
        no_gc: *const DisallowGarbageCollection,
    ) {
        let length = Self::length(src.op_arrow());
        // Rough estimate of line count based on a roughly estimated average
        // length of packed code. Most scripts have < 32 lines.
        let line_count_estimate = (length >> 6).wrapping_add(16) as i32;
        SmallVector_i32_32::ctor(ret);
        let _line_ends = rt::guard(ret);
        SmallVector_i32_32::reserve(ret, line_count_estimate as usize);
        // Dispatch on type of strings.
        if Self::IsFlat(src.op_arrow()) {
            let mut content = rt::room!(String__FlatContent);
            Self::GetFlatContent(&raw mut content, src.op_arrow(), no_gc);
            if String__FlatContent::IsOneByte(&raw const content) {
                CalculateLineEndsImpl_u8(
                    ret,
                    String__FlatContent::ToOneByteVector(&raw const content),
                    include_ending_line,
                );
            } else {
                CalculateLineEndsImpl_u16(
                    ret,
                    String__FlatContent::ToUC16Vector(&raw const content),
                    include_ending_line,
                );
            }
        } else if Self::IsOneByteRepresentation(src.op_arrow()) {
            // Copy the non-flat string into an off-heap buffer to avoid allocating on
            // the V8 heap.
            let mut buffer = rt::room!(UniqueArray_u8);
            UniqueArray_u8::NewForOverwrite(&raw mut buffer, length as usize);
            let _buffer = rt::guard(&raw mut buffer);
            Self::WriteToFlat_u8(src, UniqueArray_u8::begin(&raw const buffer), 0, length);
            CalculateLineEndsImpl_u8(
                ret,
                Vector_const_u8::new_u8_ptr(UniqueArray_u8::begin(&raw const buffer), length as usize),
                include_ending_line,
            );
        } else {
            let mut buffer = rt::room!(UniqueArray_u16);
            UniqueArray_u16::NewForOverwrite(&raw mut buffer, length as usize);
            let _buffer_2 = rt::guard(&raw mut buffer);
            Self::WriteToFlat_u16(src, UniqueArray_u16::begin(&raw const buffer), 0, length);
            CalculateLineEndsImpl_u16(
                ret,
                Vector_const_u16::new_u16_ptr(UniqueArray_u16::begin(&raw const buffer), length as usize),
                include_ending_line,
            );
        }
        _line_ends.forget();
    }

    pub unsafe fn CalculateLineEnds_Isolate(
        isolate: *mut Isolate,
        src: DirectHandle_String_,
        include_ending_line: bool,
    ) -> Handle_FixedArray {
        rt::large!(line_ends, SmallVector_i32_32);
        Self::CalculateLineEndsVector_Isolate(line_ends, isolate, src, include_ending_line);
        let _line_ends = rt::guard(line_ends);
        let line_count = SmallVector_i32_32::size(line_ends) as i32;
        let array = FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            line_count as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        );
        let raw_array: Tagged_FixedArray = array.op_deref();
        for i in 0..line_count {
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                raw_array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Smi::FromInt(*SmallVector_i32_32::op_index(line_ends, i as usize)),
            );
        }
        array
    }

    pub unsafe fn CalculateLineEnds_LocalIsolate(
        isolate: *mut LocalIsolate,
        src: DirectHandle_String_,
        include_ending_line: bool,
    ) -> Handle_FixedArray {
        rt::large!(line_ends, SmallVector_i32_32);
        Self::CalculateLineEndsVector_LocalIsolate(line_ends, isolate, src, include_ending_line);
        let _line_ends = rt::guard(line_ends);
        let line_count = SmallVector_i32_32::size(line_ends) as i32;
        let array = FactoryBase_LocalFactory::NewFixedArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            line_count as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        );
        let raw_array: Tagged_FixedArray = array.op_deref();
        for i in 0..line_count {
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                raw_array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Smi::FromInt(*SmallVector_i32_32::op_index(line_ends, i as usize)),
            );
        }
        array
    }

    pub unsafe fn SlowEquals(this: *const Self, other: Tagged_String_) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::SlowEquals_SharedStringAccessGuardIfNeeded_ref(this, other, t_1.live())
    }

    pub unsafe fn SlowEquals_SharedStringAccessGuardIfNeeded_ref(
        this: *const Self,
        mut other: Tagged_String_,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        // Fast check: negative check with lengths.
        let len = Self::length(this);
        if len != Self::length(other.op_arrow()) {
            return false;
        }
        if len == 0 {
            return true;
        }
        // Fast check: if at least one ThinString is involved, dereference it/them
        // and restart.
        if Is_ThinString(&raw const (*this).base.base.base) || Is_ThinString_String_(other) {
            if Is_ThinString_String_(other) {
                Tagged_String_::op_assign_InternalizedString(
                    &raw mut other,
                    ThinString::actual(
                        Cast_ThinString_String__Tagged(other, SourceLocation::CurrentIfDebug()).op_arrow(),
                    ),
                );
            }
            if Is_ThinString(&raw const (*this).base.base.base) {
                return Self::Equals(
                    ThinString::actual(Cast_ThinString_String_(this, SourceLocation::CurrentIfDebug()).op_arrow())
                        .op_arrow() as *const Self,
                    other,
                );
            } else {
                return Self::Equals(this, other);
            }
        }
        // Fast check: if hash code is computed for both strings
        // a fast negative check can be performed.
        let mut this_hash: u32 = 0;
        let mut other_hash: u32 = 0;
        if Name::TryGetHash(this as *const Name, &raw mut this_hash)
            && Name::TryGetHash(other.op_arrow() as *const Name, &raw mut other_hash)
        {
            if this_hash != other_hash {
                return false;
            }
        }
        Self::SlowEqualsNonThinSameLength_SharedStringAccessGuardIfNeeded_ref(this, len, other, access_guard)
    }

    pub unsafe fn SlowEqualsNonThinSameLength(this: *const Self, len: u32, other: Tagged_String_) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::SlowEqualsNonThinSameLength_SharedStringAccessGuardIfNeeded_ref(this, len, other, t_1.live())
    }

    pub unsafe fn SlowEqualsNonThinSameLength_SharedStringAccessGuardIfNeeded_ref(
        this: *const Self,
        len: u32,
        other: Tagged_String_,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let no_gc = DisallowGarbageCollection::new();
        // We know the strings are both non-empty. Compare the first chars
        // before we try to flatten the strings.
        if Self::Get_SharedStringAccessGuardIfNeeded_ref(this, 0, access_guard)
            != Self::Get_SharedStringAccessGuardIfNeeded_ref(other.op_arrow(), 0, access_guard)
        {
            return false;
        }
        if Is_SeqOneByteString(&raw const (*this).base.base.base) && Is_SeqOneByteString_String_(other) {
            let str1 = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                Cast_SeqOneByteString_String_(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                no_gc,
                access_guard,
            ) as *const u8;
            let str2 = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                Cast_SeqOneByteString_String__Tagged(other, SourceLocation::CurrentIfDebug()).op_arrow(),
                no_gc,
                access_guard,
            ) as *const u8;
            return CompareCharsEqual_u8_u8(str1, str2, len as usize);
        }
        rt::large!(comparator, StringComparator);
        StringComparator::ctor(comparator);
        StringComparator::Equals(comparator, Tagged_String_::new_String__ptr(this), other, access_guard)
    }

    // static
    pub unsafe fn SlowEquals_Isolate_ptr(
        isolate: *mut Isolate,
        mut one: DirectHandle_String_,
        mut two: DirectHandle_String_,
    ) -> bool {
        // Fast check: negative check with lengths.
        let one_length = Self::length(one.op_arrow().op_arrow().op_arrow());
        if one_length != Self::length(two.op_arrow().op_arrow().op_arrow()) {
            return false;
        }
        if one_length == 0 {
            return true;
        }
        // Fast check: if at least one ThinString is involved, dereference it/them
        // and restart.
        if IsThinString_Tagged_HeapObject(one.op_deref().base) || IsThinString_Tagged_HeapObject(two.op_deref().base) {
            if IsThinString_Tagged_HeapObject(one.op_deref().base) {
                one = DirectHandle_String_::new_InternalizedString_DirectHandle_InternalizedString(
                    direct_handle_InternalizedString(
                        ThinString::actual(
                            Cast_ThinString_String__Tagged(one.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                        isolate,
                    ),
                );
            }
            if IsThinString_Tagged_HeapObject(two.op_deref().base) {
                two = DirectHandle_String_::new_InternalizedString_DirectHandle_InternalizedString(
                    direct_handle_InternalizedString(
                        ThinString::actual(
                            Cast_ThinString_String__Tagged(two.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                        ),
                        isolate,
                    ),
                );
            }
            return Self::Equals_Isolate_ptr(isolate, one, two);
        }
        // Fast check: if hash code is computed for both strings
        // a fast negative check can be performed.
        let mut one_hash: u32 = 0;
        let mut two_hash: u32 = 0;
        if Name::TryGetHash(one.op_arrow().op_arrow().op_arrow() as *const Name, &raw mut one_hash)
            && Name::TryGetHash(two.op_arrow().op_arrow().op_arrow() as *const Name, &raw mut two_hash)
        {
            if one_hash != two_hash {
                return false;
            }
        }
        one = Self::Flatten_String__DirectHandle(isolate, one, allocation_type::kYoung);
        two = Self::Flatten_String__DirectHandle(isolate, two, allocation_type::kYoung);
        let no_gc = DisallowGarbageCollection::new();
        let mut flat1 = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut flat1, one.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let mut flat2 = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut flat2, two.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        if String__FlatContent::IsOneByte(&raw const flat1) && String__FlatContent::IsOneByte(&raw const flat2) {
            return CompareCharsEqual_u8_u8(
                String__FlatContent::ToOneByteVector(&raw const flat1).begin(),
                String__FlatContent::ToOneByteVector(&raw const flat2).begin(),
                one_length as usize,
            );
        } else if String__FlatContent::IsTwoByte(&raw const flat1) && String__FlatContent::IsTwoByte(&raw const flat2) {
            return CompareCharsEqual_u16_u16(
                String__FlatContent::ToUC16Vector(&raw const flat1).begin(),
                String__FlatContent::ToUC16Vector(&raw const flat2).begin(),
                one_length as usize,
            );
        } else if String__FlatContent::IsOneByte(&raw const flat1) && String__FlatContent::IsTwoByte(&raw const flat2) {
            return CompareCharsEqual_u8_u16(
                String__FlatContent::ToOneByteVector(&raw const flat1).begin(),
                String__FlatContent::ToUC16Vector(&raw const flat2).begin(),
                one_length as usize,
            );
        } else if String__FlatContent::IsTwoByte(&raw const flat1) && String__FlatContent::IsOneByte(&raw const flat2) {
            return CompareCharsEqual_u16_u8(
                String__FlatContent::ToUC16Vector(&raw const flat1).begin(),
                String__FlatContent::ToOneByteVector(&raw const flat2).begin(),
                one_length as usize,
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // static
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        mut x: DirectHandle_String_,
        mut y: DirectHandle_String_,
    ) -> ComparisonResult {
        // A few fast case tests before we flatten.
        if x.is_identical_to_String_(y) {
            return comparison_result::kEqual;
        } else if Self::length(y.op_arrow().op_arrow().op_arrow()) == 0 {
            return if Self::length(x.op_arrow().op_arrow().op_arrow()) == 0 {
                comparison_result::kEqual
            } else {
                comparison_result::kGreaterThan
            };
        } else if Self::length(x.op_arrow().op_arrow().op_arrow()) == 0 {
            return comparison_result::kLessThan;
        }
        let d: i32 = (Self::Get(x.op_arrow().op_arrow().op_arrow(), 0) as i32)
            .wrapping_sub(Self::Get(y.op_arrow().op_arrow().op_arrow(), 0) as i32);
        if d < 0 {
            return comparison_result::kLessThan;
        } else if d > 0 {
            return comparison_result::kGreaterThan;
        }
        // Slow case.
        x = Self::Flatten_String__DirectHandle(isolate, x, allocation_type::kYoung);
        y = Self::Flatten_String__DirectHandle(isolate, y, allocation_type::kYoung);
        let no_gc = DisallowGarbageCollection::new();
        let mut result: ComparisonResult = comparison_result::kEqual;
        let mut prefix_length = Self::length(x.op_arrow().op_arrow().op_arrow());
        if Self::length(y.op_arrow().op_arrow().op_arrow()) < prefix_length {
            prefix_length = Self::length(y.op_arrow().op_arrow().op_arrow());
            result = comparison_result::kGreaterThan;
        } else if Self::length(y.op_arrow().op_arrow().op_arrow()) > prefix_length {
            result = comparison_result::kLessThan;
        }
        let mut r: i32 = 0;
        let mut x_content = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut x_content, x.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let mut y_content = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut y_content, y.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        if String__FlatContent::IsOneByte(&raw const x_content) {
            let x_chars = String__FlatContent::ToOneByteVector(&raw const x_content);
            if String__FlatContent::IsOneByte(&raw const y_content) {
                let y_chars = String__FlatContent::ToOneByteVector(&raw const y_content);
                r = CompareChars_u8_u8(x_chars.begin(), y_chars.begin(), prefix_length as usize);
            } else {
                let y_chars = String__FlatContent::ToUC16Vector(&raw const y_content);
                r = CompareChars_u8_u16(x_chars.begin(), y_chars.begin(), prefix_length as usize);
            }
        } else {
            let x_chars = String__FlatContent::ToUC16Vector(&raw const x_content);
            if String__FlatContent::IsOneByte(&raw const y_content) {
                let y_chars = String__FlatContent::ToOneByteVector(&raw const y_content);
                r = CompareChars_u16_u8(x_chars.begin(), y_chars.begin(), prefix_length as usize);
            } else {
                let y_chars = String__FlatContent::ToUC16Vector(&raw const y_content);
                r = CompareChars_u16_u16(x_chars.begin(), y_chars.begin(), prefix_length as usize);
            }
        }
        if r < 0 {
            result = comparison_result::kLessThan;
        } else if r > 0 {
            result = comparison_result::kGreaterThan;
        }
        result
    }
}

pub unsafe fn ToValidIndex(str_: Tagged_String_, number: Tagged_Object) -> u32 {
    let index = PositiveNumberToUint32(number);
    let length = String_::length(str_.op_arrow());
    if index > length {
        return length;
    }
    index
}

impl String_ {
    pub unsafe fn IndexOf_DirectHandle_Object(
        isolate: *mut Isolate,
        receiver: DirectHandle_Object,
        search: DirectHandle_Object,
        mut position: DirectHandle_Object,
    ) -> Tagged_Object {
        if IsNullOrUndefined(receiver.op_deref()) {
            let isolate__ = isolate;
            return Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kCalledOnNullOrUndefined,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"String.prototype.indexOf".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let mut receiver_string = DirectHandle_String_::new();
        let isolate___2 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, receiver).To_String_(&raw mut receiver_string) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        let mut search_string = DirectHandle_String_::new();
        let isolate___3 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, search).To_String_(&raw mut search_string) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        let isolate___4 = isolate;
        if !Object::ToInteger_Object_DirectHandle(isolate, position).To_Object(&raw mut position) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
            );
        }
        let index = ToValidIndex(receiver_string.op_deref(), position.op_deref());
        Tagged_Object::new_TaggedImpl_1_usize(
            Smi::FromInt(Self::IndexOf(isolate, receiver_string, search_string, index)).base,
        )
    }
}

pub unsafe fn SearchString_const_u8(
    isolate: *mut Isolate,
    receiver_content: *mut String__FlatContent,
    pat_vector: Vector_const_u8,
    start_index: i32,
) -> i32 {
    if String__FlatContent::IsOneByte(receiver_content) {
        return SearchString_u8_u8(
            isolate,
            String__FlatContent::ToOneByteVector(receiver_content),
            pat_vector,
            start_index,
        );
    }
    SearchString_u16_u8(isolate, String__FlatContent::ToUC16Vector(receiver_content), pat_vector, start_index)
}

pub unsafe fn SearchString_const_u16(
    isolate: *mut Isolate,
    receiver_content: *mut String__FlatContent,
    pat_vector: Vector_const_u16,
    start_index: i32,
) -> i32 {
    if String__FlatContent::IsOneByte(receiver_content) {
        return SearchString_u8_u16(
            isolate,
            String__FlatContent::ToOneByteVector(receiver_content),
            pat_vector,
            start_index,
        );
    }
    SearchString_u16_u16(isolate, String__FlatContent::ToUC16Vector(receiver_content), pat_vector, start_index)
}

impl String_ {
    pub unsafe fn IndexOf(
        isolate: *mut Isolate,
        mut receiver: DirectHandle_String_,
        mut search: DirectHandle_String_,
        start_index: u32,
    ) -> i32 {
        let search_length = Self::length(search.op_arrow().op_arrow().op_arrow());
        if search_length == 0 {
            return start_index as i32;
        }
        let receiver_length = Self::length(receiver.op_arrow().op_arrow().op_arrow());
        if start_index.wrapping_add(search_length) > receiver_length {
            return -1;
        }
        receiver = Self::Flatten_String__DirectHandle(isolate, receiver, allocation_type::kYoung);
        search = Self::Flatten_String__DirectHandle(isolate, search, allocation_type::kYoung);
        let no_gc = DisallowGarbageCollection::new();
        // Extract flattened substrings of cons strings before getting encoding.
        let mut receiver_content = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut receiver_content, receiver.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let mut search_content = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut search_content, search.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        // dispatch on type of strings
        if String__FlatContent::IsOneByte(&raw const search_content) {
            let pat_vector = String__FlatContent::ToOneByteVector(&raw const search_content);
            return SearchString_const_u8(isolate, &mut { receiver_content }, pat_vector, start_index as i32);
        }
        let pat_vector = String__FlatContent::ToUC16Vector(&raw const search_content);
        SearchString_const_u16(isolate, &mut { receiver_content }, pat_vector, start_index as i32)
    }

    pub unsafe fn GetSubstitution(
        isolate: *mut Isolate,
        match_: *mut String__Match,
        mut replacement: DirectHandle_String_,
        start_index: u32,
    ) -> MaybeDirectHandle_String_ {
        let factory = Isolate::factory(isolate);
        let replacement_length = Self::length(replacement.op_arrow().op_arrow().op_arrow()) as i32;
        let captures_length: i32 = ((**(match_ as *const *const String__Match_vtable)).CaptureCount)(match_);
        replacement = Self::Flatten_String__DirectHandle(isolate, replacement, allocation_type::kYoung);
        let dollar_string = DirectHandle_String_::new_String_(
            FactoryBase_Factory::LookupSingleCharacterStringFromCode(factory as *mut FactoryBase_Factory, b'$' as u16),
        );
        let mut next_dollar_ix = Self::IndexOf(isolate, replacement, dollar_string, start_index);
        if next_dollar_ix < 0 {
            return MaybeDirectHandle_String_::new_String__DirectHandle_String_(replacement);
        }
        let mut builder = rt::room!(IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(&raw mut builder, isolate);
        if next_dollar_ix > 0 {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                &raw mut builder,
                Factory::NewSubString_String__DirectHandle(factory, replacement, 0, next_dollar_ix as u32),
            );
        }
        loop {
            let peek_ix: i32 = next_dollar_ix.wrapping_add(1);
            if peek_ix >= replacement_length {
                IncrementalStringBuilder::AppendCharacter(&raw mut builder, b'$');
                return IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError);
            }
            let mut continue_from_ix: i32 = -1;
            let peek = Self::Get(replacement.op_arrow().op_arrow().op_arrow(), peek_ix as u32);
            match peek {
                36 /* '$' */ => {
                    IncrementalStringBuilder::AppendCharacter(&raw mut builder, b'$');
                    continue_from_ix = peek_ix.wrapping_add(1);
                }
                38 /* '&' */ => {
                    IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, ((**(match_ as *const *const String__Match_vtable)).GetMatch)(match_));
                    continue_from_ix = peek_ix.wrapping_add(1);
                }
                96 /* '`' */ => {
                    IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, ((**(match_ as *const *const String__Match_vtable)).GetPrefix)(match_));
                    continue_from_ix = peek_ix.wrapping_add(1);
                }
                39 /* '\'' */ => {
                    IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, ((**(match_ as *const *const String__Match_vtable)).GetSuffix)(match_));
                    continue_from_ix = peek_ix.wrapping_add(1);
                }
                48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ => 'switch: {
                    // Valid indices are $1 .. $9, $01 .. $09 and $10 .. $99
                    let mut scaled_index: i32 = (peek as i32).wrapping_sub(b'0' as i32);
                    let mut advance: i32 = 1;
                    if peek_ix.wrapping_add(1) < replacement_length {
                        let next_peek = Self::Get(replacement.op_arrow().op_arrow().op_arrow(), peek_ix.wrapping_add(1) as u32);
                        if next_peek >= b'0' as u16 && next_peek <= b'9' as u16 {
                            let new_scaled_index: i32 = scaled_index.wrapping_mul(10).wrapping_add((next_peek as i32).wrapping_sub(b'0' as i32));
                            if new_scaled_index < captures_length {
                                scaled_index = new_scaled_index;
                                advance = 2;
                            }
                        }
                    }
                    if scaled_index == 0 || scaled_index >= captures_length {
                        IncrementalStringBuilder::AppendCharacter(&raw mut builder, b'$');
                        continue_from_ix = peek_ix;
                        break 'switch;
                    }
                    let mut capture_exists = false;
                    let mut capture = DirectHandle_String_::new();
                    if !((**(match_ as *const *const String__Match_vtable)).GetCapture)(match_, scaled_index, &raw mut capture_exists).To_String_(&raw mut capture) {
                        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
                    }
                    if capture_exists {
                        IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, capture);
                    }
                    continue_from_ix = peek_ix.wrapping_add(advance);
                }
                60 /* '<' */ => 'switch: {
                    if !((**(match_ as *const *const String__Match_vtable)).HasNamedCaptures)(match_) {
                        IncrementalStringBuilder::AppendCharacter(&raw mut builder, b'$');
                        continue_from_ix = peek_ix;
                        break 'switch;
                    }
                    let bracket_string = DirectHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(factory as *mut FactoryBase_Factory, b'>' as u16));
                    let closing_bracket_ix = Self::IndexOf(isolate, replacement, bracket_string, peek_ix.wrapping_add(1) as u32);
                    if closing_bracket_ix == -1 {
                        // No closing bracket was found, treat '$<' as a string literal.
                        IncrementalStringBuilder::AppendCharacter(&raw mut builder, b'$');
                        continue_from_ix = peek_ix;
                        break 'switch;
                    }
                    let capture_name = Factory::NewSubString_String__DirectHandle(factory, replacement, peek_ix.wrapping_add(1) as u32, closing_bracket_ix as u32);
                    let mut capture = DirectHandle_String_::new();
                    let mut capture_state: String__Match_CaptureState = 0;
                    if !((**(match_ as *const *const String__Match_vtable)).GetNamedCapture)(match_, rt::same_bytes(capture_name), &raw mut capture_state).To_String_(&raw mut capture) {
                        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
                    }
                    if capture_state as i32 == String__Match::MATCHED as i32 {
                        IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, capture);
                    }
                    continue_from_ix = closing_bracket_ix.wrapping_add(1);
                }
                _ => {
                    IncrementalStringBuilder::AppendCharacter(&raw mut builder, b'$');
                    continue_from_ix = peek_ix;
                }
            }
            next_dollar_ix = Self::IndexOf(isolate, replacement, dollar_string, continue_from_ix as u32);
            // Return if there are no more $ characters in the replacement. If we
            // haven't reached the end, we need to append the suffix.
            if next_dollar_ix < 0 {
                if continue_from_ix < replacement_length {
                    IncrementalStringBuilder::AppendString_DirectHandle_String_(
                        &raw mut builder,
                        Factory::NewSubString_String__DirectHandle(
                            factory,
                            replacement,
                            continue_from_ix as u32,
                            replacement_length as u32,
                        ),
                    );
                }
                return IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError);
            }
            // Append substring between the previous and the next $ character.
            if next_dollar_ix > continue_from_ix {
                IncrementalStringBuilder::AppendString_DirectHandle_String_(
                    &raw mut builder,
                    Factory::NewSubString_String__DirectHandle(
                        factory,
                        replacement,
                        continue_from_ix as u32,
                        next_dollar_ix as u32,
                    ),
                );
            }
        }
    }
}

pub unsafe fn StringMatchBackwards_u8_u8(subject: Vector_const_u8, pattern: Vector_const_u8, idx: i32) -> i32 {
    let pattern_length: i32 = pattern.length();
    if size_of::<u8>() == 1 && size_of::<u8>() > 1 {
        for i in 0..pattern_length {
            let c = *pattern.op_index(i as usize) as u16;
            if c as i32 > String_::kMaxOneByteCharCode {
                return -1;
            }
        }
    }
    let pattern_first_char = *pattern.op_index(0);
    let mut i = idx;
    while i >= 0 {
        'next: {
            if *subject.op_index(i as usize) != pattern_first_char {
                break 'next;
            }
            let mut j: i32 = 1;
            while j < pattern_length {
                if *pattern.op_index(j as usize) != *subject.op_index(i.wrapping_add(j) as usize) {
                    break;
                }
                j = j.wrapping_add(1);
            }
            if j == pattern_length {
                return i;
            }
        }
        i = i.wrapping_sub(1);
    }
    -1
}

pub unsafe fn StringMatchBackwards_u8_u16(subject: Vector_const_u8, pattern: Vector_const_u16, idx: i32) -> i32 {
    let pattern_length: i32 = pattern.length();
    if size_of::<u8>() == 1 && size_of::<u16>() > 1 {
        for i in 0..pattern_length {
            let c = *pattern.op_index(i as usize);
            if c as i32 > String_::kMaxOneByteCharCode {
                return -1;
            }
        }
    }
    let pattern_first_char = *pattern.op_index(0);
    let mut i = idx;
    while i >= 0 {
        'next: {
            if *subject.op_index(i as usize) as i32 != pattern_first_char as i32 {
                break 'next;
            }
            let mut j: i32 = 1;
            while j < pattern_length {
                if *pattern.op_index(j as usize) as i32 != *subject.op_index(i.wrapping_add(j) as usize) as i32 {
                    break;
                }
                j = j.wrapping_add(1);
            }
            if j == pattern_length {
                return i;
            }
        }
        i = i.wrapping_sub(1);
    }
    -1
}

pub unsafe fn StringMatchBackwards_u16_u8(subject: Vector_const_u16, pattern: Vector_const_u8, idx: i32) -> i32 {
    let pattern_length: i32 = pattern.length();
    if size_of::<u16>() == 1 && size_of::<u8>() > 1 {
        for i in 0..pattern_length {
            let c = *pattern.op_index(i as usize) as u16;
            if c as i32 > String_::kMaxOneByteCharCode {
                return -1;
            }
        }
    }
    let pattern_first_char = *pattern.op_index(0);
    let mut i = idx;
    while i >= 0 {
        'next: {
            if *subject.op_index(i as usize) as i32 != pattern_first_char as i32 {
                break 'next;
            }
            let mut j: i32 = 1;
            while j < pattern_length {
                if *pattern.op_index(j as usize) as i32 != *subject.op_index(i.wrapping_add(j) as usize) as i32 {
                    break;
                }
                j = j.wrapping_add(1);
            }
            if j == pattern_length {
                return i;
            }
        }
        i = i.wrapping_sub(1);
    }
    -1
}

pub unsafe fn StringMatchBackwards_u16_u16(subject: Vector_const_u16, pattern: Vector_const_u16, idx: i32) -> i32 {
    let pattern_length: i32 = pattern.length();
    if size_of::<u16>() == 1 && size_of::<u16>() > 1 {
        for i in 0..pattern_length {
            let c = *pattern.op_index(i as usize);
            if c as i32 > String_::kMaxOneByteCharCode {
                return -1;
            }
        }
    }
    let pattern_first_char = *pattern.op_index(0);
    let mut i = idx;
    while i >= 0 {
        'next: {
            if *subject.op_index(i as usize) != pattern_first_char {
                break 'next;
            }
            let mut j: i32 = 1;
            while j < pattern_length {
                if *pattern.op_index(j as usize) != *subject.op_index(i.wrapping_add(j) as usize) {
                    break;
                }
                j = j.wrapping_add(1);
            }
            if j == pattern_length {
                return i;
            }
        }
        i = i.wrapping_sub(1);
    }
    -1
}

impl String_ {
    pub unsafe fn LastIndexOf(
        isolate: *mut Isolate,
        receiver: DirectHandle_Object,
        search: DirectHandle_Object,
        mut position: DirectHandle_Object,
    ) -> Tagged_Object {
        if IsNullOrUndefined(receiver.op_deref()) {
            let isolate__ = isolate;
            return Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kCalledOnNullOrUndefined,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"String.prototype.lastIndexOf".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let mut receiver_string = DirectHandle_String_::new();
        let isolate___2 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, receiver).To_String_(&raw mut receiver_string) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        let mut search_string = DirectHandle_String_::new();
        let isolate___3 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, search).To_String_(&raw mut search_string) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        let isolate___4 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, position).To_Object(&raw mut position) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
            );
        }
        let mut start_index: u32 = 0;
        if IsNaN(position.op_deref()) {
            start_index = Self::length(receiver_string.op_arrow().op_arrow().op_arrow());
        } else {
            let isolate___5 = isolate;
            if !Object::ToInteger_Object_DirectHandle(isolate, position).To_Object(&raw mut position) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
                );
            }
            start_index = ToValidIndex(receiver_string.op_deref(), position.op_deref());
        }
        let pattern_length = Self::length(search_string.op_arrow().op_arrow().op_arrow());
        let receiver_length = Self::length(receiver_string.op_arrow().op_arrow().op_arrow());
        if start_index.wrapping_add(pattern_length) > receiver_length {
            start_index = receiver_length.wrapping_sub(pattern_length);
        }
        if pattern_length == 0 {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(start_index as i32).base);
        }
        receiver_string = Self::Flatten_String__DirectHandle(isolate, receiver_string, allocation_type::kYoung);
        search_string = Self::Flatten_String__DirectHandle(isolate, search_string, allocation_type::kYoung);
        let mut last_index: i32 = -1;
        let no_gc = DisallowGarbageCollection::new();
        let mut receiver_content = rt::room!(String__FlatContent);
        Self::GetFlatContent(
            &raw mut receiver_content,
            receiver_string.op_arrow().op_arrow().op_arrow(),
            &raw const no_gc,
        );
        let mut search_content = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut search_content, search_string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        if String__FlatContent::IsOneByte(&raw const search_content) {
            let pat_vector = String__FlatContent::ToOneByteVector(&raw const search_content);
            if String__FlatContent::IsOneByte(&raw const receiver_content) {
                last_index = StringMatchBackwards_u8_u8(
                    String__FlatContent::ToOneByteVector(&raw const receiver_content),
                    pat_vector,
                    start_index as i32,
                );
            } else {
                last_index = StringMatchBackwards_u16_u8(
                    String__FlatContent::ToUC16Vector(&raw const receiver_content),
                    pat_vector,
                    start_index as i32,
                );
            }
        } else {
            let pat_vector = String__FlatContent::ToUC16Vector(&raw const search_content);
            if String__FlatContent::IsOneByte(&raw const receiver_content) {
                last_index = StringMatchBackwards_u8_u16(
                    String__FlatContent::ToOneByteVector(&raw const receiver_content),
                    pat_vector,
                    start_index as i32,
                );
            } else {
                last_index = StringMatchBackwards_u16_u16(
                    String__FlatContent::ToUC16Vector(&raw const receiver_content),
                    pat_vector,
                    start_index as i32,
                );
            }
        }
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(last_index).base)
    }

    pub unsafe fn HasOneBytePrefix(this: *mut Self, str_: string_view) -> bool { Self::IsEqualTo_1(this, str_) }
}

pub unsafe fn IsIdentifierVector_const_u8(vec: Vector_const_u8) -> bool {
    if vec.empty() {
        return false;
    }
    if !IsIdentifierStart(*vec.op_index(0) as u32) {
        return false;
    }
    for i in 1..vec.size() {
        if !IsIdentifierPart(*vec.op_index(i) as u32) {
            return false;
        }
    }
    true
}

pub unsafe fn IsIdentifierVector_const_u16(vec: Vector_const_u16) -> bool {
    if vec.empty() {
        return false;
    }
    if !IsIdentifierStart(*vec.op_index(0) as u32) {
        return false;
    }
    for i in 1..vec.size() {
        if !IsIdentifierPart(*vec.op_index(i) as u32) {
            return false;
        }
    }
    true
}

impl String_ {
    // static
    pub unsafe fn IsIdentifier(isolate: *mut Isolate, mut str_: DirectHandle_String_) -> bool {
        str_ = Self::Flatten_String__DirectHandle(isolate, str_, allocation_type::kYoung);
        let no_gc = DisallowGarbageCollection::new();
        let mut flat = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut flat, str_.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        if String__FlatContent::IsOneByte(&raw const flat) {
            IsIdentifierVector_const_u8(String__FlatContent::ToOneByteVector(&raw const flat))
        } else {
            IsIdentifierVector_const_u16(String__FlatContent::ToUC16Vector(&raw const flat))
        }
    }
}

pub unsafe fn HashString_u8(
    string: Tagged_String_,
    start: usize,
    length: u32,
    seed: HashSeed,
    access_guard: *const SharedStringAccessGuardIfNeeded,
    out_one_byte_content: *mut optional_bool,
) -> u32 {
    let no_gc = DisallowGarbageCollection::new();
    if length > String_::kMaxHashCalcLength {
        return StringHasher::GetTrivialHash(length);
    }
    let mut buffer = unique_ptr_u8_array::new_default_delete_u8_array_0();
    let _buffer = rt::guard(&raw mut buffer);
    let mut chars = std::ptr::null::<u8>();
    if crate::src::objects::heap_object::IsConsString(string.base) {
        unique_ptr_u8_array::reset_u8_ptr_0(
            &raw mut buffer,
            rt::operator_new(rt::array_size::<u8>(length as usize, 0)) as *mut u8,
        );
        String_::WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(string, buffer.get(), 0, length, access_guard);
        chars = buffer.get();
    } else {
        chars = String_::GetDirectStringChars_u8(string.op_arrow(), &raw const no_gc, access_guard).add(start);
    }
    StringHasher::HashSequentialString_u8(chars, length, seed, out_one_byte_content)
}

pub unsafe fn HashString_u16(
    string: Tagged_String_,
    start: usize,
    length: u32,
    seed: HashSeed,
    access_guard: *const SharedStringAccessGuardIfNeeded,
    out_one_byte_content: *mut optional_bool,
) -> u32 {
    let no_gc = DisallowGarbageCollection::new();
    if length > String_::kMaxHashCalcLength {
        return StringHasher::GetTrivialHash(length);
    }
    let mut buffer = __Cr_unique_ptr_u16_array_96984::new_default_delete_u16_array_0();
    let _buffer = rt::guard(&raw mut buffer);
    let mut chars = std::ptr::null::<u16>();
    if crate::src::objects::heap_object::IsConsString(string.base) {
        __Cr_unique_ptr_u16_array_96984::reset_u16_ptr_0(
            &raw mut buffer,
            rt::operator_new(rt::array_size::<u16>(length as usize, 0)) as *mut u16,
        );
        String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(string, buffer.get(), 0, length, access_guard);
        chars = buffer.get();
    } else {
        chars = String_::GetDirectStringChars_u16(string.op_arrow(), &raw const no_gc, access_guard).add(start);
    }
    StringHasher::HashSequentialString_u16(chars, length, seed, out_one_byte_content)
}

impl String_ {
    pub unsafe fn ComputeAndSetRawHash(this: *mut Self) -> u32 {
        Self::ComputeAndSetRawHash_optional_bool_ptr(this, std::ptr::null_mut::<optional_bool>())
    }

    pub unsafe fn ComputeAndSetRawHash_optional_bool_ptr(
        this: *mut Self,
        out_one_byte_content: *mut optional_bool,
    ) -> u32 {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::ComputeAndSetRawHash_SharedStringAccessGuardIfNeeded_ref(this, t_1.live(), out_one_byte_content)
    }
}

impl Name {
    // This looks like the kind of function we'd put into header files, but it's
    // only used right below, so putting it here keeps headers leaner and still
    // allows the compiler to inline it.
    pub unsafe fn set_raw_hash_field_if_empty(this: *mut Self, hash: u32) {
        let mut field_value = Name_Hash::new(Self::kEmptyHashField as u32);
        let result = __atomic_base_Hash_0::compare_exchange_strong(
            &raw mut (*this).raw_hash_field_.base,
            &raw mut field_value,
            Name_Hash::new(hash),
            memory_order_seq_cst,
        );
    }
}

impl String_ {
    pub unsafe fn ComputeAndSetRawHash_SharedStringAccessGuardIfNeeded_ref(
        this: *mut Self,
        access_guard: *const SharedStringAccessGuardIfNeeded,
        out_one_byte_content: *mut optional_bool,
    ) -> u32 {
        // Store the hash code in the object.
        let seed = HashSeed::new_ReadOnlyRoots(
            ReadOnlyHeap::EarlyGetReadOnlyRoots(Tagged_HeapObject::new_HeapObject_ptr(
                &raw const (*this).base.base.base,
            ))
            .base,
        );
        let mut start: usize = 0;
        let mut string = Tagged_String_::new_String__ptr(this);
        let mut shape = StringShape::new_Tagged_String_(string);
        if shape.IsSliced() {
            let sliced = Cast_SlicedString_String__Tagged(string, SourceLocation::CurrentIfDebug());
            start = SlicedString::offset(sliced.op_arrow()) as usize;
            string = SlicedString::parent(sliced.op_arrow());
            shape = StringShape::new_Tagged_String_(string);
        }
        if shape.IsCons() && Self::IsFlat(string.op_arrow()) {
            string =
                ConsString::first(Cast_ConsString_String__Tagged(string, SourceLocation::CurrentIfDebug()).op_arrow());
            shape = StringShape::new_Tagged_String_(string);
        }
        if shape.IsThin() {
            Tagged_String_::op_assign_InternalizedString(
                &raw mut string,
                ThinString::actual(Cast_ThinString_String__Tagged(string, SourceLocation::CurrentIfDebug()).op_arrow()),
            );
            shape = StringShape::new_Tagged_String_(string);
            if Self::length(this) == Self::length(string.op_arrow()) {
                // We are not running the hasher; leave out_one_byte_content untouched.
                let raw_hash = Name::RawHash(string.op_arrow() as *mut Name);
                Name::set_raw_hash_field(this as *mut Name, raw_hash);
                return raw_hash;
            }
        }
        let raw_hash_field: u32 = if shape.IsOneByte() {
            HashString_u8(string, start, Self::length(this), seed, access_guard, out_one_byte_content)
        } else {
            HashString_u16(string, start, Self::length(this), seed, access_guard, out_one_byte_content)
        };
        Name::set_raw_hash_field_if_empty(this as *mut Name, raw_hash_field);
        raw_hash_field
    }

    pub unsafe fn SlowAsArrayIndex(this: *mut Self, index: *mut u32) -> bool {
        let length = Self::length(this);
        if length <= Name::kMaxCachedArrayIndexLength as u32 {
            let field = Name::EnsureRawHash(this as *mut Name);
            if !Name::IsIntegerIndex(field) {
                return false;
            }
            *index = StringHasher::DecodeArrayIndexFromHashField_HashSeed(
                field,
                HashSeed::new_ReadOnlyRoots(
                    ReadOnlyHeap::EarlyGetReadOnlyRoots(Tagged_HeapObject::new_HeapObject_ptr(
                        &raw const (*this).base.base.base,
                    ))
                    .base,
                ),
            );
            return true;
        }
        if length == 0 || length > Name::kMaxArrayIndexSize as u32 {
            return false;
        }
        rt::large!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, Tagged_String_::new_String__ptr(this), 0);
        let _stream = rt::guard(stream);
        StringToIndex_StringCharacterStream_u32_0(stream, index)
    }

    pub unsafe fn SlowAsIntegerIndex(this: *mut Self, index: *mut usize) -> bool {
        let length = Self::length(this);
        if length <= Name::kMaxCachedArrayIndexLength as u32 {
            let field = Name::EnsureRawHash(this as *mut Name);
            if !Name::IsIntegerIndex(field) {
                return false;
            }
            *index = StringHasher::DecodeArrayIndexFromHashField_HashSeed(
                field,
                HashSeed::new_ReadOnlyRoots(
                    ReadOnlyHeap::EarlyGetReadOnlyRoots(Tagged_HeapObject::new_HeapObject_ptr(
                        &raw const (*this).base.base.base,
                    ))
                    .base,
                ),
            ) as usize;
            return true;
        }
        if length == 0 || length > Name::kMaxIntegerIndexSize as u32 {
            return false;
        }
        rt::large!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, Tagged_String_::new_String__ptr(this), 0);
        let _stream = rt::guard(stream);
        StringToIndex_StringCharacterStream_usize_1(stream, index)
    }

    pub unsafe fn PrintOn__IO_FILE_ptr(this: *mut Self, file: *mut _IO_FILE) {
        let length = Self::length(this);
        for i in 0..length {
            PrintF__IO_FILE_ptr(file, c"%c".as_ptr(), rt::va!(Self::Get(this, i) as i32));
        }
    }

    pub unsafe fn PrintOn(this: *mut Self, ostream: *mut ostream) {
        let length = Self::length(this);
        for i in 0..length {
            ostream::put(ostream, Self::Get(this, i) as i8);
        }
    }
}

impl SeqString {
    pub unsafe fn Truncate(isolate: *mut Isolate, string: Handle_SeqString, new_length: u32) -> Handle_String_ {
        if new_length == 0 {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        let mut new_size: i32 = 0;
        let mut old_size: i32 = 0;
        let old_length = String_::length(string.op_arrow().op_arrow() as *const String_);
        if old_length <= new_length {
            return Handle_String_::new_SeqString(string);
        }
        if IsSeqOneByteString_Tagged_HeapObject(string.op_deref().base) {
            old_size = SeqOneByteString::SizeFor(old_length as i32);
            new_size = SeqOneByteString::SizeFor(new_length as i32);
        } else {
            old_size = SeqTwoByteString::SizeFor(old_length as i32);
            new_size = SeqTwoByteString::SizeFor(new_length as i32);
        }
        let heap = Isolate::heap(isolate);
        if !HeapLayout::InAnyLargeSpace(string.op_deref().base) {
            // Sizes are pointer size aligned, so that we can use filler objects
            // that are a multiple of pointer size.
            // No slot invalidation needed since sequential strings hold no recorded
            // slots.
            Heap::NotifyObjectSizeChange(
                heap,
                string.op_deref().base,
                old_size,
                new_size,
                ClearRecordedSlots::new(false),
            );
        }
        // We are storing the new length using release store after creating a filler
        // for the left-over space to avoid races with the sweeper thread.
        String_::set_length_ReleaseStoreTag(string.op_arrow().op_arrow() as *mut String_, new_length, kReleaseStore);
        Self::ClearPadding(string.op_arrow().op_arrow());
        Handle_String_::new_SeqString(string)
    }

    pub unsafe fn GetDataAndPaddingSizes(this: *const Self) -> SeqString_DataAndPaddingSizes {
        if Is_SeqOneByteString(&raw const (*this).base.base.base.base) {
            return SeqOneByteString::GetDataAndPaddingSizes(
                Cast_SeqOneByteString_SeqString(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            );
        }
        SeqTwoByteString::GetDataAndPaddingSizes(
            Cast_SeqTwoByteString_SeqString(this, SourceLocation::CurrentIfDebug()).op_arrow(),
        )
    }
}

impl SeqOneByteString {
    pub unsafe fn GetDataAndPaddingSizes(this: *const Self) -> SeqString_DataAndPaddingSizes {
        let len = String_::length(&raw const (*this).base.base);
        let data_size = Self::DataSizeFor(len as i32);
        let padding_size: i32 = Self::SizeFor(len as i32).wrapping_sub(data_size);
        SeqString_DataAndPaddingSizes { data_size, padding_size }
    }
}

impl SeqTwoByteString {
    pub unsafe fn GetDataAndPaddingSizes(this: *const Self) -> SeqString_DataAndPaddingSizes {
        let len = String_::length(&raw const (*this).base.base);
        let data_size = Self::DataSizeFor(len as i32);
        let padding_size: i32 = Self::SizeFor(len as i32).wrapping_sub(data_size);
        SeqString_DataAndPaddingSizes { data_size, padding_size }
    }
}

impl SeqString {
    pub unsafe fn ClearPadding(this: *mut Self) {
        let sz = Self::GetDataAndPaddingSizes(this);
        if sz.padding_size == 0 {
            return;
        }
        rt::memset(
            HeapObject::address(&raw const (*this).base.base.base.base).wrapping_add(sz.data_size as usize)
                as *mut rt::c_void,
            0i32,
            sz.padding_size as usize,
        );
    }
}

impl ConsString {
    pub unsafe fn Get(this: *const Self, mut index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 {
        // Check for a flattened cons string
        if String_::length(Self::second(this).op_arrow()) == 0 {
            let left = Self::first(this);
            return String_::Get(left.op_arrow(), index);
        }
        let mut string = Cast_String__ConsString(this, SourceLocation::CurrentIfDebug());
        loop {
            if StringShape::new_Tagged_String_(string).IsCons() {
                let cons_string = Cast_ConsString_String__Tagged(string, SourceLocation::CurrentIfDebug());
                let left = Self::first(cons_string.op_arrow());
                if String_::length(left.op_arrow()) > index {
                    string = left;
                } else {
                    index = index.wrapping_sub(String_::length(left.op_arrow()));
                    string = Self::second(cons_string.op_arrow());
                }
            } else {
                return String_::Get_SharedStringAccessGuardIfNeeded_ref(string.op_arrow(), index, access_guard);
            }
        }
    }

    pub unsafe fn PrintTree(this: *mut Self) {
        let mut s: stack_pair_Tagged_String__i32 = {
            let mut t_2 = rt::room!([pair_Tagged_String__i32; 1]);
            rt::temp!(t_1, deque_pair_Tagged_String__i32);
            deque_pair_Tagged_String__i32::ctor(
                t_1.p(),
                initializer_list_pair_Tagged_String__i32 {
                    __begin_: {
                        t_2 = [pair_Tagged_String__i32::new_ConsString_ptr_i32_0(this, 0)];
                        &raw const t_2
                    } as *const pair_Tagged_String__i32,
                    __size_: 1,
                },
            );
            stack_pair_Tagged_String__i32::new(t_1.live())
        };
        let _s = rt::guard(&raw mut s);
        while !stack_pair_Tagged_String__i32::empty(&raw const s) {
            let elem = *stack_pair_Tagged_String__i32::top(&raw mut s);
            stack_pair_Tagged_String__i32::pop(&raw mut s);
            let depth = elem.second;
            if crate::src::objects::heap_object::IsConsString(elem.first.base) {
                let cons = Cast_ConsString_String__Tagged(elem.first, SourceLocation::CurrentIfDebug());
                rt::printf(c"%d %p\n".as_ptr(), rt::va!(depth, cons.base.base.ptr() as *mut rt::c_void));
                stack_pair_Tagged_String__i32::push(
                    &raw mut s,
                    &mut pair_Tagged_String__i32::new_Tagged_String__i32_0(
                        Self::second(cons.op_arrow()),
                        depth.wrapping_add(1),
                    ),
                );
                stack_pair_Tagged_String__i32::push(
                    &raw mut s,
                    &mut pair_Tagged_String__i32::new_Tagged_String__i32_0(
                        Self::first(cons.op_arrow()),
                        depth.wrapping_add(1),
                    ),
                );
            } else {
                rt::printf(c"%d ".as_ptr(), rt::va!(depth));
                HeapObject::Print_Tagged_Object(Tagged_Object::new_TaggedImpl_1_usize(elem.first.base.base));
            }
        }
    }
}

impl ThinString {
    pub unsafe fn Get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 {
        String_::Get_SharedStringAccessGuardIfNeeded_ref(
            Self::actual(this).op_arrow() as *const String_,
            index,
            access_guard,
        )
    }
}

impl SlicedString {
    pub unsafe fn Get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 {
        String_::Get_SharedStringAccessGuardIfNeeded_ref(
            Self::parent(this).op_arrow(),
            (Self::offset(this) as u32).wrapping_add(index),
            access_guard,
        )
    }
}

impl ExternalStringResourceWrapper {
    // static
    pub unsafe fn New(isolate: *mut Isolate) -> *mut Self {
        // The inline API fast paths rely on this layout.
        MakeGarbageCollected_ExternalStringResourceWrapper(CppHeap::GetAllocationHandle(Heap::cpp_heap(Isolate::heap(
            isolate,
        ))))
    }

    pub unsafe fn dtor(this: *mut Self) { Self::DisposeResource(this); }

    pub unsafe fn DisposeResource(this: *mut Self) {
        let resource = Self::ReleaseResource(this);
        if resource.is_null() {
            return;
        }
        // Null once the CppHeap is detached, e.g. in its final GC during the
        // isolate's teardown.
        let isolate = Heap::IsolateForCppHeapFinalizers(this as *const rt::c_void);
        // The embedder callbacks must not allocate on the V8 heap.
        String__ExternalStringResourceBase::Unaccount(resource, isolate as *mut crate::include::v8_isolate::Isolate);
        ((**(resource as *const *const String__ExternalStringResourceBase_vtable)).Dispose)(resource);
    }
}

impl ExternalString {
    pub unsafe fn ExternalPayloadSize(this: *const Self) -> i32 {
        let length_multiplier: i32 =
            if String_::IsTwoByteRepresentation(&raw const (*this).base.base) { kShortSize } else { kCharSize };
        String_::length(&raw const (*this).base.base).wrapping_mul(length_multiplier as u32) as i32
    }
}

impl FlatStringReader {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, str_: DirectHandle_String_) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const FlatStringReader_VTABLE.0.0.slots as *const rt::Table;
        (*this).str_ = str_;
        (*this).length_ = String_::length(str_.op_arrow().op_arrow().op_arrow());
        Self::PostGarbageCollection(this);
    }

    pub unsafe fn PostGarbageCollection(this: *mut Self) {
        let no_gc = DisallowGarbageCollection::new();
        // This does not actually prevent the vector from being relocated later.
        let mut content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut content, (*this).str_.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        (*this).is_one_byte_ = String__FlatContent::IsOneByte(&raw const content);
        if (*this).is_one_byte_ {
            (*this).start_ = String__FlatContent::ToOneByteVector(&raw const content).begin() as *const rt::c_void;
        } else {
            (*this).start_ = String__FlatContent::ToUC16Vector(&raw const content).begin() as *const rt::c_void;
        }
    }
}

impl ConsStringIterator {
    pub unsafe fn Initialize(this: *mut Self, cons_string: Tagged_ConsString, offset: u32) {
        (*this).root_ = cons_string;
        (*this).consumed_ = offset;
        // Force stack blown condition to trigger restart.
        (*this).depth_ = 1;
        (*this).maximum_depth_ = Self::kStackSize.wrapping_add((*this).depth_);
    }

    pub unsafe fn Continue(this: *mut Self, offset_out: *mut u32) -> Tagged_String_ {
        let mut blew_stack = Self::StackBlown(this);
        let mut string = Tagged_String_::new();
        // Get the next leaf if there is one.
        if !blew_stack {
            string = Self::NextLeaf(this, &raw mut blew_stack);
        }
        // Restart search from root.
        if blew_stack {
            string = Self::Search(this, offset_out);
        }
        // Ensure future calls return null immediately.
        if string.base.is_null() {
            Self::Reset(this, Tagged_ConsString::new(), 0);
        }
        string
    }

    pub unsafe fn Search(this: *mut Self, offset_out: *mut u32) -> Tagged_String_ {
        let mut cons_string = (*this).root_;
        // Reset the stack, pushing the root string.
        (*this).depth_ = 1;
        (*this).maximum_depth_ = 1;
        (*this).frames_[0] = cons_string;
        let consumed = (*this).consumed_;
        let mut offset: u32 = 0;
        loop {
            // Loop until the string is found which contains the target offset.
            let mut string = ConsString::first(cons_string.op_arrow());
            let mut length = String_::length(string.op_arrow());
            let mut type_: i32 = 0;
            if consumed < offset.wrapping_add(length) {
                // Target offset is in the left branch.
                // Keep going if we're still in a ConString.
                type_ = Map::instance_type(HeapObject::map(&raw const (*string.op_arrow()).base.base.base).op_arrow())
                    as i32;
                if (type_ as u32 & kStringRepresentationMask) == kConsStringTag {
                    cons_string = Cast_ConsString_String__Tagged(string, SourceLocation::CurrentIfDebug());
                    Self::PushLeft(this, cons_string);
                    continue;
                }
                // Tell the stack we're done descending.
                Self::AdjustMaximumDepth(this);
            } else {
                // Descend right.
                // Update progress through the string.
                offset = offset.wrapping_add(length);
                // Keep going if we're still in a ConString.
                string = ConsString::second(cons_string.op_arrow());
                type_ = Map::instance_type(HeapObject::map(&raw const (*string.op_arrow()).base.base.base).op_arrow())
                    as i32;
                if (type_ as u32 & kStringRepresentationMask) == kConsStringTag {
                    cons_string = Cast_ConsString_String__Tagged(string, SourceLocation::CurrentIfDebug());
                    Self::PushRight(this, cons_string);
                    continue;
                }
                // Need this to be updated for the current string.
                length = String_::length(string.op_arrow());
                // Account for the possibility of an empty right leaf.
                // This happens only if we have asked for an offset outside the string.
                if length == 0 {
                    // Reset so future operations will return null immediately.
                    Self::Reset(this, Tagged_ConsString::new(), 0);
                    return Tagged_String_::new();
                }
                // Tell the stack we're done descending.
                Self::AdjustMaximumDepth(this);
                // Pop stack so next iteration is in correct place.
                Self::Pop(this);
            }
            // Adjust return values and exit.
            (*this).consumed_ = offset.wrapping_add(length);
            *offset_out = consumed.wrapping_sub(offset);
            return string;
        }
    }

    pub unsafe fn NextLeaf(this: *mut Self, blew_stack: *mut bool) -> Tagged_String_ {
        loop {
            // Tree traversal complete.
            if (*this).depth_ == 0 {
                *blew_stack = false;
                return Tagged_String_::new();
            }
            // We've lost track of higher nodes.
            if Self::StackBlown(this) {
                *blew_stack = true;
                return Tagged_String_::new();
            }
            // Go right.
            let mut cons_string = *(&raw mut (*this).frames_ as *mut Tagged_ConsString)
                .offset(Self::OffsetForDepth((*this).depth_.wrapping_sub(1)) as isize);
            let mut string = ConsString::second(cons_string.op_arrow());
            let mut type_ =
                Map::instance_type(HeapObject::map(&raw const (*string.op_arrow()).base.base.base).op_arrow()) as i32;
            if (type_ as u32 & kStringRepresentationMask) != kConsStringTag {
                // Pop stack so next iteration is in correct place.
                Self::Pop(this);
                let length = String_::length(string.op_arrow());
                // Could be a flattened ConsString.
                if length == 0 {
                    continue;
                }
                (*this).consumed_ = (*this).consumed_.wrapping_add(length);
                return string;
            }
            cons_string = Cast_ConsString_String__Tagged(string, SourceLocation::CurrentIfDebug());
            Self::PushRight(this, cons_string);
            // Need to traverse all the way left.
            loop {
                // Continue left.
                string = ConsString::first(cons_string.op_arrow());
                type_ = Map::instance_type(HeapObject::map(&raw const (*string.op_arrow()).base.base.base).op_arrow())
                    as i32;
                if (type_ as u32 & kStringRepresentationMask) != kConsStringTag {
                    Self::AdjustMaximumDepth(this);
                    let length = String_::length(string.op_arrow());
                    if length == 0 {
                        break;
                    }
                    (*this).consumed_ = (*this).consumed_.wrapping_add(length);
                    return string;
                }
                cons_string = Cast_ConsString_String__Tagged(string, SourceLocation::CurrentIfDebug());
                Self::PushLeft(this, cons_string);
            }
        }
    }
}

impl String_ {
    pub unsafe fn AddressOfCharacterAt(
        this: *mut Self,
        mut start_index: u32,
        no_gc: *const DisallowGarbageCollection,
    ) -> *const u8 {
        let mut subject = Tagged_String_::new_String__ptr(this);
        let mut shape = StringShape::new_Tagged_String_(subject);
        if shape.IsCons() {
            subject =
                ConsString::first(Cast_ConsString_String__Tagged(subject, SourceLocation::CurrentIfDebug()).op_arrow());
            shape = StringShape::new_Tagged_String_(subject);
        } else if shape.IsSliced() {
            start_index = start_index.wrapping_add(SlicedString::offset(
                Cast_SlicedString_String__Tagged(subject, SourceLocation::CurrentIfDebug()).op_arrow(),
            ) as u32);
            subject = SlicedString::parent(
                Cast_SlicedString_String__Tagged(subject, SourceLocation::CurrentIfDebug()).op_arrow(),
            );
            shape = StringShape::new_Tagged_String_(subject);
        }
        if shape.IsThin() {
            Tagged_String_::op_assign_InternalizedString(
                &raw mut subject,
                ThinString::actual(
                    Cast_ThinString_String__Tagged(subject, SourceLocation::CurrentIfDebug()).op_arrow(),
                ),
            );
            shape = StringShape::new_Tagged_String_(subject);
        }
        let _cmp = CmpLEImpl_i32_u32(0, start_index);
        rt::check!(_cmp, V8_Fatal, c"0 <= start_index");
        let _cmp = CmpLEImpl_u32_u32(start_index, Self::length(subject.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"start_index <= subject->length()");
        StringShape::DispatchToSpecificType_7ca6(
            &raw const shape,
            subject,
            &mut Overload_Lambda_Lambda_984f::new(
                String__AddressOfCharacterAt_Lambda_2453 { no_gc, start_index: &raw mut start_index },
                String__AddressOfCharacterAt_Lambda_2457 { no_gc, start_index: &raw mut start_index },
                String__AddressOfCharacterAt_Lambda_2461 { start_index: &raw mut start_index },
                String__AddressOfCharacterAt_Lambda_2465 { start_index: &raw mut start_index },
                String__AddressOfCharacterAt_Lambda_2469 { _empty: 0 },
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__AddressOfCharacterAt_Lambda_2453 {
    pub no_gc: *const DisallowGarbageCollection,
    pub start_index: *mut u32,
}

impl String__AddressOfCharacterAt_Lambda_2453 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqOneByteString) -> *const u8 {
        SeqOneByteString::GetChars(s.op_arrow(), *(*this).no_gc).offset(*(*this).start_index as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__AddressOfCharacterAt_Lambda_2457 {
    pub no_gc: *const DisallowGarbageCollection,
    pub start_index: *mut u32,
}

impl String__AddressOfCharacterAt_Lambda_2457 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_SeqTwoByteString) -> *const u8 {
        SeqTwoByteString::GetChars(s.op_arrow(), *(*this).no_gc).offset(*(*this).start_index as isize) as *const u8
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__AddressOfCharacterAt_Lambda_2461 {
    pub start_index: *mut u32,
}

impl String__AddressOfCharacterAt_Lambda_2461 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalOneByteString) -> *const u8 {
        ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).start_index as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__AddressOfCharacterAt_Lambda_2465 {
    pub start_index: *mut u32,
}

impl String__AddressOfCharacterAt_Lambda_2465 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_ExternalTwoByteString) -> *const u8 {
        ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).start_index as isize) as *const u8
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__AddressOfCharacterAt_Lambda_2469 {
    pub _empty: u8,
}

impl String__AddressOfCharacterAt_Lambda_2469 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged_String_) -> *const u8 { rt::fatal!(V8_Fatal, c"unreachable code") }
}

// The characteristics of a string are stored in its map.  Retrieving these
// few bits of information is moderately expensive, involving two memory
// loads where the second is dependent on the first.  To improve efficiency
// the shape of the string is given its own class so that it can be retrieved
// once and used for several string operations.  A StringShape is small enough
// to be passed by value and is immutable, but be aware that flattening a
// string can potentially alter its shape.  Also be aware that a GC caused by
// something else can alter the shape of a string due to ConsString
// shortcutting.  Keeping these restrictions in mind has proven to be error-
// prone and so we no longer put StringShapes in variables unless there is a
// concrete performance benefit at that particular point in the code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringShape {
    pub map_: Tagged_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String_ {
    pub base: Name,
    pub length_: u32,
}

pub type String__Encoding = u32;
impl String_ {
    pub const ONE_BYTE_ENCODING: String__Encoding = 0;
    pub const TWO_BYTE_ENCODING: String__Encoding = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__FlatContent {
    pub onebyte_start: *const u8,
    pub length_: u32,
    pub state_: String__FlatContent_State,
    pub no_gc_: *const DisallowGarbageCollection,
}

impl String__FlatContent {
    #[inline(always)]
    pub unsafe fn twobyte_start(&self) -> *mut *const u16 { &raw const *self as *mut *const u16 }
}

impl String__FlatContent {
    // Returns true if the structure contains one-byte content.
    #[inline]
    pub unsafe fn IsOneByte(this: *const Self) -> bool { (*this).state_ as i32 == Self::ONE_BYTE as i32 }

    // Returns true if the structure contains two-byte content.
    #[inline]
    pub unsafe fn IsTwoByte(this: *const Self) -> bool { (*this).state_ as i32 == Self::TWO_BYTE as i32 }

    // Return the one byte content of the string. Only use if IsOneByte()
    // returns true.
    #[inline]
    pub unsafe fn ToOneByteVector(this: *const Self) -> Vector_const_u8 {
        Vector_const_u8::new_u8_ptr((*this).onebyte_start, (*this).length_ as usize)
    }

    // Return the two-byte content of the string. Only use if IsTwoByte()
    // returns true.
    #[inline]
    pub unsafe fn ToUC16Vector(this: *const Self) -> Vector_const_u16 {
        Vector_const_u16::new_u16_ptr(*(*this).twobyte_start(), (*this).length_ as usize)
    }

    #[inline]
    pub unsafe fn Get(this: *const Self, i: u32) -> u16 {
        if (*this).state_ as i32 == Self::ONE_BYTE as i32 {
            return *(*this).onebyte_start.offset(i as isize) as u16;
        }
        *(*(*this).twobyte_start()).offset(i as isize)
    }

    #[inline]
    pub unsafe fn UsesSameString(this: *const Self, other: *const Self) -> bool {
        (*this).onebyte_start == (*other).onebyte_start
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length_ }
}

pub type String__FlatContent_State = u32;
impl String__FlatContent {
    pub const NON_FLAT: String__FlatContent_State = 0;
    pub const ONE_BYTE: String__FlatContent_State = 1;
    pub const TWO_BYTE: String__FlatContent_State = 2;

    #[inline]
    pub unsafe fn new(no_gc: *const DisallowGarbageCollection) -> Self {
        Self { onebyte_start: std::ptr::null::<u8>(), length_: 0, state_: Self::NON_FLAT, no_gc_: no_gc }
    }
}

// Encapsulates logic related to a match and its capture groups as required
// by GetSubstitution.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__Match_vtable {
    pub GetMatch: unsafe fn(*mut String__Match) -> DirectHandle_String_,
    pub GetPrefix: unsafe fn(*mut String__Match) -> DirectHandle_String_,
    pub GetSuffix: unsafe fn(*mut String__Match) -> DirectHandle_String_,
    pub CaptureCount: unsafe fn(*mut String__Match) -> i32,
    pub HasNamedCaptures: unsafe fn(*mut String__Match) -> bool,
    pub GetCapture: unsafe fn(*mut String__Match, i32, *mut bool) -> MaybeDirectHandle_String_,
    pub GetNamedCapture:
        unsafe fn(*mut String__Match, usize, *mut String__Match_CaptureState) -> MaybeDirectHandle_String_,
    pub destroy: unsafe fn(*mut String__Match),
    pub delete: unsafe fn(*mut String__Match),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__Match {
    pub vptr: [u32; 2],
}

pub static String__Match_VTABLE: rt::Const<(rt::VTable<String__Match_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: String__Match_vtable {
        GetMatch: |p0| rt::pure_virtual(),
        GetPrefix: |p0| rt::pure_virtual(),
        GetSuffix: |p0| rt::pure_virtual(),
        CaptureCount: |p0| rt::pure_virtual(),
        HasNamedCaptures: |p0| rt::pure_virtual(),
        GetCapture: |p0, p1, p2| rt::pure_virtual(),
        GetNamedCapture: |p0, p1, p2| rt::pure_virtual(),
        destroy: String__Match::dtor,
        delete: |p0| unsafe {
            String__Match::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl String__Match {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { vptr: [0; 2] };
        *(&raw mut this as *mut *const rt::Table) = &raw const String__Match_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

// A named capture can be unmatched (either not specified in the pattern,
// or specified but unmatched in the current string), or matched.
pub type String__Match_CaptureState = u32;
impl String__Match {
    pub const UNMATCHED: String__Match_CaptureState = 0;
    pub const MATCHED: String__Match_CaptureState = 1;

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

pub type String__EqualityType = i32;
pub mod string__equality_type {
    pub const kWholeString: i32 = 0;
    pub const kPrefix: i32 = 1;
    pub const kNoLengthCheck: i32 = 2;
}

// Trimming.
pub type String__TrimMode = u32;
impl String_ {
    pub const kTrim: String__TrimMode = 0;
    pub const kTrimStart: String__TrimMode = 1;
    pub const kTrimEnd: String__TrimMode = 2;

    // Max char codes.
    pub const kMaxOneByteCharCode: i32 = Latin1::kMaxChar as i32;

    pub const kMaxOneByteCharCodeU: u32 = Latin1::kMaxChar as u32;

    pub const kMaxUtf16CodeUnit: i32 = 0xffff;

    pub const kMaxUtf16CodeUnitU: u32 = Self::kMaxUtf16CodeUnit as u32;

    pub const kMaxCodePoint: u32 = 0x10ffff;

    // Maximal string length.
    // The max length is different on 32 and 64 bit platforms. Max length for
    // 32-bit platforms is ~268.4M chars. On 64-bit platforms, max length is
    // ~536.8M chars.
    // See include/v8.h for the definition.
    pub const kMaxLength: u32 = crate::include::v8_primitive::String_::kMaxLength as u32;

    // Max length for computing hash. For strings longer than this limit the
    // string length is used as the hash value.
    pub const kMaxHashCalcLength: u32 = 16383;

    // Limit for truncation in short printing.
    pub const kMaxShortPrintLength: u32 = 1024;
}

// Encodes the given string as Utf8 into the provided buffer.
//
// This operation will write at most {capacity} bytes into the output buffer
// but may write fewer bytes. The number of bytes written is returned. If the
// result should be null terminated, a null terminator will always be
// written, even if not the entire string could be encoded. As such, when
// null termination is requested, the capacity must be larger than zero.
//
// Note: if the given string is not already flat, it will be flattened by
// this operation to improve the performance of utf8 encoding.
pub type String__Utf8EncodingFlag = i32;
pub mod string__utf8_encoding_flag {
    pub const kNoFlags: i32 = 0;
    pub const kNullTerminate: i32 = 1 << 0;
    pub const kReplaceInvalid: i32 = 1 << 1;
}

impl String_ {
    #[inline]
    pub unsafe fn IsAscii(chars: *const i8, length: u32) -> bool { validate_ascii(chars, length as usize) }

    #[inline]
    pub unsafe fn IsAscii_u8_ptr(chars: *const u8, length: u32) -> bool {
        validate_ascii(chars as *const i8, length as usize)
    }

    #[inline]
    pub unsafe fn NonOneByteStart(mut chars: *const u16, length: u32) -> u32 {
        let start = chars;
        let limit: *const u16 = chars.offset(length as isize);
        if length as usize >= kUIntptrSize as usize {
            // Check unaligned chars.
            while !IsAligned_usize_i32(chars as usize, kUIntptrSize) {
                if *chars > Latin1::kMaxChar {
                    return rt::ptr_diff(chars, start) as u32;
                }
                chars = chars.add(1);
            }
            // Check aligned words.
            let non_one_byte_mask: usize = kUintptrAllBitsSet / 0xFFFF * 0xFF00;
            while chars.add(size_of::<usize>()) <= limit {
                if (*(chars as *const usize) & non_one_byte_mask) != 0 {
                    break;
                }
                chars = chars.add(size_of::<usize>() / size_of::<u16>());
            }
        }
        // Check remaining unaligned chars, or find non-one-byte char in word.
        while chars < limit {
            if *chars > Latin1::kMaxChar {
                return rt::ptr_diff(chars, start) as u32;
            }
            chars = chars.add(1);
        }
        rt::ptr_diff(chars, start) as u32
    }

    #[inline]
    pub unsafe fn IsOneByte(chars: *const u16, length: u32) -> bool { Self::NonOneByteStart(chars, length) >= length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubStringRange {
    pub string_: Tagged_String_,
    pub first_: i32,
    pub length_: i32,
    pub no_gc_: *const DisallowGarbageCollection,
}

// The SeqString abstract class captures sequential string values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqString {
    pub base: String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqString_DataAndPaddingSizes {
    pub data_size: i32,
    pub padding_size: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedString {
    pub base: String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqOneByteString {
    pub base: SeqString,
    pub flexible_array_member_data_: [u8; 0],
}

impl SeqOneByteString {
    pub const kHasOneByteEncoding: bool = true;

    #[inline]
    pub unsafe fn OffsetOfDataStart_SeqOneByteString() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn chars_const(this: *const Self) -> *const [u8; 0] { &raw const (*this).flexible_array_member_data_ }

    #[inline]
    pub unsafe fn chars(this: *mut Self) -> *mut [u8; 0] { &raw mut (*this).flexible_array_member_data_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTraits_SeqOneByteString {
    pub _empty: u8,
}

impl ObjectTraits_SeqOneByteString {
    pub const kHeaderSize: i32 = size_of::<SeqOneByteString>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqTwoByteString {
    pub base: SeqString,
    pub flexible_array_member_data_: [u16; 0],
}

impl SeqTwoByteString {
    pub const kHasOneByteEncoding: bool = false;

    #[inline]
    pub unsafe fn OffsetOfDataStart_SeqTwoByteString() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn chars_const(this: *const Self) -> *const [u16; 0] { &raw const (*this).flexible_array_member_data_ }

    #[inline]
    pub unsafe fn chars(this: *mut Self) -> *mut [u16; 0] { &raw mut (*this).flexible_array_member_data_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsString {
    pub base: String_,
    pub first_: TaggedMember_String_,
    pub second_: TaggedMember_String_,
}

impl ConsString {
    // Minimum length for a cons string.
    pub const kMinLength: u32 = 13;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThinString {
    pub base: String_,
    pub actual_: TaggedMember_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlicedString {
    pub base: String_,
    pub parent_: TaggedMember_String_,
    pub offset_: TaggedMember_Smi,
}

impl SlicedString {
    // Minimum length for a sliced string.
    pub const kMinLength: u32 = 13;
}

// Owns the resource of an ExternalString. Being a cppgc object referenced from
// the string, it disposes the resource when the string dies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringResourceWrapper {
    // The owned resource; null until attached and once detached or disposed.
    pub resource_: *mut String__ExternalStringResourceBase,
}

impl ExternalStringResourceWrapper {
    #[inline]
    pub unsafe fn new() -> Self { Self { resource_: std::ptr::null_mut::<String__ExternalStringResourceBase>() } }

    #[inline]
    pub unsafe fn resource(this: *const Self) -> *mut String__ExternalStringResourceBase { (*this).resource_ }

    // Takes over the ownership of `resource`.
    #[inline]
    pub unsafe fn SetResource(this: *mut Self, resource: *mut String__ExternalStringResourceBase) {
        (*this).resource_ = resource;
    }

    // Gives up the ownership of the resource without disposing it.
    #[inline]
    pub unsafe fn ReleaseResource(this: *mut Self) -> *mut String__ExternalStringResourceBase {
        let resource = (*this).resource_;
        (*this).resource_ = std::ptr::null_mut::<String__ExternalStringResourceBase>();
        resource
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalString {
    pub base: String_,
    pub resource_: CppHeapPointerMember,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalString {
    pub base: UncachedExternalString,
    pub resource_data_: ExternalPointerMember_1_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalOneByteString {
    pub base: ExternalString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalTwoByteString {
    pub base: ExternalString,
}

// A flat string reader provides random access to the contents of a
// string independent of the character width of the string. The handle
// must be valid as long as the reader is being used.
// Not safe to use from concurrent background threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatStringReader {
    pub base: Relocatable,
    pub str_: DirectHandle_String_,
    pub is_one_byte_: bool,
    pub length_: u32,
    pub start_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatStringReader_vtable {
    pub destroy: unsafe fn(*mut FlatStringReader),
    pub delete: unsafe fn(*mut FlatStringReader),
    pub IterateInstance: unsafe fn(*mut FlatStringReader, *mut RootVisitor),
    pub PostGarbageCollection: unsafe fn(*mut FlatStringReader),
}

impl rt::Destroy for FlatStringReader {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatStringReader) { FlatStringReader::dtor(this) }
}

pub static FlatStringReader_VTABLE: rt::Const<(rt::VTable<FlatStringReader_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlatStringReader_vtable {
        destroy: FlatStringReader::dtor,
        delete: |p0| unsafe {
            FlatStringReader::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IterateInstance: |p0, p1| unsafe { Relocatable::IterateInstance(p0 as *mut Relocatable, p1) },
        PostGarbageCollection: FlatStringReader::PostGarbageCollection,
    },
},));

impl FlatStringReader {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Relocatable::dtor(this as *mut Relocatable); }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length_ }
}

// This maintains an off-stack representation of the stack frames required
// to traverse a ConsString, allowing an entirely iterative and restartable
// traversal of the entire string
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsStringIterator {
    // Stack must always contain only frames for which right traversal
    // has not yet been performed.
    pub frames_: [Tagged_ConsString; 32],
    pub root_: Tagged_ConsString,
    pub depth_: i32,
    pub maximum_depth_: i32,
    pub consumed_: u32,
}

impl ConsStringIterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).frames_ as *mut Tagged_ConsString, 32usize, |e_1| {
            *e_1 = Tagged_ConsString::new()
        });
        (*this).root_ = Tagged_ConsString::new();
    }

    #[inline]
    pub unsafe fn ctor_Tagged_ConsString(this: *mut Self, cons_string: Tagged_ConsString, offset: u32) {
        rt::construct_array(&raw mut (*this).frames_ as *mut Tagged_ConsString, 32usize, |e_1| {
            *e_1 = Tagged_ConsString::new()
        });
        (*this).root_ = Tagged_ConsString::new();
        Self::Reset(this, cons_string, offset);
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self, cons_string: Tagged_ConsString, offset: u32) {
        (*this).depth_ = 0;
        // Next will always return nullptr.
        if cons_string.base.is_null() {
            return;
        }
        Self::Initialize(this, cons_string, offset);
    }

    // Returns nullptr when complete. The offset_out parameter will be set to the
    // offset within the returned segment that the user should start looking at,
    // to match the offset passed into the constructor or Reset -- this will only
    // be non-zero immediately after construction or Reset, and only if those had
    // a non-zero offset.
    #[inline]
    pub unsafe fn Next(this: *mut Self, offset_out: *mut u32) -> Tagged_String_ {
        *offset_out = 0;
        if (*this).depth_ == 0 {
            return Tagged_String_::new();
        }
        Self::Continue(this, offset_out)
    }

    pub const kStackSize: i32 = 32;

    // Use a mask instead of doing modulo operations for stack wrapping.
    pub const kDepthMask: i32 = Self::kStackSize - 1;

    #[inline]
    pub unsafe fn StackBlown(this: *mut Self) -> bool {
        (*this).maximum_depth_.wrapping_sub((*this).depth_) == Self::kStackSize
    }
}
