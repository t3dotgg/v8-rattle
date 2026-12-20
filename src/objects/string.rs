// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-inl.h, src/objects/string.cc, src/objects/string.h

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::{utf8_length_from_latin1, utf8_length_from_utf16, validate_ascii, validate_utf16};
use crate::include::cppgc::allocation::MakeGarbageCollected_ExternalStringResourceWrapper;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_internal::{TagRange, kNullAddress, kUintptrAllBitsSet};
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_primitive::{
    String__ExternalOneByteStringResource, String__ExternalOneByteStringResource_vtable,
    String__ExternalStringResource, String__ExternalStringResourceBase, String__ExternalStringResourceBase_vtable,
    String__ExternalStringResource_vtable,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::__atomic_base_Hash_0;
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__functional::hash::__Cr_hash_27b25;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__hash_table::{__hash_node, __hash_node_destructor};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_b539b, unique_ptr_i8_array, unique_ptr_u16_array, unique_ptr_u8_array,
};
use crate::lib::__optional::nullopt_t::{nullopt, nullopt_t};
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_FlatContent_0, __optional_storage_base_FlatContent,
    optional_MutexGuard, optional_Tagged_ConsString,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{pair, pair_Tagged_String__i32};
use crate::lib::ctype::isprint;
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::initializer_list::initializer_list;
use crate::lib::stack::stack_pair_Tagged_String__i32;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::overload::{
    Overload_Lambda_Lambda_08a6, Overload_Lambda_Lambda_2a24, Overload_Lambda_Lambda_2ae9, Overload_Lambda_Lambda_3b7c,
    Overload_Lambda_Lambda_3d9e, Overload_Lambda_Lambda_4747, Overload_Lambda_Lambda_6273, Overload_Lambda_Lambda_6b78,
    Overload_Lambda_Lambda_9449, Overload_Lambda_Lambda_984f, Overload_Lambda_Lambda_Lambda,
    Overload_Lambda_Lambda_e500, absl_Overload_66449,
};
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_95895, __Cr_unordered_map_1adad, unordered_map_usize_const_u16_ptr, unordered_map_usize_const_u8_ptr,
};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::{
    ClearRecordedSlotsTag, InvalidateExternalPointerSlotsTag, InvalidateRecordedSlotsTag, __hash_value_type,
};
use crate::src::api::api::ContainsOnlyOneByteHelper;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::bit_field::{
    BitField_bool_3_1, BitField_u32_4_28, base_kMask_d2c8d, base_kShift_148a0, base_kShift_26d4c,
};
use crate::src::base::flags::{Flags, base_op_and_T_T_10d27};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::MutexGuardIf;
use crate::src::base::small_vector::{SmallVector_Tagged_String__32, SmallVector_i32_32, base_kInlineSize_ac348};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, AllocationType, ReleaseStoreTag, allocation_type, kAcquireLoad, kCharSize,
    kObjectAlignment, kObjectAlignmentMask, kRelaxedStore, kReleaseStore, kShortSize, kThrowOnError, kUIntptrSize,
    string_transition_strategy,
};
use crate::src::common::message_template::message_template;
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::logging::{CmpLEImpl_i32_u32, CmpLEImpl_u32_u32, CmpLEImpl_u32_usize};
use crate::src::copies::base::macros::IsAligned_usize_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_Number, Handle, Handle_Number, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::json::json_stringifier::{
    FastJsonStringifierResult, FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2748,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2751,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2754,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2757,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763,
    FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764, IsFastKey_Lambda_582, IsFastKey_Lambda_586,
    IsFastKey_Lambda_590,
};
use crate::src::numbers::conversions::{ALLOW_NON_DECIMAL_PREFIX, PositiveNumberToUint32, StringToDouble_Isolate_ptr};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::{
    Cast_569, Is_ExternalOneByteString, Is_InternalizedString, Is_SeqOneByteString, Is_SeqOneByteString_String_,
    Is_String_, Is_ThinString, Is_ThinString_String_, TryCast_ExternalString_String__Tagged,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Is_T_202_cc3fb, internal_UncheckedCast_T_244_a5e81,
    internal_UncheckedCast_T_244_a746d, internal_UncheckedCast_Tagged_HeapObject_244_eea31,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::heap_object::{
    HeapObject, IsInternalizedString_Tagged_HeapObject, IsSeqOneByteString_Tagged_HeapObject,
    IsThinString_Tagged_HeapObject, op_eq_TaggedImpl_1_usize,
};
use crate::src::objects::instance_type::{
    InstanceType, IsConsString, IsDirectString, IsExternalString, IsExternalString_InstanceType, IsIndirectString,
    IsInternalizedString, IsOneByteString, IsSeqString, IsSharedString, IsSlicedString, IsThinString, IsTwoByteString,
    IsUncachedExternalString, kConsStringTag, kIsIndirectStringMask, kOneByteStringMapBit, kOneByteStringTag,
    kStringEncodingMask, kStringMapEncodingMask, kStringRepresentationMask, kTwoByteStringTag,
    kUncachedExternalStringMask, kUncachedExternalStringTag, kUniqueMapRangeOfStringType,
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
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{TaggedMember_InternalizedString, TaggedMember_Smi, TaggedMember_String_};
use crate::src::objects::union::Union_JSObject_bc8a;
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitor_vtable, RootVisitor};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::cppheap_pointer_tag::kExternalStringResourceTag;
use crate::src::sandbox::external_pointer::internal_ExternalPointerMember_b9afb;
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
use crate::src::utils::allocation::NewArray;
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
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{AllFalse_Simd_u8_16_0, LoadU, Or_1978, Set_Simd_u8_16_0};
use rt::offset_of;

// Include the non-inl header before the rest of the headers.

// Has to be the last include (doesn't have include guards):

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
    pub unsafe fn dtor(this: *mut Self) { optional_MutexGuard::__Cr_dtor_02cad(&raw mut (*this).mutex_guard); }

    /// Creates no MutexGuard for the string access since it was
    /// called from the main thread.
    #[inline]
    pub unsafe fn new_Isolate_ptr(isolate: *mut Isolate) -> Self {
        Self { mutex_guard: optional_MutexGuard::__Cr_new_5e35f() }
    }

    /// Creates a MutexGuard for the string access if it was called
    /// from a background thread.
    #[inline]
    pub unsafe fn ctor_LocalIsolate_ptr(this: *mut Self, local_isolate: *mut LocalIsolate) {
        (*this).mutex_guard = optional_MutexGuard::__Cr_new_5e35f();
        if Self::IsNeeded(local_isolate) {
            optional_MutexGuard::emplace_Mutex_ptr_ref(
                &raw mut (*this).mutex_guard,
                &mut LocalIsolate::internalized_string_access(local_isolate),
            );
        }
    }

    /// Slow version which gets the isolate from the String.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>) {
        (*this).mutex_guard = optional_MutexGuard::__Cr_new_5e35f();
        let isolate = Self::GetIsolateIfNeeded(str_);
        if !isolate.is_null() {
            optional_MutexGuard::emplace_Mutex_ptr_ref(
                &raw mut (*this).mutex_guard,
                &mut Isolate::internalized_string_access(isolate),
            );
        }
    }

    #[inline]
    pub unsafe fn ctor_Tagged_String__LocalIsolate_ptr(
        this: *mut Self,
        str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        local_isolate: *mut LocalIsolate,
    ) {
        (*this).mutex_guard = optional_MutexGuard::__Cr_new_5e35f();
        if Self::IsNeeded_Tagged_String__LocalIsolate_ptr(str_, local_isolate) {
            optional_MutexGuard::emplace_Mutex_ptr_ref(
                &raw mut (*this).mutex_guard,
                &mut LocalIsolate::internalized_string_access(local_isolate),
            );
        }
    }

    #[inline]
    pub unsafe fn NotNeeded(ret: *mut Self) { *ret = Self::new(); }

    #[inline]
    pub unsafe fn IsNeeded_Tagged_String__LocalIsolate_ptr(
        str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        local_isolate: *mut LocalIsolate,
    ) -> bool {
        Self::IsNeeded(local_isolate) && Self::IsNeeded_Tagged_String__bool(str_, false)
    }

    #[inline]
    pub unsafe fn IsNeeded_Tagged_String__bool(
        str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        check_local_heap: bool,
    ) -> bool {
        if check_local_heap {
            let current = LocalHeap::TryGetCurrent();
            if current.is_null() {
                // GC worker threads may access the string content but do not have a
                // LocalHeap.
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

    /// Default constructor and move constructor required for the NotNeeded()
    /// static constructor.
    #[inline]
    pub unsafe fn new() -> Self { Self { mutex_guard: optional_MutexGuard::__Cr_new_5e35f() } }

    /// Returns the Isolate from the String if we need it for the lock.
    #[inline]
    pub unsafe fn GetIsolateIfNeeded(str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> *mut Isolate {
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
        AsAtomicImpl::<i32>::Acquire_Load_const_u32(&raw const (*this).length_)
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) {
        AsAtomicImpl::<i32>::Relaxed_Store_u32(&raw mut (*this).length_, value);
    }

    #[inline]
    pub unsafe fn set_length_ReleaseStoreTag(this: *mut Self, value: u32, p2: ReleaseStoreTag) {
        AsAtomicImpl::<i32>::Release_Store_u32(&raw mut (*this).length_, value);
    }
}

impl StringShape {
    #[inline(always)]
    pub unsafe fn new_Tagged_String_(str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> Self {
        Self::new(HeapObject::map_AcquireLoadTag(str_.op_arrow() as *const HeapObject, kAcquireLoad))
    }

    #[inline(always)]
    pub unsafe fn new(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> Self { Self { map_: map } }

    #[inline]
    pub unsafe fn map_or_type(self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> { self.map_ }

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

/// V8_NOINLINE to disable inlining, inline to allow multiple definitions.
#[inline(never)]
pub unsafe fn TryReportUnreachable(
    string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) -> bool {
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
        HeapObject::ptr(string.op_arrow() as *const HeapObject) as *mut rt::c_void,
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
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut String__GetImpl_Lambda,
    ) -> i32 {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__GetImpl_Lambda::call_Tagged_SeqOneByteString(
                    dispatcher,
                    internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string),
                ) as i32;
            } else {
                return String__GetImpl_Lambda::call_Tagged_SeqTwoByteString(
                    dispatcher,
                    internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string),
                ) as i32;
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__GetImpl_Lambda::call_Tagged_ExternalOneByteString(
                    dispatcher,
                    internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string),
                ) as i32;
            } else {
                return String__GetImpl_Lambda::call_Tagged_ExternalTwoByteString(
                    dispatcher,
                    internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string),
                ) as i32;
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return String__GetImpl_Lambda::call_Tagged_ConsString(
                dispatcher,
                internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
            ) as i32;
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return String__GetImpl_Lambda::call_Tagged_SlicedString(
                dispatcher,
                internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
            ) as i32;
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return String__GetImpl_Lambda::call_Tagged_ThinString(
                dispatcher,
                internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
            ) as i32;
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return String__GetImpl_Lambda::call_Tagged_SeqOneByteString(
                dispatcher,
                internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                    GetReadOnlyRoots().empty_string(),
                ),
            ) as i32;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_5458(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut Overload_Lambda_Lambda_2a24,
    ) -> FastJsonStringifierResult {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745::<u8>::internal_call_Tagged_SeqOneByteString_const_bac4b(dispatcher as *const FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745<u8>, internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string));
            } else {
                return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2748::<u8>::internal_call_Tagged_SeqTwoByteString_const_493b1(&raw const (*dispatcher).base_Lambda_, internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2751::<u8>::internal_call_Tagged_ExternalOneByteString_const_6241e(&raw const (*dispatcher).base_Lambda__, internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string));
            } else {
                return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2754::<u8>::internal_call_Tagged_ExternalTwoByteString_const_117e5(&raw const (*dispatcher).base_Lambda___, internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763::<u8>::call(
                dispatcher as *const FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763<u8>,
                internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764::<u8>::call(
                dispatcher as *const FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764<u8>,
                internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2757::<u8>::call(
                &raw const (*dispatcher).base_Lambda____,
                internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745::<u8>::internal_call_Tagged_SeqOneByteString_const_bac4b(dispatcher as *const FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745<u8>, internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(GetReadOnlyRoots().empty_string()));
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_688b(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut Overload_Lambda_Lambda_6b78,
    ) -> FastJsonStringifierResult {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745::<u16>::internal_call_Tagged_SeqOneByteString_const_911f5(dispatcher as *const FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745<u16>, internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string));
            } else {
                return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2748::<u16>::internal_call_Tagged_SeqTwoByteString_const_2a1a9(&raw const (*dispatcher).base_Lambda_, internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2751::<u16>::internal_call_Tagged_ExternalOneByteString_const_7e36c(&raw const (*dispatcher).base_Lambda__, internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string));
            } else {
                return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2754::<u16>::internal_call_Tagged_ExternalTwoByteString_const_9830b(&raw const (*dispatcher).base_Lambda___, internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763::<u16>::call(
                dispatcher as *const FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2763<u16>,
                internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764::<u16>::call(
                dispatcher as *const FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2764<u16>,
                internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2757::<u16>::call(
                &raw const (*dispatcher).base_Lambda____,
                internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745::<u16>::internal_call_Tagged_SeqOneByteString_const_911f5(dispatcher as *const FastJsonStringifier_SerializeJSPrimitiveWrapper_Lambda_2745<u16>, internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(GetReadOnlyRoots().empty_string()));
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_Overload_Lambda_Lambda_Lambda(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut Overload_Lambda_Lambda_Lambda,
    ) -> bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return IsFastKey_Lambda_582::call(
                    dispatcher as *const IsFastKey_Lambda_582,
                    internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string),
                );
            } else {
                return IsFastKey_Lambda_590::call(
                    dispatcher as *const IsFastKey_Lambda_590,
                    internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<SeqTwoByteString>(
                        internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string),
                    ),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return IsFastKey_Lambda_586::call(
                    &raw const (*dispatcher).base_Lambda_,
                    internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string),
                );
            } else {
                return IsFastKey_Lambda_590::call(
                    dispatcher as *const IsFastKey_Lambda_590,
                    internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<
                        ExternalTwoByteString,
                    >(internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string)),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return IsFastKey_Lambda_590::call(
                dispatcher as *const IsFastKey_Lambda_590,
                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<ConsString>(
                    internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
                ),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return IsFastKey_Lambda_590::call(
                dispatcher as *const IsFastKey_Lambda_590,
                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<SlicedString>(
                    internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
                ),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return IsFastKey_Lambda_590::call(
                dispatcher as *const IsFastKey_Lambda_590,
                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<ThinString>(
                    internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
                ),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return IsFastKey_Lambda_582::call(
                dispatcher as *const IsFastKey_Lambda_582,
                internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                    GetReadOnlyRoots().empty_string(),
                ),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_2fc4(
        ret: *mut __Cr_optional_695cf<String__FlatContent, __optional_move_base_FlatContent_0>,
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut Overload_Lambda_Lambda_3d9e,
    ) {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                *ret = {
                    let mut t_1 = rt::room!(String__FlatContent);
                    String__TryGetFlatContentFromDirectString_Lambda_1026::call(
                        &raw mut t_1,
                        dispatcher as *const String__TryGetFlatContentFromDirectString_Lambda_1026,
                        internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string),
                    );
                    __Cr_optional_695cf::<String__FlatContent, __optional_move_base_FlatContent_0>::new_FlatContent_0(
                        &raw mut t_1,
                    )
                };
                return;
            } else {
                *ret = {
                    let mut t_2 = rt::room!(String__FlatContent);
                    String__TryGetFlatContentFromDirectString_Lambda_1030::call(
                        &raw mut t_2,
                        &raw const (*dispatcher).base_Lambda_,
                        internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string),
                    );
                    __Cr_optional_695cf::<String__FlatContent, __optional_move_base_FlatContent_0>::new_FlatContent_0(
                        &raw mut t_2,
                    )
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
                        internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string),
                    );
                    __Cr_optional_695cf::<String__FlatContent, __optional_move_base_FlatContent_0>::new_FlatContent_0(
                        &raw mut t_3,
                    )
                };
                return;
            } else {
                *ret = {
                    let mut t_4 = rt::room!(String__FlatContent);
                    String__TryGetFlatContentFromDirectString_Lambda_1037::call(
                        &raw mut t_4,
                        &raw const (*dispatcher).base_Lambda___,
                        internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string),
                    );
                    __Cr_optional_695cf::<String__FlatContent, __optional_move_base_FlatContent_0>::new_FlatContent_0(
                        &raw mut t_4,
                    )
                };
                return;
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            *ret = __Cr_optional_695cf::<String__FlatContent, __optional_move_base_FlatContent_0>::__Cr_new_nullopt_t_77985(String__TryGetFlatContentFromDirectString_Lambda_1040::call(dispatcher as *const String__TryGetFlatContentFromDirectString_Lambda_1040, internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<ConsString>(internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string))));
            return;
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            *ret = __Cr_optional_695cf::<String__FlatContent, __optional_move_base_FlatContent_0>::__Cr_new_nullopt_t_77985(String__TryGetFlatContentFromDirectString_Lambda_1040::call(dispatcher as *const String__TryGetFlatContentFromDirectString_Lambda_1040, internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<SlicedString>(internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string))));
            return;
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            *ret = __Cr_optional_695cf::<String__FlatContent, __optional_move_base_FlatContent_0>::__Cr_new_nullopt_t_77985(String__TryGetFlatContentFromDirectString_Lambda_1040::call(dispatcher as *const String__TryGetFlatContentFromDirectString_Lambda_1040, internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<ThinString>(internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string))));
            return;
        }
        if !TryReportUnreachable(string, (*this).map_) {
            *ret = {
                let mut t_5 = rt::room!(String__FlatContent);
                String__TryGetFlatContentFromDirectString_Lambda_1026::call(
                    &raw mut t_5,
                    dispatcher as *const String__TryGetFlatContentFromDirectString_Lambda_1026,
                    internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                        GetReadOnlyRoots().empty_string(),
                    ),
                );
                __Cr_optional_695cf::<String__FlatContent, __optional_move_base_FlatContent_0>::new_FlatContent_0(
                    &raw mut t_5,
                )
            };
            return;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_2125(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut Overload_Lambda_Lambda_3b7c,
    ) -> optional_Tagged_ConsString {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1225::<ContainsOnlyOneByteHelper, *mut u32>::internal_call_Tagged_SeqOneByteString_const_0f08b(dispatcher as *const String__VisitFlat_Lambda_1225<ContainsOnlyOneByteHelper, *mut u32>, internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string)));
            } else {
                return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1231::<ContainsOnlyOneByteHelper, *mut u32>::internal_call_Tagged_SeqTwoByteString_const_8d2a1(&raw const (*dispatcher).base_Lambda_, internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string)));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1237::<ContainsOnlyOneByteHelper, *mut u32>::internal_call_Tagged_ExternalOneByteString_const_b7b2e(&raw const (*dispatcher).base_Lambda__, internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string)));
            } else {
                return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1242::<ContainsOnlyOneByteHelper, *mut u32>::internal_call_Tagged_ExternalTwoByteString_const_179fa(&raw const (*dispatcher).base_Lambda___, internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string)));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1256::<
                ContainsOnlyOneByteHelper,
            >::call(
                dispatcher as *const String__VisitFlat_Lambda_1256<ContainsOnlyOneByteHelper>,
                internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return optional_Tagged_ConsString::__Cr_new_nullopt_t_7c9c5(String__VisitFlat_Lambda_1247::<
                ContainsOnlyOneByteHelper,
            >::call(
                &raw const (*dispatcher).base_Lambda____,
                internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return optional_Tagged_ConsString::__Cr_new_nullopt_t_7c9c5(String__VisitFlat_Lambda_1252::<
                ContainsOnlyOneByteHelper,
            >::call(
                &raw const (*dispatcher).base_Lambda_____,
                internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
            ));
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1225::<
                ContainsOnlyOneByteHelper,
                *mut u32,
            >::internal_call_Tagged_SeqOneByteString_const_0f08b(
                dispatcher as *const String__VisitFlat_Lambda_1225<ContainsOnlyOneByteHelper, *mut u32>,
                internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                    GetReadOnlyRoots().empty_string(),
                ),
            ));
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_7d38(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut Overload_Lambda_Lambda_08a6,
    ) -> optional_Tagged_ConsString {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1225::<StringCharacterStream, *const u32>::internal_call_Tagged_SeqOneByteString_const_e63d9(dispatcher as *const String__VisitFlat_Lambda_1225<StringCharacterStream, *const u32>, internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string)));
            } else {
                return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1231::<StringCharacterStream, *const u32>::internal_call_Tagged_SeqTwoByteString_const_cbc98(&raw const (*dispatcher).base_Lambda_, internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string)));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1237::<StringCharacterStream, *const u32>::internal_call_Tagged_ExternalOneByteString_const_00b0f(&raw const (*dispatcher).base_Lambda__, internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string)));
            } else {
                return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1242::<StringCharacterStream, *const u32>::internal_call_Tagged_ExternalTwoByteString_const_6b242(&raw const (*dispatcher).base_Lambda___, internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string)));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1256::<
                StringCharacterStream,
            >::call(
                dispatcher as *const String__VisitFlat_Lambda_1256<StringCharacterStream>,
                internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return optional_Tagged_ConsString::__Cr_new_nullopt_t_7c9c5(String__VisitFlat_Lambda_1247::<
                StringCharacterStream,
            >::call(
                &raw const (*dispatcher).base_Lambda____,
                internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return optional_Tagged_ConsString::__Cr_new_nullopt_t_7c9c5(String__VisitFlat_Lambda_1252::<
                StringCharacterStream,
            >::call(
                &raw const (*dispatcher).base_Lambda_____,
                internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
            ));
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1225::<
                StringCharacterStream,
                *const u32,
            >::internal_call_Tagged_SeqOneByteString_const_e63d9(
                dispatcher as *const String__VisitFlat_Lambda_1225<StringCharacterStream, *const u32>,
                internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                    GetReadOnlyRoots().empty_string(),
                ),
            ));
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_bec9(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut Overload_Lambda_Lambda_e500,
    ) -> optional_Tagged_ConsString {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1225::<StringComparator_State, *const u32>::internal_call_Tagged_SeqOneByteString_const_47001(dispatcher as *const String__VisitFlat_Lambda_1225<StringComparator_State, *const u32>, internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string)));
            } else {
                return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1231::<StringComparator_State, *const u32>::internal_call_Tagged_SeqTwoByteString_const_92383(&raw const (*dispatcher).base_Lambda_, internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string)));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1237::<StringComparator_State, *const u32>::internal_call_Tagged_ExternalOneByteString_const_93cca(&raw const (*dispatcher).base_Lambda__, internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string)));
            } else {
                return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1242::<StringComparator_State, *const u32>::internal_call_Tagged_ExternalTwoByteString_const_b6e3b(&raw const (*dispatcher).base_Lambda___, internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string)));
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1256::<
                StringComparator_State,
            >::call(
                dispatcher as *const String__VisitFlat_Lambda_1256<StringComparator_State>,
                internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return optional_Tagged_ConsString::__Cr_new_nullopt_t_7c9c5(String__VisitFlat_Lambda_1247::<
                StringComparator_State,
            >::call(
                &raw const (*dispatcher).base_Lambda____,
                internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
            ));
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return optional_Tagged_ConsString::__Cr_new_nullopt_t_7c9c5(String__VisitFlat_Lambda_1252::<
                StringComparator_State,
            >::call(
                &raw const (*dispatcher).base_Lambda_____,
                internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
            ));
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return optional_Tagged_ConsString::__Cr_new_T_389_124fd(String__VisitFlat_Lambda_1225::<
                StringComparator_State,
                *const u32,
            >::internal_call_Tagged_SeqOneByteString_const_47001(
                dispatcher as *const String__VisitFlat_Lambda_1225<StringComparator_State, *const u32>,
                internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                    GetReadOnlyRoots().empty_string(),
                ),
            ));
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn internal_DispatchToSpecificType_Tagged_String__T_const_333_ed841<const N: i32>(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut absl_Overload_66449<
            String__IsEqualToImpl_Lambda_771<N, u16>,
            String__IsEqualToImpl_Lambda_775<N, u16>,
            String__IsEqualToImpl_Lambda_779<N, u16>,
            String__IsEqualToImpl_Lambda_782<N, u16>,
            String__IsEqualToImpl_Lambda_785<N, u16>,
            String__IsEqualToImpl_Lambda_790<N, u16>,
            String__IsEqualToImpl_Lambda_798<N, u16>,
        >,
    ) -> __Cr_optional_15d95<bool> {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                    String__IsEqualToImpl_Lambda_771::<N, u16>::internal_call_Tagged_SeqOneByteString_const_12f91(
                        dispatcher as *const String__IsEqualToImpl_Lambda_771<N, u16>,
                        internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string),
                    ),
                );
            } else {
                return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                    String__IsEqualToImpl_Lambda_775::<N, u16>::internal_call_Tagged_SeqTwoByteString_const_4eca3(
                        &raw const (*dispatcher).base_Lambda_,
                        internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string),
                    ),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                    String__IsEqualToImpl_Lambda_779::<N, u16>::internal_call_Tagged_ExternalOneByteString_const_22be3(
                        &raw const (*dispatcher).base_Lambda__,
                        internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string),
                    ),
                );
            } else {
                return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                    String__IsEqualToImpl_Lambda_782::<N, u16>::internal_call_Tagged_ExternalTwoByteString_const_13cd7(
                        &raw const (*dispatcher).base_Lambda___,
                        internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string),
                    ),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                String__IsEqualToImpl_Lambda_790::<N, u16>::internal_call_Tagged_ConsString_const_0121d(
                    &raw const (*dispatcher).base_Lambda_____,
                    internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
                ),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(
                String__IsEqualToImpl_Lambda_785::<N, u16>::call(
                    &raw const (*dispatcher).base_Lambda____,
                    internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
                ),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(
                String__IsEqualToImpl_Lambda_798::<N, u16>::call(
                    &raw const (*dispatcher).base_Lambda______,
                    internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
                ),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                String__IsEqualToImpl_Lambda_771::<N, u16>::internal_call_Tagged_SeqOneByteString_const_12f91(
                    dispatcher as *const String__IsEqualToImpl_Lambda_771<N, u16>,
                    internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                        GetReadOnlyRoots().empty_string(),
                    ),
                ),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn internal_DispatchToSpecificType_Tagged_String__T_const_333_0d4c5<const N: i32>(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut absl_Overload_66449<
            String__IsEqualToImpl_Lambda_771<N, i8>,
            String__IsEqualToImpl_Lambda_775<N, i8>,
            String__IsEqualToImpl_Lambda_779<N, i8>,
            String__IsEqualToImpl_Lambda_782<N, i8>,
            String__IsEqualToImpl_Lambda_785<N, i8>,
            String__IsEqualToImpl_Lambda_790<N, i8>,
            String__IsEqualToImpl_Lambda_798<N, i8>,
        >,
    ) -> __Cr_optional_15d95<bool> {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                    String__IsEqualToImpl_Lambda_771::<N, i8>::internal_call_Tagged_SeqOneByteString_const_29f57(
                        dispatcher as *const String__IsEqualToImpl_Lambda_771<N, i8>,
                        internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string),
                    ),
                );
            } else {
                return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                    String__IsEqualToImpl_Lambda_775::<N, i8>::internal_call_Tagged_SeqTwoByteString_const_7a4f7(
                        &raw const (*dispatcher).base_Lambda_,
                        internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string),
                    ),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                    String__IsEqualToImpl_Lambda_779::<N, i8>::internal_call_Tagged_ExternalOneByteString_const_54f5d(
                        &raw const (*dispatcher).base_Lambda__,
                        internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string),
                    ),
                );
            } else {
                return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                    String__IsEqualToImpl_Lambda_782::<N, i8>::internal_call_Tagged_ExternalTwoByteString_const_9e033(
                        &raw const (*dispatcher).base_Lambda___,
                        internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string),
                    ),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                String__IsEqualToImpl_Lambda_790::<N, i8>::internal_call_Tagged_ConsString_const_af2ff(
                    &raw const (*dispatcher).base_Lambda_____,
                    internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
                ),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(
                String__IsEqualToImpl_Lambda_785::<N, i8>::call(
                    &raw const (*dispatcher).base_Lambda____,
                    internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
                ),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(
                String__IsEqualToImpl_Lambda_798::<N, i8>::call(
                    &raw const (*dispatcher).base_Lambda______,
                    internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
                ),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                String__IsEqualToImpl_Lambda_771::<N, i8>::internal_call_Tagged_SeqOneByteString_const_29f57(
                    dispatcher as *const String__IsEqualToImpl_Lambda_771<N, i8>,
                    internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                        GetReadOnlyRoots().empty_string(),
                    ),
                ),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn internal_DispatchToSpecificType_Tagged_String__T_const_333_56b3b<const N: i32>(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut absl_Overload_66449<
            String__IsEqualToImpl_Lambda_771<N, u8>,
            String__IsEqualToImpl_Lambda_775<N, u8>,
            String__IsEqualToImpl_Lambda_779<N, u8>,
            String__IsEqualToImpl_Lambda_782<N, u8>,
            String__IsEqualToImpl_Lambda_785<N, u8>,
            String__IsEqualToImpl_Lambda_790<N, u8>,
            String__IsEqualToImpl_Lambda_798<N, u8>,
        >,
    ) -> __Cr_optional_15d95<bool> {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                    String__IsEqualToImpl_Lambda_771::<N, u8>::internal_call_Tagged_SeqOneByteString_const_5b0c5(
                        dispatcher as *const String__IsEqualToImpl_Lambda_771<N, u8>,
                        internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string),
                    ),
                );
            } else {
                return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                    String__IsEqualToImpl_Lambda_775::<N, u8>::internal_call_Tagged_SeqTwoByteString_const_684e9(
                        &raw const (*dispatcher).base_Lambda_,
                        internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string),
                    ),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                    String__IsEqualToImpl_Lambda_779::<N, u8>::internal_call_Tagged_ExternalOneByteString_const_4df21(
                        &raw const (*dispatcher).base_Lambda__,
                        internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string),
                    ),
                );
            } else {
                return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                    String__IsEqualToImpl_Lambda_782::<N, u8>::internal_call_Tagged_ExternalTwoByteString_const_dfd4b(
                        &raw const (*dispatcher).base_Lambda___,
                        internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string),
                    ),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                String__IsEqualToImpl_Lambda_790::<N, u8>::internal_call_Tagged_ConsString_const_c1fab(
                    &raw const (*dispatcher).base_Lambda_____,
                    internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
                ),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(
                String__IsEqualToImpl_Lambda_785::<N, u8>::call(
                    &raw const (*dispatcher).base_Lambda____,
                    internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
                ),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(
                String__IsEqualToImpl_Lambda_798::<N, u8>::call(
                    &raw const (*dispatcher).base_Lambda______,
                    internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
                ),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(
                String__IsEqualToImpl_Lambda_771::<N, u8>::internal_call_Tagged_SeqOneByteString_const_5b0c5(
                    dispatcher as *const String__IsEqualToImpl_Lambda_771<N, u8>,
                    internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                        GetReadOnlyRoots().empty_string(),
                    ),
                ),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_7ca6(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut Overload_Lambda_Lambda_984f,
    ) -> *const u8 {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__AddressOfCharacterAt_Lambda_2453::call(
                    dispatcher as *const String__AddressOfCharacterAt_Lambda_2453,
                    internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string),
                );
            } else {
                return String__AddressOfCharacterAt_Lambda_2457::call(
                    &raw const (*dispatcher).base_Lambda_,
                    internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__AddressOfCharacterAt_Lambda_2461::call(
                    &raw const (*dispatcher).base_Lambda__,
                    internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string),
                );
            } else {
                return String__AddressOfCharacterAt_Lambda_2465::call(
                    &raw const (*dispatcher).base_Lambda___,
                    internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return String__AddressOfCharacterAt_Lambda_2469::call(
                dispatcher as *const String__AddressOfCharacterAt_Lambda_2469,
                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<ConsString>(
                    internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
                ),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return String__AddressOfCharacterAt_Lambda_2469::call(
                dispatcher as *const String__AddressOfCharacterAt_Lambda_2469,
                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<SlicedString>(
                    internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
                ),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return String__AddressOfCharacterAt_Lambda_2469::call(
                dispatcher as *const String__AddressOfCharacterAt_Lambda_2469,
                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<ThinString>(
                    internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
                ),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return String__AddressOfCharacterAt_Lambda_2453::call(
                dispatcher as *const String__AddressOfCharacterAt_Lambda_2453,
                internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                    GetReadOnlyRoots().empty_string(),
                ),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_f852(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut Overload_Lambda_Lambda_2ae9,
    ) -> bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__WriteToFlat_Lambda_821::<u8>::internal_call_Tagged_SeqOneByteString_const_0e9f1(
                    dispatcher as *const String__WriteToFlat_Lambda_821<u8>,
                    internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string),
                );
            } else {
                return String__WriteToFlat_Lambda_828::<u8>::internal_call_Tagged_SeqTwoByteString_const_5be19(
                    &raw const (*dispatcher).base_Lambda_,
                    internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__WriteToFlat_Lambda_835::<u8>::internal_call_Tagged_ExternalOneByteString_const_a5b3d(
                    &raw const (*dispatcher).base_Lambda__,
                    internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string),
                );
            } else {
                return String__WriteToFlat_Lambda_841::<u8>::internal_call_Tagged_ExternalTwoByteString_const_57c58(
                    &raw const (*dispatcher).base_Lambda___,
                    internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return String__WriteToFlat_Lambda_847::<u8>::internal_call_Tagged_ConsString_const_9782a(
                &raw const (*dispatcher).base_Lambda____,
                internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return String__WriteToFlat_Lambda_910::<u8>::call(
                &raw const (*dispatcher).base_Lambda_____,
                internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return String__WriteToFlat_Lambda_917::<u8>::call(
                &raw const (*dispatcher).base_Lambda______,
                internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return String__WriteToFlat_Lambda_821::<u8>::internal_call_Tagged_SeqOneByteString_const_0e9f1(
                dispatcher as *const String__WriteToFlat_Lambda_821<u8>,
                internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                    GetReadOnlyRoots().empty_string(),
                ),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_5487(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut Overload_Lambda_Lambda_9449,
    ) -> bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__WriteToFlat_Lambda_821::<u16>::internal_call_Tagged_SeqOneByteString_const_1a858(
                    dispatcher as *const String__WriteToFlat_Lambda_821<u16>,
                    internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string),
                );
            } else {
                return String__WriteToFlat_Lambda_828::<u16>::internal_call_Tagged_SeqTwoByteString_const_6ba72(
                    &raw const (*dispatcher).base_Lambda_,
                    internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return String__WriteToFlat_Lambda_835::<u16>::internal_call_Tagged_ExternalOneByteString_const_6fcb0(
                    &raw const (*dispatcher).base_Lambda__,
                    internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string),
                );
            } else {
                return String__WriteToFlat_Lambda_841::<u16>::internal_call_Tagged_ExternalTwoByteString_const_a7952(
                    &raw const (*dispatcher).base_Lambda___,
                    internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return String__WriteToFlat_Lambda_847::<u16>::internal_call_Tagged_ConsString_const_1227c(
                &raw const (*dispatcher).base_Lambda____,
                internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return String__WriteToFlat_Lambda_910::<u16>::call(
                &raw const (*dispatcher).base_Lambda_____,
                internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return String__WriteToFlat_Lambda_917::<u16>::call(
                &raw const (*dispatcher).base_Lambda______,
                internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return String__WriteToFlat_Lambda_821::<u16>::internal_call_Tagged_SeqOneByteString_const_1a858(
                dispatcher as *const String__WriteToFlat_Lambda_821<u16>,
                internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                    GetReadOnlyRoots().empty_string(),
                ),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_7876(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut Overload_Lambda_Lambda_6273,
    ) -> *mut u8 {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return WriteNonConsToFlat2_Lambda_940::<u8>::local_call_Tagged_SeqOneByteString_const_81b09(
                    dispatcher as *const WriteNonConsToFlat2_Lambda_940<u8>,
                    internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string),
                );
            } else {
                return WriteNonConsToFlat2_Lambda_944::<u8>::local_call_Tagged_SeqTwoByteString_const_88b6a(
                    &raw const (*dispatcher).base_Lambda_,
                    internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return WriteNonConsToFlat2_Lambda_948::<u8>::local_call_Tagged_ExternalOneByteString_const_7b7a9(
                    &raw const (*dispatcher).base_Lambda__,
                    internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string),
                );
            } else {
                return WriteNonConsToFlat2_Lambda_952::<u8>::local_call_Tagged_ExternalTwoByteString_const_89a0e(
                    &raw const (*dispatcher).base_Lambda___,
                    internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return WriteNonConsToFlat2_Lambda_967::<u8>::call(
                dispatcher as *const WriteNonConsToFlat2_Lambda_967<u8>,
                internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return WriteNonConsToFlat2_Lambda_956::<u8>::local_call_Tagged_SlicedString_const_1b882(
                &raw const (*dispatcher).base_Lambda____,
                internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return WriteNonConsToFlat2_Lambda_962::<u8>::local_call_Tagged_ThinString_const_5f814(
                &raw const (*dispatcher).base_Lambda_____,
                internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return WriteNonConsToFlat2_Lambda_940::<u8>::local_call_Tagged_SeqOneByteString_const_81b09(
                dispatcher as *const WriteNonConsToFlat2_Lambda_940<u8>,
                internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                    GetReadOnlyRoots().empty_string(),
                ),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_050a(
        this: *const Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        dispatcher: *mut Overload_Lambda_Lambda_4747,
    ) -> *mut u16 {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject((*this).map_.base.base.ptr());
        if map <= kUniqueMapRangeOfStringType::kSeqString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return WriteNonConsToFlat2_Lambda_940::<u16>::local_call_Tagged_SeqOneByteString_const_6a50c(
                    dispatcher as *const WriteNonConsToFlat2_Lambda_940<u16>,
                    internal_UncheckedCast_T_244_a746d::<String_, SeqOneByteString>(string),
                );
            } else {
                return WriteNonConsToFlat2_Lambda_944::<u16>::local_call_Tagged_SeqTwoByteString_const_276e7(
                    &raw const (*dispatcher).base_Lambda_,
                    internal_UncheckedCast_T_244_a746d::<String_, SeqTwoByteString>(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kExternalString.second {
            if (map & kStringMapEncodingMask) == kOneByteStringMapBit {
                return WriteNonConsToFlat2_Lambda_948::<u16>::local_call_Tagged_ExternalOneByteString_const_a52f8(
                    &raw const (*dispatcher).base_Lambda__,
                    internal_UncheckedCast_T_244_a746d::<String_, ExternalOneByteString>(string),
                );
            } else {
                return WriteNonConsToFlat2_Lambda_952::<u16>::local_call_Tagged_ExternalTwoByteString_const_d11e7(
                    &raw const (*dispatcher).base_Lambda___,
                    internal_UncheckedCast_T_244_a746d::<String_, ExternalTwoByteString>(string),
                );
            }
        }
        if map <= kUniqueMapRangeOfStringType::kConsString.second {
            return WriteNonConsToFlat2_Lambda_967::<u16>::call(
                dispatcher as *const WriteNonConsToFlat2_Lambda_967<u16>,
                internal_UncheckedCast_T_244_a746d::<String_, ConsString>(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kSlicedString.second {
            return WriteNonConsToFlat2_Lambda_956::<u16>::local_call_Tagged_SlicedString_const_f9296(
                &raw const (*dispatcher).base_Lambda____,
                internal_UncheckedCast_T_244_a746d::<String_, SlicedString>(string),
            );
        }
        if map <= kUniqueMapRangeOfStringType::kThinString.second {
            return WriteNonConsToFlat2_Lambda_962::<u16>::local_call_Tagged_ThinString_const_6cd5b(
                &raw const (*dispatcher).base_Lambda_____,
                internal_UncheckedCast_T_244_a746d::<String_, ThinString>(string),
            );
        }
        if !TryReportUnreachable(string, (*this).map_) {
            return WriteNonConsToFlat2_Lambda_940::<u16>::local_call_Tagged_SeqOneByteString_const_6a50c(
                dispatcher as *const WriteNonConsToFlat2_Lambda_940<u16>,
                internal_UncheckedCast_T_244_a5e81::<InternalizedString, SeqOneByteString>(
                    GetReadOnlyRoots().empty_string(),
                ),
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
    /// Run different behavior for each concrete string class type, to a
    /// dispatcher which is overloaded on that class.
    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_Lambda(this: *const Self, dispatcher: *mut String__GetImpl_Lambda) -> i32 {
        StringShape::DispatchToSpecificType_Lambda(
            &StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_e6ea(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_2a24,
    ) -> FastJsonStringifierResult {
        StringShape::DispatchToSpecificType_5458(
            &StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_188d(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_6b78,
    ) -> FastJsonStringifierResult {
        StringShape::DispatchToSpecificType_688b(
            &StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_Overload_Lambda_Lambda_Lambda(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_Lambda,
    ) -> bool {
        StringShape::DispatchToSpecificType_Overload_Lambda_Lambda_Lambda(
            &StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_466c(
        ret: *mut __Cr_optional_695cf<String__FlatContent, __optional_move_base_FlatContent_0>,
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_3d9e,
    ) {
        StringShape::DispatchToSpecificType_2fc4(
            ret,
            &StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dispatcher,
        );
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_74a5(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_3b7c,
    ) -> optional_Tagged_ConsString {
        StringShape::DispatchToSpecificType_2125(
            &StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_27c0(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_08a6,
    ) -> optional_Tagged_ConsString {
        StringShape::DispatchToSpecificType_7d38(
            &StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_4930(
        this: *const Self,
        dispatcher: *mut Overload_Lambda_Lambda_e500,
    ) -> optional_Tagged_ConsString {
        StringShape::DispatchToSpecificType_bec9(
            &StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_DispatchToSpecificType_T_const_515_5ba89<const N: i32>(
        this: *const Self,
        dispatcher: *mut absl_Overload_66449<
            String__IsEqualToImpl_Lambda_771<N, u16>,
            String__IsEqualToImpl_Lambda_775<N, u16>,
            String__IsEqualToImpl_Lambda_779<N, u16>,
            String__IsEqualToImpl_Lambda_782<N, u16>,
            String__IsEqualToImpl_Lambda_785<N, u16>,
            String__IsEqualToImpl_Lambda_790<N, u16>,
            String__IsEqualToImpl_Lambda_798<N, u16>,
        >,
    ) -> __Cr_optional_15d95<bool> {
        StringShape::internal_DispatchToSpecificType_Tagged_String__T_const_333_ed841::<N>(
            &StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_DispatchToSpecificType_T_const_515_19f89<const N: i32>(
        this: *const Self,
        dispatcher: *mut absl_Overload_66449<
            String__IsEqualToImpl_Lambda_771<N, i8>,
            String__IsEqualToImpl_Lambda_775<N, i8>,
            String__IsEqualToImpl_Lambda_779<N, i8>,
            String__IsEqualToImpl_Lambda_782<N, i8>,
            String__IsEqualToImpl_Lambda_785<N, i8>,
            String__IsEqualToImpl_Lambda_790<N, i8>,
            String__IsEqualToImpl_Lambda_798<N, i8>,
        >,
    ) -> __Cr_optional_15d95<bool> {
        StringShape::internal_DispatchToSpecificType_Tagged_String__T_const_333_0d4c5::<N>(
            &StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_DispatchToSpecificType_T_const_515_9c797<const N: i32>(
        this: *const Self,
        dispatcher: *mut absl_Overload_66449<
            String__IsEqualToImpl_Lambda_771<N, u8>,
            String__IsEqualToImpl_Lambda_775<N, u8>,
            String__IsEqualToImpl_Lambda_779<N, u8>,
            String__IsEqualToImpl_Lambda_782<N, u8>,
            String__IsEqualToImpl_Lambda_785<N, u8>,
            String__IsEqualToImpl_Lambda_790<N, u8>,
            String__IsEqualToImpl_Lambda_798<N, u8>,
        >,
    ) -> __Cr_optional_15d95<bool> {
        StringShape::internal_DispatchToSpecificType_Tagged_String__T_const_333_56b3b::<N>(
            &StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dispatcher,
        )
    }

    /// Check if this string matches the given vector of characters, either as a
    /// whole string or just a prefix.
    ///
    /// This is main-thread only, like the Isolate* overload, but additionally
    /// computes the PtrComprCageBase for IsEqualToImpl.
    #[inline]
    pub unsafe fn IsEqualTo_Vector_const_i8<const kEqType: i32>(
        this: *const Self,
        str_: base_Vector_d161b<i8>,
    ) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::IsEqualToImpl::<kEqType>(this, str_, t_1.live())
    }

    /// Convenience method for the above using std::string_view instead.
    #[inline]
    pub unsafe fn IsEqualTo<const kEqType: i32>(
        this: *const Self,
        str_: basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        Self::IsEqualTo_Vector_const_i8::<kEqType>(this, base_Vector_d161b::<i8>::new_T_usize(str_.data(), str_.size()))
    }

    /// Implementation of the IsEqualTo() public methods. Do not use directly.
    #[inline(always)]
    pub unsafe fn IsEqualToImpl<const kEqType: i32>(
        this: *const Self,
        mut str_: base_Vector_d161b<i8>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let mut len = str_.size();
        match kEqType as String__EqualityType {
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
        let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut slice_offset: u32 = 0;
        let mut string = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this);
        let mut data = str_.data();
        loop {
            let mut ret_: __Cr_optional_15d95<bool> = {
                let mut t_1 = rt::room::<
                    absl_Overload_66449<
                        String__IsEqualToImpl_Lambda_771<kEqType, i8>,
                        String__IsEqualToImpl_Lambda_775<kEqType, i8>,
                        String__IsEqualToImpl_Lambda_779<kEqType, i8>,
                        String__IsEqualToImpl_Lambda_782<kEqType, i8>,
                        String__IsEqualToImpl_Lambda_785<kEqType, i8>,
                        String__IsEqualToImpl_Lambda_790<kEqType, i8>,
                        String__IsEqualToImpl_Lambda_798<kEqType, i8>,
                    >,
                >();
                Self::internal_DispatchToSpecificType_T_const_515_19f89::<kEqType>(string.op_arrow(), {
                    absl_Overload_66449::<
                        String__IsEqualToImpl_Lambda_771<kEqType, i8>,
                        String__IsEqualToImpl_Lambda_775<kEqType, i8>,
                        String__IsEqualToImpl_Lambda_779<kEqType, i8>,
                        String__IsEqualToImpl_Lambda_782<kEqType, i8>,
                        String__IsEqualToImpl_Lambda_785<kEqType, i8>,
                        String__IsEqualToImpl_Lambda_790<kEqType, i8>,
                        String__IsEqualToImpl_Lambda_798<kEqType, i8>,
                    >::ctor(
                        &raw mut t_1,
                        String__IsEqualToImpl_Lambda_771::<kEqType, i8> {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_Lambda_775::<kEqType, i8> {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_Lambda_779::<kEqType, i8> {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_Lambda_782::<kEqType, i8> {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_Lambda_785::<kEqType, i8> {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                        String__IsEqualToImpl_Lambda_790::<kEqType, i8> { str_: &raw mut str_, access_guard },
                        String__IsEqualToImpl_Lambda_798::<kEqType, i8> {
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                    );
                    &raw mut t_1
                })
            };
            if ret_.__Cr_to_bool_const_b2e93() {
                return *__Cr_optional_15d95::<bool>::__Cr_value_f7c19(&raw mut ret_);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn IsEqualToImpl_Vector_const_u8<const kEqType: i32>(
        this: *const Self,
        mut str_: base_Vector_d161b<u8>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let mut len = str_.size();
        match kEqType as String__EqualityType {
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
        let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut slice_offset: u32 = 0;
        let mut string = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this);
        let mut data = str_.data();
        loop {
            let mut ret_: __Cr_optional_15d95<bool> = {
                let mut t_1 = rt::room::<
                    absl_Overload_66449<
                        String__IsEqualToImpl_Lambda_771<kEqType, u8>,
                        String__IsEqualToImpl_Lambda_775<kEqType, u8>,
                        String__IsEqualToImpl_Lambda_779<kEqType, u8>,
                        String__IsEqualToImpl_Lambda_782<kEqType, u8>,
                        String__IsEqualToImpl_Lambda_785<kEqType, u8>,
                        String__IsEqualToImpl_Lambda_790<kEqType, u8>,
                        String__IsEqualToImpl_Lambda_798<kEqType, u8>,
                    >,
                >();
                Self::internal_DispatchToSpecificType_T_const_515_9c797::<kEqType>(string.op_arrow(), {
                    absl_Overload_66449::<
                        String__IsEqualToImpl_Lambda_771<kEqType, u8>,
                        String__IsEqualToImpl_Lambda_775<kEqType, u8>,
                        String__IsEqualToImpl_Lambda_779<kEqType, u8>,
                        String__IsEqualToImpl_Lambda_782<kEqType, u8>,
                        String__IsEqualToImpl_Lambda_785<kEqType, u8>,
                        String__IsEqualToImpl_Lambda_790<kEqType, u8>,
                        String__IsEqualToImpl_Lambda_798<kEqType, u8>,
                    >::ctor(
                        &raw mut t_1,
                        String__IsEqualToImpl_Lambda_771::<kEqType, u8> {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_Lambda_775::<kEqType, u8> {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_Lambda_779::<kEqType, u8> {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_Lambda_782::<kEqType, u8> {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_Lambda_785::<kEqType, u8> {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                        String__IsEqualToImpl_Lambda_790::<kEqType, u8> { str_: &raw mut str_, access_guard },
                        String__IsEqualToImpl_Lambda_798::<kEqType, u8> {
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                    );
                    &raw mut t_1
                })
            };
            if ret_.__Cr_to_bool_const_b2e93() {
                return *__Cr_optional_15d95::<bool>::__Cr_value_f7c19(&raw mut ret_);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn IsEqualToImpl_Vector_const_u16<const kEqType: i32>(
        this: *const Self,
        mut str_: base_Vector_d161b<u16>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let mut len = str_.size();
        match kEqType as String__EqualityType {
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
        let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut slice_offset: u32 = 0;
        let mut string = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this);
        let mut data = str_.data();
        loop {
            let mut ret_: __Cr_optional_15d95<bool> = {
                let mut t_1 = rt::room::<
                    absl_Overload_66449<
                        String__IsEqualToImpl_Lambda_771<kEqType, u16>,
                        String__IsEqualToImpl_Lambda_775<kEqType, u16>,
                        String__IsEqualToImpl_Lambda_779<kEqType, u16>,
                        String__IsEqualToImpl_Lambda_782<kEqType, u16>,
                        String__IsEqualToImpl_Lambda_785<kEqType, u16>,
                        String__IsEqualToImpl_Lambda_790<kEqType, u16>,
                        String__IsEqualToImpl_Lambda_798<kEqType, u16>,
                    >,
                >();
                Self::internal_DispatchToSpecificType_T_const_515_5ba89::<kEqType>(string.op_arrow(), {
                    absl_Overload_66449::<
                        String__IsEqualToImpl_Lambda_771<kEqType, u16>,
                        String__IsEqualToImpl_Lambda_775<kEqType, u16>,
                        String__IsEqualToImpl_Lambda_779<kEqType, u16>,
                        String__IsEqualToImpl_Lambda_782<kEqType, u16>,
                        String__IsEqualToImpl_Lambda_785<kEqType, u16>,
                        String__IsEqualToImpl_Lambda_790<kEqType, u16>,
                        String__IsEqualToImpl_Lambda_798<kEqType, u16>,
                    >::ctor(
                        &raw mut t_1,
                        String__IsEqualToImpl_Lambda_771::<kEqType, u16> {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_Lambda_775::<kEqType, u16> {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_Lambda_779::<kEqType, u16> {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_Lambda_782::<kEqType, u16> {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        String__IsEqualToImpl_Lambda_785::<kEqType, u16> {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                        String__IsEqualToImpl_Lambda_790::<kEqType, u16> { str_: &raw mut str_, access_guard },
                        String__IsEqualToImpl_Lambda_798::<kEqType, u16> {
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                    );
                    &raw mut t_1
                })
            };
            if ret_.__Cr_to_bool_const_b2e93() {
                return *__Cr_optional_15d95::<bool>::__Cr_value_f7c19(&raw mut ret_);
            }
        }
    }

    /// Externalization.
    pub unsafe fn MarkForExternalizationDuringGC<T: Copy, const N: bool>(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut T,
    ) -> bool {
        let mut raw_hash = Name::raw_hash_field_AcquireLoadTag(this as *const Name, kAcquireLoad);
        if Name::IsExternalForwardingIndex(raw_hash) {
            return false;
        }
        if Name::IsInternalizedForwardingIndex(raw_hash) {
            let forwarding_index =
                BitField_u32_4_28::base_decode_u32_f0a0f::<{ base_kMask_d2c8d }, { base_kShift_148a0 }>(raw_hash)
                    as i32;
            if !StringForwardingTable::TryUpdateExternalResource::<T, N>(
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
            raw_hash = BitField_bool_3_1::update_u32_bool::<
                { BitField_bool_3_1::base_kMask_5ca20 },
                { base_kShift_26d4c },
            >(raw_hash, true);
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
        let forwarding_index = StringForwardingTable::AddExternalResourceAndHash::<T, N>(
            Isolate::string_forwarding_table(isolate),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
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

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_5bc0(this: *const Self, dispatcher: *mut Overload_Lambda_Lambda_2ae9) -> bool {
        StringShape::DispatchToSpecificType_f852(
            &StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dispatcher,
        )
    }

    #[inline(always)]
    pub unsafe fn DispatchToSpecificType_a650(this: *const Self, dispatcher: *mut Overload_Lambda_Lambda_9449) -> bool {
        StringShape::DispatchToSpecificType_5487(
            &StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            dispatcher,
        )
    }

    /// Returns whether this string has only one-byte chars, i.e. all of them can
    /// be one-byte encoded.  This might be the case even if the string is
    /// two-byte.  Such strings may appear when the embedder prefers
    /// two-byte external representations even for one-byte data.
    #[inline]
    pub unsafe fn IsOneByteRepresentation(this: *const Self) -> bool {
        IsOneByteString(HeapObject::map(&raw const (*this).base.base.base))
    }

    #[inline]
    pub unsafe fn IsTwoByteRepresentation(this: *const Self) -> bool {
        IsTwoByteString(HeapObject::map(&raw const (*this).base.base.base))
    }

    /// Cons and slices have an encoding flag that may not represent the actual
    /// encoding of the underlying string.  This is taken into account here.
    /// This function is static because that helps it get inlined.
    /// Requires: string.IsFlat()
    #[inline]
    pub unsafe fn IsOneByteRepresentationUnderneath(
        mut string: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
    ) -> bool {
        loop {
            let type_ = Map::instance_type(HeapObject::map(string.op_arrow() as *const HeapObject).op_arrow()) as u32;
            match type_ & (kIsIndirectStringMask | kStringEncodingMask) {
                kOneByteStringTag => return true,
                kTwoByteStringTag => return false,
                // Cons, sliced, thin, strings need to go deeper.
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
pub struct SequentialStringKey<Char> {
    pub base: StringTableKey,
    pub chars_: base_Vector_d161b<Char>,
    pub one_byte_content_: __Cr_optional_15d95<bool>,
    pub internalized_string_: DirectHandle<InternalizedString>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequentialStringKey_vtable<Char> {
    pub destroy: unsafe fn(*mut SequentialStringKey<Char>),
    pub delete: unsafe fn(*mut SequentialStringKey<Char>),
    pub IsThinString: unsafe fn(*mut SequentialStringKey<Char>) -> bool,
    pub UnwrapThinString:
        unsafe fn(*mut SequentialStringKey<Char>) -> internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
}

pub static OneByteStringKey_VTABLE: rt::Const<(rt::VTable<SequentialStringKey_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SequentialStringKey_vtable::<u8> {
            destroy: SequentialStringKey::<u8>::internal_dtor_3f019,
            delete: |p0| unsafe {
                SequentialStringKey::<u8>::internal_dtor_3f019(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsThinString: |p0| unsafe { StringTableKey::IsThinString(p0 as *mut StringTableKey) },
            UnwrapThinString: |p0| unsafe { StringTableKey::UnwrapThinString(p0 as *mut StringTableKey) },
        },
    },));

impl SequentialStringKey<u8> {
    #[inline]
    pub unsafe fn internal_dtor_3f019(this: *mut Self) { StringTableKey::dtor(this as *mut StringTableKey); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, chars: base_Vector_d161b<u8>, seed: HashSeed) {
        *(this as *mut StringTableKey) = StringTableKey::new(0, chars.length() as u32);
        (*this).base.vptr = &raw const OneByteStringKey_VTABLE.0.0.slots as *const rt::Table;
        (*this).chars_ = chars;
        (*this).one_byte_content_ = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).internalized_string_ = DirectHandle::<InternalizedString>::new();
        let raw_hash_field = StringHasher::HashSequentialString_u8(
            chars.begin(),
            chars.length() as u32,
            seed,
            &raw mut (*this).one_byte_content_,
        );
        StringTableKey::set_raw_hash_field(this as *mut StringTableKey, raw_hash_field);
    }

    #[inline]
    pub unsafe fn new(raw_hash_field: i32, chars: base_Vector_d161b<u8>, convert: bool) -> Self {
        let mut this = Self {
            base: StringTableKey::new(raw_hash_field as u32, chars.length() as u32),
            chars_: chars,
            one_byte_content_: __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(size_of::<u8>() == 1 || convert),
            internalized_string_: DirectHandle::<InternalizedString>::new(),
        };
        this.base.vptr = &raw const OneByteStringKey_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_IsMatch_Isolate_Isolate_ptr_Tagged_String__583_1e65e(
        this: *mut Self,
        isolate: *mut Isolate,
        s: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        String_::IsEqualTo_2_u8(s.op_arrow(), (*this).chars_, isolate)
    }

    #[inline]
    pub unsafe fn internal_IsMatch_LocalIsolate_LocalIsolate_ptr_Tagged_String__583_9966f(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        s: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        String_::IsEqualTo_2_u8_LocalIsolate_ptr(s.op_arrow(), (*this).chars_, isolate)
    }

    #[inline]
    pub unsafe fn internal_PrepareForInsertion_Isolate_Isolate_ptr_588_320b5(this: *mut Self, isolate: *mut Isolate) {
        (*this).internalized_string_ = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewOneByteInternalizedString_Vector_const_u8_u32_acd29(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                base_Vector_d161b::<u8>::cast_const_u8((*this).chars_),
                StringTableKey::raw_hash_field(this as *const StringTableKey),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_PrepareForInsertion_LocalIsolate_LocalIsolate_ptr_588_97833(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) {
        (*this).internalized_string_ = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(
            FactoryBase::<LocalFactory>::internal_NewOneByteInternalizedString_Vector_const_u8_u32_1a505(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                base_Vector_d161b::<u8>::cast_const_u8((*this).chars_),
                StringTableKey::raw_hash_field(this as *const StringTableKey),
            ),
        );
    }
}

pub static TwoByteStringKey_VTABLE: rt::Const<(rt::VTable<SequentialStringKey_vtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SequentialStringKey_vtable::<u16> {
            destroy: SequentialStringKey::<u16>::internal_dtor_788c5,
            delete: |p0| unsafe {
                SequentialStringKey::<u16>::internal_dtor_788c5(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsThinString: |p0| unsafe { StringTableKey::IsThinString(p0 as *mut StringTableKey) },
            UnwrapThinString: |p0| unsafe { StringTableKey::UnwrapThinString(p0 as *mut StringTableKey) },
        },
    },));

impl SequentialStringKey<u16> {
    #[inline]
    pub unsafe fn internal_dtor_788c5(this: *mut Self) { StringTableKey::dtor(this as *mut StringTableKey); }

    #[inline]
    pub unsafe fn ctor_Vector_const_u16(this: *mut Self, chars: base_Vector_d161b<u16>, seed: HashSeed) {
        *(this as *mut StringTableKey) = StringTableKey::new(0, chars.length() as u32);
        (*this).base.vptr = &raw const TwoByteStringKey_VTABLE.0.0.slots as *const rt::Table;
        (*this).chars_ = chars;
        (*this).one_byte_content_ = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).internalized_string_ = DirectHandle::<InternalizedString>::new();
        let raw_hash_field = StringHasher::HashSequentialString_u16(
            chars.begin(),
            chars.length() as u32,
            seed,
            &raw mut (*this).one_byte_content_,
        );
        StringTableKey::set_raw_hash_field(this as *mut StringTableKey, raw_hash_field);
    }

    #[inline]
    pub unsafe fn new_Vector_const_u16(raw_hash_field: i32, chars: base_Vector_d161b<u16>, convert: bool) -> Self {
        let mut this = Self {
            base: StringTableKey::new(raw_hash_field as u32, chars.length() as u32),
            chars_: chars,
            one_byte_content_: __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(size_of::<u16>() == 1 || convert),
            internalized_string_: DirectHandle::<InternalizedString>::new(),
        };
        this.base.vptr = &raw const TwoByteStringKey_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_IsMatch_Isolate_Isolate_ptr_Tagged_String__583_5bd2c(
        this: *mut Self,
        isolate: *mut Isolate,
        s: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        String_::IsEqualTo_2_u16(s.op_arrow(), (*this).chars_, isolate)
    }

    #[inline]
    pub unsafe fn internal_IsMatch_LocalIsolate_LocalIsolate_ptr_Tagged_String__583_d45fb(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        s: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        String_::IsEqualTo_2_u16_LocalIsolate_ptr(s.op_arrow(), (*this).chars_, isolate)
    }

    #[inline]
    pub unsafe fn internal_PrepareForInsertion_Isolate_Isolate_ptr_588_32b56(this: *mut Self, isolate: *mut Isolate) {
        let is_one_byte: bool = if (*this).one_byte_content_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut (*this).one_byte_content_)
        } else {
            IsOnly8Bit((*this).chars_.begin(), (*this).chars_.length() as u32)
        };
        if is_one_byte {
            (*this).internalized_string_ =
                FactoryBase::<Factory>::internal_NewOneByteInternalizedStringFromTwoByte_Vector_const_u16_u32_999ef(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    base_Vector_d161b::<u16>::cast_const_u16((*this).chars_),
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                );
        } else {
            (*this).internalized_string_ = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewTwoByteInternalizedString_Vector_const_u16_u32_2d810(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    base_Vector_d161b::<u16>::cast_const_u16((*this).chars_),
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_PrepareForInsertion_LocalIsolate_LocalIsolate_ptr_588_cee26(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) {
        let is_one_byte: bool = if (*this).one_byte_content_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut (*this).one_byte_content_)
        } else {
            IsOnly8Bit((*this).chars_.begin(), (*this).chars_.length() as u32)
        };
        if is_one_byte {
            (*this).internalized_string_ = FactoryBase::<LocalFactory>::internal_NewOneByteInternalizedStringFromTwoByte_Vector_const_u16_u32_0109c(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, base_Vector_d161b::<u16>::cast_const_u16((*this).chars_), StringTableKey::raw_hash_field(this as *const StringTableKey));
        } else {
            (*this).internalized_string_ = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(
                FactoryBase::<LocalFactory>::internal_NewTwoByteInternalizedString_Vector_const_u16_u32_82ba2(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                    base_Vector_d161b::<u16>::cast_const_u16((*this).chars_),
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
        }
    }
}

impl<Char: Copy> SequentialStringKey<Char> {
    #[inline]
    pub unsafe fn GetHandleForInsertion(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<InternalizedString> {
        (*this).internalized_string_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqSubStringKey<SeqString> {
    pub base: StringTableKey,
    pub string_: DirectHandle<SeqString>,
    pub from_: i32,
    pub one_byte_content_: __Cr_optional_15d95<bool>,
    pub internalized_string_: DirectHandle<InternalizedString>,
    pub _of: std::marker::PhantomData<SeqString>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqSubStringKey_vtable<SeqString> {
    pub destroy: unsafe fn(*mut SeqSubStringKey<SeqString>),
    pub delete: unsafe fn(*mut SeqSubStringKey<SeqString>),
    pub IsThinString: unsafe fn(*mut SeqSubStringKey<SeqString>) -> bool,
    pub UnwrapThinString:
        unsafe fn(*mut SeqSubStringKey<SeqString>) -> internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
    pub _of: std::marker::PhantomData<SeqString>,
}

pub static SeqOneByteSubStringKey_VTABLE: rt::Const<(rt::VTable<SeqSubStringKey_vtable<SeqOneByteString>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SeqSubStringKey_vtable::<SeqOneByteString> {
            destroy: SeqSubStringKey::<SeqOneByteString>::internal_dtor_c5884,
            delete: |p0| unsafe {
                SeqSubStringKey::<SeqOneByteString>::internal_dtor_c5884(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsThinString: |p0| unsafe { StringTableKey::IsThinString(p0 as *mut StringTableKey) },
            UnwrapThinString: |p0| unsafe { StringTableKey::UnwrapThinString(p0 as *mut StringTableKey) },
            _of: std::marker::PhantomData,
        },
    },));

impl SeqSubStringKey<SeqOneByteString> {
    #[inline]
    pub unsafe fn internal_dtor_c5884(this: *mut Self) { StringTableKey::dtor(this as *mut StringTableKey); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        string: DirectHandle<SeqOneByteString>,
        from: i32,
        len: i32,
    ) {
        *(this as *mut StringTableKey) = StringTableKey::new(0, len as u32);
        (*this).base.vptr = &raw const SeqOneByteSubStringKey_VTABLE.0.0.slots as *const rt::Table;
        (*this).string_ = string;
        (*this).from_ = from;
        (*this).one_byte_content_ = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).internalized_string_ = DirectHandle::<InternalizedString>::new();
        // We have to set the hash later.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let raw_hash_field = StringHasher::HashSequentialString_u8(
            SeqOneByteString::GetChars(string.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
                .offset(from as isize),
            len as u32,
            HashSeed::new_Isolate_ptr(isolate),
            &raw mut (*this).one_byte_content_,
        );
        StringTableKey::set_raw_hash_field(this as *mut StringTableKey, raw_hash_field);
    }

    #[inline]
    pub unsafe fn internal_IsMatch_Isolate_ptr_Tagged_String__d2844(
        this: *mut Self,
        isolate: *mut Isolate,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        String_::IsEqualTo_2_u8(
            string.op_arrow(),
            base_Vector_d161b::<u8>::new_T_usize(
                SeqOneByteString::GetChars(
                    (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    no_gc,
                )
                .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            ),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn internal_PrepareForInsertion_Isolate_ptr_82508(this: *mut Self, isolate: *mut Isolate) {
        let is_one_byte = true;
        if is_one_byte {
            let result = DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_AllocateRawOneByteInternalizedString_i32_u32_cf517(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    StringTableKey::length(this as *const StringTableKey) as i32,
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            CopyChars_u8_u8(
                SeqOneByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
                SeqOneByteString::GetChars(
                    (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    no_gc,
                )
                .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            );
            (*this).internalized_string_ = internal_Cast_T_SourceLocation_520_cef79::<
                SeqOneByteString,
                InternalizedString,
            >(result, SourceLocation::CurrentIfDebug());
        } else {
            let result = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_AllocateRawTwoByteInternalizedString_i32_u32_02e67(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    StringTableKey::length(this as *const StringTableKey) as i32,
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                SeqTwoByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
                SeqOneByteString::GetChars(
                    (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    no_gc,
                )
                .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            );
            (*this).internalized_string_ = internal_Cast_T_SourceLocation_520_cef79::<
                SeqTwoByteString,
                InternalizedString,
            >(result, SourceLocation::CurrentIfDebug());
        }
    }
}

pub static SeqTwoByteSubStringKey_VTABLE: rt::Const<(rt::VTable<SeqSubStringKey_vtable<SeqTwoByteString>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SeqSubStringKey_vtable::<SeqTwoByteString> {
            destroy: SeqSubStringKey::<SeqTwoByteString>::internal_dtor_c89c5,
            delete: |p0| unsafe {
                SeqSubStringKey::<SeqTwoByteString>::internal_dtor_c89c5(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsThinString: |p0| unsafe { StringTableKey::IsThinString(p0 as *mut StringTableKey) },
            UnwrapThinString: |p0| unsafe { StringTableKey::UnwrapThinString(p0 as *mut StringTableKey) },
            _of: std::marker::PhantomData,
        },
    },));

impl SeqSubStringKey<SeqTwoByteString> {
    #[inline]
    pub unsafe fn internal_dtor_c89c5(this: *mut Self) { StringTableKey::dtor(this as *mut StringTableKey); }

    #[inline]
    pub unsafe fn ctor_DirectHandle_SeqTwoByteString(
        this: *mut Self,
        isolate: *mut Isolate,
        string: DirectHandle<SeqTwoByteString>,
        from: i32,
        len: i32,
    ) {
        *(this as *mut StringTableKey) = StringTableKey::new(0, len as u32);
        (*this).base.vptr = &raw const SeqTwoByteSubStringKey_VTABLE.0.0.slots as *const rt::Table;
        (*this).string_ = string;
        (*this).from_ = from;
        (*this).one_byte_content_ = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).internalized_string_ = DirectHandle::<InternalizedString>::new();
        // We have to set the hash later.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let raw_hash_field = StringHasher::HashSequentialString_u16(
            SeqTwoByteString::GetChars(string.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
                .offset(from as isize),
            len as u32,
            HashSeed::new_Isolate_ptr(isolate),
            &raw mut (*this).one_byte_content_,
        );
        StringTableKey::set_raw_hash_field(this as *mut StringTableKey, raw_hash_field);
    }

    #[inline]
    pub unsafe fn internal_IsMatch_Isolate_ptr_Tagged_String__75e2d(
        this: *mut Self,
        isolate: *mut Isolate,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        String_::IsEqualTo_2_u16(
            string.op_arrow(),
            base_Vector_d161b::<u16>::new_T_usize(
                SeqTwoByteString::GetChars(
                    (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    no_gc,
                )
                .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            ),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn internal_PrepareForInsertion_Isolate_ptr_1897b(this: *mut Self, isolate: *mut Isolate) {
        let is_one_byte: bool = if (*this).one_byte_content_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut (*this).one_byte_content_)
        } else {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            IsOnly8Bit(
                SeqTwoByteString::GetChars(
                    (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    no_gc,
                )
                .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey),
            )
        };
        if is_one_byte {
            let result = DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_AllocateRawOneByteInternalizedString_i32_u32_cf517(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    StringTableKey::length(this as *const StringTableKey) as i32,
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            CopyChars_u16_u8(
                SeqOneByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
                SeqTwoByteString::GetChars(
                    (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    no_gc,
                )
                .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            );
            (*this).internalized_string_ = internal_Cast_T_SourceLocation_520_cef79::<
                SeqOneByteString,
                InternalizedString,
            >(result, SourceLocation::CurrentIfDebug());
        } else {
            let result = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_AllocateRawTwoByteInternalizedString_i32_u32_02e67(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    StringTableKey::length(this as *const StringTableKey) as i32,
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            CopyChars_u16_u16(
                SeqTwoByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
                SeqTwoByteString::GetChars(
                    (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    no_gc,
                )
                .offset((*this).from_ as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            );
            (*this).internalized_string_ = internal_Cast_T_SourceLocation_520_cef79::<
                SeqTwoByteString,
                InternalizedString,
            >(result, SourceLocation::CurrentIfDebug());
        }
    }
}

impl<SeqString: Copy> SeqSubStringKey<SeqString> {
    #[inline]
    pub unsafe fn GetHandleForInsertion(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<InternalizedString> {
        (*this).internalized_string_
    }
}

impl String_ {
    /// String equality operations.
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: internal_Tagged_c3d49<Self, Tagged_HeapObject>) -> bool {
        if op_eq_TaggedImpl_1_usize(other.base.base, &raw const (*this).base.base.base) {
            return true;
        }
        if Is_InternalizedString(&raw const (*this).base.base.base) && internal_Is_T_202_cc3fb::<Self>(other) {
            return false;
        }
        Self::SlowEquals(this, other)
    }

    #[inline]
    pub unsafe fn Equals_Isolate_ptr(isolate: *mut Isolate, one: DirectHandle<Self>, two: DirectHandle<Self>) -> bool {
        if one.is_identical_to_711::<Self>(two) {
            return true;
        }
        if IsInternalizedString_Tagged_HeapObject(one.internal_op_deref_const_6bcd5().base)
            && IsInternalizedString_Tagged_HeapObject(two.internal_op_deref_const_6bcd5().base)
        {
            return false;
        }
        Self::SlowEquals_Isolate_ptr(isolate, one, two)
    }

    /// Check if this string matches the given vector of characters, either as a
    /// whole string or just a prefix.
    ///
    /// The Isolate is passed as "evidence" that this call is on the main thread,
    /// and to distinguish from the LocalIsolate overload.
    #[inline]
    pub unsafe fn IsEqualTo_2_u8(this: *const Self, str_: base_Vector_d161b<u8>, isolate: *mut Isolate) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::IsEqualToImpl_Vector_const_u8::<2>(this, str_, t_1.live())
    }

    #[inline]
    pub unsafe fn IsEqualTo_2_u16(this: *const Self, str_: base_Vector_d161b<u16>, isolate: *mut Isolate) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::IsEqualToImpl_Vector_const_u16::<2>(this, str_, t_1.live())
    }

    #[inline]
    pub unsafe fn IsEqualTo_0_i8(this: *const Self, str_: base_Vector_d161b<i8>, isolate: *mut Isolate) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::IsEqualToImpl::<0>(this, str_, t_1.live())
    }

    /// Convenience method for the above using std::string_view instead
    #[inline]
    pub unsafe fn IsEqualTo_0(
        this: *const Self,
        str_: basic_string_view<i8, char_traits_i8>,
        isolate: *mut Isolate,
    ) -> bool {
        Self::IsEqualTo_0_i8(this, base_Vector_d161b::<i8>::new_T_usize(str_.data(), str_.size()), isolate)
    }

    #[inline]
    pub unsafe fn IsEqualTo_0_u8(this: *const Self, str_: base_Vector_d161b<u8>) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::IsEqualToImpl_Vector_const_u8::<0>(this, str_, t_1.live())
    }

    #[inline]
    pub unsafe fn IsEqualTo_0_u16(this: *const Self, str_: base_Vector_d161b<u16>) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::IsEqualToImpl_Vector_const_u16::<0>(this, str_, t_1.live())
    }

    /// Check if this string matches the given vector of characters, either as a
    /// whole string or just a prefix.
    ///
    /// The LocalIsolate is passed to provide access to the string access lock,
    /// which is taken when reading the string's contents on a background thread.
    #[inline]
    pub unsafe fn IsEqualTo_2_u8_LocalIsolate_ptr(
        this: *const Self,
        str_: base_Vector_d161b<u8>,
        isolate: *mut LocalIsolate,
    ) -> bool {
        rt::local!(access_guard, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(access_guard, isolate);
        let _access_guard = rt::guard(access_guard);
        Self::IsEqualToImpl_Vector_const_u8::<2>(this, str_, access_guard)
    }

    #[inline]
    pub unsafe fn IsEqualTo_2_u16_LocalIsolate_ptr(
        this: *const Self,
        str_: base_Vector_d161b<u16>,
        isolate: *mut LocalIsolate,
    ) -> bool {
        rt::local!(access_guard, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(access_guard, isolate);
        let _access_guard = rt::guard(access_guard);
        Self::IsEqualToImpl_Vector_const_u16::<2>(this, str_, access_guard)
    }

    #[inline]
    pub unsafe fn IsEqualTo_0_i8_LocalIsolate_ptr(
        this: *const Self,
        str_: base_Vector_d161b<i8>,
        isolate: *mut LocalIsolate,
    ) -> bool {
        rt::local!(access_guard, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(access_guard, isolate);
        let _access_guard = rt::guard(access_guard);
        Self::IsEqualToImpl::<0>(this, str_, access_guard)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_Lambda_771<const kEqType: i32, Char> {
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const Char,
    pub len: *mut usize,
}

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_771<kEqType, i8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqOneByteString_const_29f57(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) -> bool {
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

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_771<kEqType, u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqOneByteString_const_5b0c5(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) -> bool {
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

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_771<kEqType, u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqOneByteString_const_12f91(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) -> bool {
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
pub struct String__IsEqualToImpl_Lambda_775<const kEqType: i32, Char> {
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const Char,
    pub len: *mut usize,
}

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_775<kEqType, i8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqTwoByteString_const_7a4f7(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) -> bool {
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

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_775<kEqType, u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqTwoByteString_const_684e9(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) -> bool {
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

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_775<kEqType, u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqTwoByteString_const_4eca3(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) -> bool {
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
pub struct String__IsEqualToImpl_Lambda_779<const kEqType: i32, Char> {
    pub slice_offset: *mut u32,
    pub data: *mut *const Char,
    pub len: *mut usize,
}

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_779<kEqType, i8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalOneByteString_const_54f5d(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> bool {
        CompareCharsEqual_u8_i8(
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_779<kEqType, u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalOneByteString_const_4df21(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> bool {
        CompareCharsEqual_u8_u8(
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_779<kEqType, u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalOneByteString_const_22be3(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> bool {
        CompareCharsEqual_u8_u16(
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_Lambda_782<const kEqType: i32, Char> {
    pub slice_offset: *mut u32,
    pub data: *mut *const Char,
    pub len: *mut usize,
}

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_782<kEqType, i8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalTwoByteString_const_9e033(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> bool {
        CompareCharsEqual_u16_i8(
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_782<kEqType, u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalTwoByteString_const_dfd4b(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> bool {
        CompareCharsEqual_u16_u8(
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_782<kEqType, u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalTwoByteString_const_13cd7(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> bool {
        CompareCharsEqual_u16_u16(
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_Lambda_785<const kEqType: i32, Char> {
    pub slice_offset: *mut u32,
    pub string: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<const kEqType: i32, Char: Copy> String__IsEqualToImpl_Lambda_785<kEqType, Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: internal_Tagged_c3d49<SlicedString, Tagged_HeapObject>) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.op_arrow()) as u32);
        *(*this).string = SlicedString::parent(s.op_arrow());
        nullopt
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_Lambda_790<const kEqType: i32, Char> {
    pub str_: *mut base_Vector_d161b<Char>,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
}

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_790<kEqType, i8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ConsString_const_af2ff(
        this: *const Self,
        s: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    ) -> bool {
        // The ConsString path is more complex and rare, so call out to an
        // out-of-line handler.
        // Slices cannot refer to ConsStrings, so there cannot be a non-zero
        // slice offset here.
        String_::IsConsStringEqualToImpl_i8(s, *(*this).str_, (*this).access_guard)
    }
}

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_790<kEqType, u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ConsString_const_c1fab(
        this: *const Self,
        s: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    ) -> bool {
        // The ConsString path is more complex and rare, so call out to an
        // out-of-line handler.
        // Slices cannot refer to ConsStrings, so there cannot be a non-zero
        // slice offset here.
        String_::IsConsStringEqualToImpl_u8(s, *(*this).str_, (*this).access_guard)
    }
}

impl<const kEqType: i32> String__IsEqualToImpl_Lambda_790<kEqType, u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ConsString_const_0121d(
        this: *const Self,
        s: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    ) -> bool {
        // The ConsString path is more complex and rare, so call out to an
        // out-of-line handler.
        // Slices cannot refer to ConsStrings, so there cannot be a non-zero
        // slice offset here.
        String_::IsConsStringEqualToImpl_u16(s, *(*this).str_, (*this).access_guard)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__IsEqualToImpl_Lambda_798<const kEqType: i32, Char> {
    pub string: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<const kEqType: i32, Char: Copy> String__IsEqualToImpl_Lambda_798<kEqType, Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: internal_Tagged_c3d49<ThinString, Tagged_HeapObject>) -> nullopt_t {
        internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
            (*this).string,
            ThinString::actual(s.op_arrow()),
        );
        nullopt
    }
}

impl String_ {
    /// Out-of-line IsEqualToImpl for ConsString.
    #[inline(never)]
    pub unsafe fn IsConsStringEqualToImpl_i8(
        string: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
        str_: base_Vector_d161b<i8>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        // Already checked the len in IsEqualToImpl. Check GE rather than EQ in case
        // this is a prefix check.
        rt::local!(iter, ConsStringIterator);
        ConsStringIterator::ctor_Tagged_ConsString(
            iter,
            internal_Cast_T_SourceLocation_520_d1ea1::<ConsString, ConsString>(
                string,
                SourceLocation::CurrentIfDebug(),
            ),
            0,
        );
        let mut remaining_str = str_;
        let mut offset: u32 = 0;
        let mut segment = ConsStringIterator::Next(iter, &raw mut offset);
        while !segment.base.is_null() {
            // We create the iterator without an offset, so we should never have a
            // per-segment offset.
            // Compare the individual segment against the appropriate subvector of the
            // remaining string.
            let len = (Self::length(segment.op_arrow()) as usize).min(remaining_str.size());
            let sub_str = remaining_str.SubVector(0, len);
            if !Self::IsEqualToImpl::<2>(segment.op_arrow(), sub_str, access_guard) {
                return false;
            }
            base_Vector_d161b::<i8>::op_add_assign(&raw mut remaining_str, len);
            if remaining_str.empty() {
                break;
            }
            segment = ConsStringIterator::Next(iter, &raw mut offset);
        }
        true
    }

    #[inline(never)]
    pub unsafe fn IsConsStringEqualToImpl_u8(
        string: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
        str_: base_Vector_d161b<u8>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        // Already checked the len in IsEqualToImpl. Check GE rather than EQ in case
        // this is a prefix check.
        rt::local!(iter, ConsStringIterator);
        ConsStringIterator::ctor_Tagged_ConsString(
            iter,
            internal_Cast_T_SourceLocation_520_d1ea1::<ConsString, ConsString>(
                string,
                SourceLocation::CurrentIfDebug(),
            ),
            0,
        );
        let mut remaining_str = str_;
        let mut offset: u32 = 0;
        let mut segment = ConsStringIterator::Next(iter, &raw mut offset);
        while !segment.base.is_null() {
            // We create the iterator without an offset, so we should never have a
            // per-segment offset.
            // Compare the individual segment against the appropriate subvector of the
            // remaining string.
            let len = (Self::length(segment.op_arrow()) as usize).min(remaining_str.size());
            let sub_str = remaining_str.SubVector(0, len);
            if !Self::IsEqualToImpl_Vector_const_u8::<2>(segment.op_arrow(), sub_str, access_guard) {
                return false;
            }
            base_Vector_d161b::<u8>::op_add_assign(&raw mut remaining_str, len);
            if remaining_str.empty() {
                break;
            }
            segment = ConsStringIterator::Next(iter, &raw mut offset);
        }
        true
    }

    #[inline(never)]
    pub unsafe fn IsConsStringEqualToImpl_u16(
        string: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
        str_: base_Vector_d161b<u16>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        // Already checked the len in IsEqualToImpl. Check GE rather than EQ in case
        // this is a prefix check.
        rt::local!(iter, ConsStringIterator);
        ConsStringIterator::ctor_Tagged_ConsString(
            iter,
            internal_Cast_T_SourceLocation_520_d1ea1::<ConsString, ConsString>(
                string,
                SourceLocation::CurrentIfDebug(),
            ),
            0,
        );
        let mut remaining_str = str_;
        let mut offset: u32 = 0;
        let mut segment = ConsStringIterator::Next(iter, &raw mut offset);
        while !segment.base.is_null() {
            // We create the iterator without an offset, so we should never have a
            // per-segment offset.
            // Compare the individual segment against the appropriate subvector of the
            // remaining string.
            let len = (Self::length(segment.op_arrow()) as usize).min(remaining_str.size());
            let sub_str = remaining_str.SubVector(0, len);
            if !Self::IsEqualToImpl_Vector_const_u16::<2>(segment.op_arrow(), sub_str, access_guard) {
                return false;
            }
            base_Vector_d161b::<u16>::op_add_assign(&raw mut remaining_str, len);
            if remaining_str.empty() {
                break;
            }
            segment = ConsStringIterator::Next(iter, &raw mut offset);
        }
        true
    }

    #[inline]
    pub unsafe fn IsOneByteEqualTo(this: *mut Self, str_: basic_string_view<i8, char_traits_i8>) -> bool {
        Self::IsEqualTo::<0>(this, str_)
    }

    /// Get chars from sequential or external strings.
    #[inline]
    pub unsafe fn GetDirectStringChars_u8(
        this: *const Self,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *const u8 {
        Self::GetDirectStringChars_u8_StringShape(
            this,
            StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            *no_gc,
            access_guard,
        )
    }

    #[inline]
    pub unsafe fn GetDirectStringChars_u16(
        this: *const Self,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *const u16 {
        Self::GetDirectStringChars_u16_StringShape(
            this,
            StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)),
            *no_gc,
            access_guard,
        )
    }

    /// Get chars from sequential or external strings. For callers that already
    /// have this string's shape at hand, avoiding a redundant map load.
    #[inline]
    pub unsafe fn GetDirectStringChars_u8_StringShape(
        this: *const Self,
        shape: StringShape,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *const u8 {
        if shape.IsExternal() {
            ExternalOneByteString::GetChars(
                Cast_569::<Self, ExternalOneByteString>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
        } else {
            SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                Cast_569::<Self, SeqOneByteString>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                no_gc,
                access_guard,
            )
        }
    }

    #[inline]
    pub unsafe fn GetDirectStringChars_u16_StringShape(
        this: *const Self,
        shape: StringShape,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *const u16 {
        if shape.IsExternal() {
            ExternalTwoByteString::GetChars(
                Cast_569::<Self, ExternalTwoByteString>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
        } else {
            SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                Cast_569::<Self, SeqTwoByteString>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                no_gc,
                access_guard,
            )
        }
    }

    /// Note: This is an inline method template and exporting it for windows
    /// component builds works only without the EXPORT_TEMPLATE_DECLARE macro.
    /// Note this function is reimplemented by StringSlowFlatten in string.tq.
    /// Keep them in sync.
    /// Note: This is an inline method template and exporting it for windows
    /// component builds works only without the EXPORT_TEMPLATE_DECLARE macro.
    ///
    /// static
    #[inline]
    pub unsafe fn SlowFlatten_DirectHandle(
        isolate: *mut Isolate,
        cons: DirectHandle<ConsString>,
        mut allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let raw_cons = cons.internal_op_deref_const_6bcd5();
        // TurboFan can create cons strings with empty first parts. Make sure the
        // cons shape is canonicalized by the end of this function (either here, if
        // returning early, or below). Note this case is very rare in practice.
        if Self::length(ConsString::first(raw_cons.op_arrow()).op_arrow()) == 0 {
            let second = ConsString::second(raw_cons.op_arrow());
            if StringShape::new_Tagged_String_(second).IsSequential() {
                ConsString::set_first(raw_cons.op_arrow(), second, UPDATE_WRITE_BARRIER);
                ConsString::set_second(
                    raw_cons.op_arrow(),
                    internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                return DirectHandle::<Self>::internal_new_T_Isolate_ptr_439a9(second, isolate);
            }
            // Note that the remaining subtree may still be non-flat and we thus
            // need to continue below.
        }
        if allocation != allocation_type::kSharedOld {
            if !HeapLayout::InYoungGeneration_Tagged_HeapObject(raw_cons.base) {
                allocation = allocation_type::kOld;
            }
        }
        let length = Self::length(raw_cons.op_arrow() as *const Self);
        let is_one_byte_representation =
            Self::IsOneByteRepresentation(cons.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self);
        let result: DirectHandle<SeqString> = if is_one_byte_representation {
            let flat = DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    length,
                    allocation,
                    AllocationHint::new(),
                )
                .ToHandleChecked(),
            );
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let raw_cons = cons.internal_op_deref_const_6bcd5();
            {
                rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
                Self::WriteToFlat2_u8(
                    SeqOneByteString::GetChars(flat.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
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
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_2b277::<SeqOneByteString>(
                    flat.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            ConsString::set_second(
                raw_cons.op_arrow(),
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            DirectHandle::<SeqString>::new_T_669::<SeqOneByteString>(flat)
        } else {
            let flat = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    length,
                    allocation,
                    AllocationHint::new(),
                )
                .ToHandleChecked(),
            );
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let raw_cons = cons.internal_op_deref_const_6bcd5();
            {
                rt::temp!(t_2, SharedStringAccessGuardIfNeeded);
                Self::WriteToFlat2_u16(
                    SeqTwoByteString::GetChars(flat.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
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
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_2b277::<SeqTwoByteString>(
                    flat.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            ConsString::set_second(
                raw_cons.op_arrow(),
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            DirectHandle::<SeqString>::new_T_669::<SeqTwoByteString>(flat)
        };
        DirectHandle::<Self>::new_T_669::<SeqString>(result)
    }

    #[inline]
    pub unsafe fn SlowFlatten_Handle(
        isolate: *mut Isolate,
        cons: Handle<ConsString>,
        mut allocation: AllocationType,
    ) -> Handle<Self> {
        let raw_cons = cons.internal_op_deref_const_a21ff();
        // TurboFan can create cons strings with empty first parts. Make sure the
        // cons shape is canonicalized by the end of this function (either here, if
        // returning early, or below). Note this case is very rare in practice.
        if Self::length(ConsString::first(raw_cons.op_arrow()).op_arrow()) == 0 {
            let second = ConsString::second(raw_cons.op_arrow());
            if StringShape::new_Tagged_String_(second).IsSequential() {
                ConsString::set_first(raw_cons.op_arrow(), second, UPDATE_WRITE_BARRIER);
                ConsString::set_second(
                    raw_cons.op_arrow(),
                    internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                return Handle::<Self>::internal_new_T_Isolate_ptr_8d6f3(second, isolate);
            }
            // Note that the remaining subtree may still be non-flat and we thus
            // need to continue below.
        }
        if allocation != allocation_type::kSharedOld {
            if !HeapLayout::InYoungGeneration_Tagged_HeapObject(raw_cons.base) {
                allocation = allocation_type::kOld;
            }
        }
        let length = Self::length(raw_cons.op_arrow() as *const Self);
        let is_one_byte_representation =
            Self::IsOneByteRepresentation(cons.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        let result: Handle<SeqString> = if is_one_byte_representation {
            let flat = FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
                allocation,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let raw_cons = cons.internal_op_deref_const_a21ff();
            {
                rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
                Self::WriteToFlat2_u8(
                    SeqOneByteString::GetChars(flat.internal_op_arrow_const_e867b().op_arrow(), no_gc),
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
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_2b277::<SeqOneByteString>(
                    flat.internal_op_deref_const_a21ff(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            ConsString::set_second(
                raw_cons.op_arrow(),
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            Handle::<SeqString>::new_T_172::<SeqOneByteString>(flat)
        } else {
            let flat = FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
                allocation,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let raw_cons = cons.internal_op_deref_const_a21ff();
            {
                rt::temp!(t_2, SharedStringAccessGuardIfNeeded);
                Self::WriteToFlat2_u16(
                    SeqTwoByteString::GetChars(flat.internal_op_arrow_const_e867b().op_arrow(), no_gc),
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
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_2b277::<SeqTwoByteString>(
                    flat.internal_op_deref_const_a21ff(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            ConsString::set_second(
                raw_cons.op_arrow(),
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            Handle::<SeqString>::new_T_172::<SeqTwoByteString>(flat)
        };
        Handle::<Self>::new_T_172::<SeqString>(result)
    }

    // Flattens the string.  Checks first inline to see if it is
    // necessary. The given `string` is in-place flattened, i.e. both
    //
    //   `t = String::Flatten(s); s->IsFlat()` and
    //   `t = String::Flatten(s); t->IsFlat()`
    //
    // hold. `t` may be an unwrapped but semantically equivalent component of `s`.
    //
    // Non-flat ConsStrings are physically flattened by allocating a sequential
    // string with the same data as the given string. The input `string` is
    // mutated to a degenerate form, where the first component is the new
    // sequential string and the second component is the empty string.  This form
    // is considered flat, i.e. the string is in-place flattened.
    //
    // Degenerate cons strings are handled specially by the garbage
    // collector (see IsShortcutCandidate).

    /// Note that RegExpExecInternal currently relies on this to in-place flatten
    /// the input `string`.
    /// static
    #[inline(always)]
    pub unsafe fn Flatten_String__DirectHandle(
        isolate: *mut Isolate,
        string: DirectHandle<Self>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let mut s = string.internal_op_deref_const_6bcd5();
        let mut shape = StringShape::new_Tagged_String_(s);
        // Shortcut already-flat strings.
        if shape.IsDirect() {
            return string;
        }
        if shape.IsCons() {
            let cons =
                internal_Cast_T_SourceLocation_520_d1ea1::<Self, ConsString>(s, SourceLocation::CurrentIfDebug());
            if !ConsString::IsFlat(cons.op_arrow()) {
                let result = Self::SlowFlatten_DirectHandle(
                    isolate,
                    internal_Cast_T_SourceLocation_520_cef79::<Self, ConsString>(
                        string,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    allocation,
                );
                return result;
            }
            s = ConsString::first(cons.op_arrow());
            shape = StringShape::new_Tagged_String_(s);
        }
        if shape.IsThin() {
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
                &raw mut s,
                ThinString::actual(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Self, ThinString>(s, SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                ),
            );
        }
        DirectHandle::<Self>::internal_new_T_Isolate_ptr_439a9(s, isolate)
    }

    #[inline(always)]
    pub unsafe fn Flatten_String__Handle(
        isolate: *mut Isolate,
        string: Handle<Self>,
        allocation: AllocationType,
    ) -> Handle<Self> {
        let mut s = string.internal_op_deref_const_a21ff();
        let mut shape = StringShape::new_Tagged_String_(s);
        // Shortcut already-flat strings.
        if shape.IsDirect() {
            return string;
        }
        if shape.IsCons() {
            let cons =
                internal_Cast_T_SourceLocation_520_d1ea1::<Self, ConsString>(s, SourceLocation::CurrentIfDebug());
            if !ConsString::IsFlat(cons.op_arrow()) {
                let result = Self::SlowFlatten_Handle(
                    isolate,
                    internal_Cast_T_SourceLocation_520_d4b93::<Self, ConsString>(
                        string,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    allocation,
                );
                return result;
            }
            s = ConsString::first(cons.op_arrow());
            shape = StringShape::new_Tagged_String_(s);
        }
        if shape.IsThin() {
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
                &raw mut s,
                ThinString::actual(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Self, ThinString>(s, SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                ),
            );
        }
        Handle::<Self>::internal_new_T_Isolate_ptr_8d6f3(s, isolate)
    }

    #[inline(always)]
    pub unsafe fn Flatten_String__DirectHandle_LocalIsolate_ptr(
        isolate: *mut LocalIsolate,
        string: DirectHandle<Self>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        // We should never pass non-flat strings to String::Flatten when off-thread.
        string
    }

    #[inline(always)]
    pub unsafe fn TryGetFlatContentFromDirectString(
        ret: *mut __Cr_optional_695cf<String__FlatContent, __optional_move_base_FlatContent_0>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        string: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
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
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub offset: *mut u32,
    pub length: *mut u32,
}

impl String__TryGetFlatContentFromDirectString_Lambda_1026 {
    #[inline]
    pub unsafe fn call(
        ret: *mut String__FlatContent,
        this: *const Self,
        s: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) {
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
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub offset: *mut u32,
    pub length: *mut u32,
}

impl String__TryGetFlatContentFromDirectString_Lambda_1030 {
    #[inline]
    pub unsafe fn call(
        ret: *mut String__FlatContent,
        this: *const Self,
        s: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) {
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
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}

impl String__TryGetFlatContentFromDirectString_Lambda_1034 {
    #[inline]
    pub unsafe fn call(
        ret: *mut String__FlatContent,
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) {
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
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}

impl String__TryGetFlatContentFromDirectString_Lambda_1037 {
    #[inline]
    pub unsafe fn call(
        ret: *mut String__FlatContent,
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) {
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
    pub unsafe fn call(this: *const Self, s: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> nullopt_t { nullopt }
}

impl String_ {
    #[inline(always)]
    pub unsafe fn GetFlatContent(
        ret: *mut String__FlatContent,
        this: *mut Self,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        {
            rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
            SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
            Self::GetFlatContent_SharedStringAccessGuardIfNeeded_ref(ret, this, no_gc, t_1.live());
        }
    }
}

impl String__FlatContent {
    /// Constructors only used by String::GetFlatContent().
    #[inline]
    pub unsafe fn new_u8_ptr(
        start: *const u8,
        length: u32,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> Self {
        Self { onebyte_start: start, length_: length, state_: Self::ONE_BYTE, no_gc_: no_gc }
    }

    #[inline]
    pub unsafe fn new_u16_ptr(
        start: *const u16,
        length: u32,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> Self {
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
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        let mut flat_content = rt::room!(__Cr_optional_695cf<String__FlatContent, __optional_move_base_FlatContent_0>);
        Self::TryGetFlatContentFromDirectString(
            &raw mut flat_content,
            no_gc,
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            0,
            Self::length(this),
            access_guard,
        );
        let _flat_content = rt::guard(&raw mut flat_content);
        if __optional_storage_base_FlatContent::__Cr_has_value_const_c7ad7(
            &raw const flat_content.base.base.base.base.base,
        ) {
            *ret = *__Cr_optional_695cf::<String__FlatContent, __optional_move_base_FlatContent_0>::__Cr_value_cdb01(
                &raw mut flat_content,
            );
            return;
        }
        Self::SlowGetFlatContent(ret, this, no_gc, access_guard);
    }

    /// Shares the string. Checks inline if the string is already shared or can be
    /// shared by transitioning its map in-place. If neither is possible, flattens
    /// and copies into a new shared sequential string.
    #[inline]
    pub unsafe fn Share_String__DirectHandle(isolate: *mut Isolate, string: DirectHandle<Self>) -> DirectHandle<Self> {
        let mut new_map = MaybeDirectHandle::<Map>::new();
        match Factory::ComputeSharingStrategyForString(Isolate::factory(isolate), string, &raw mut new_map) {
            string_transition_strategy::kCopy => return Self::SlowShare_DirectHandle(isolate, string),
            string_transition_strategy::kInPlace => {
                // A relaxed write is sufficient here, because at this point the string
                // has not yet escaped the current thread.
                HeapObject::set_map_no_write_barrier(
                    string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
                    isolate,
                    new_map.ToHandleChecked().internal_op_deref_const_6bcd5(),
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
    pub unsafe fn Share_String__Handle(isolate: *mut Isolate, string: Handle<Self>) -> Handle<Self> {
        let mut new_map = MaybeDirectHandle::<Map>::new();
        match Factory::ComputeSharingStrategyForString(
            Isolate::factory(isolate),
            DirectHandle::<Self>::internal_new_T_674_f08ef(string),
            &raw mut new_map,
        ) {
            string_transition_strategy::kCopy => return Self::SlowShare_Handle(isolate, string),
            string_transition_strategy::kInPlace => {
                // A relaxed write is sufficient here, because at this point the string
                // has not yet escaped the current thread.
                HeapObject::set_map_no_write_barrier(
                    string.internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
                    isolate,
                    new_map.ToHandleChecked().internal_op_deref_const_6bcd5(),
                    kRelaxedStore,
                );
                return string;
            }
            string_transition_strategy::kAlreadyTransitioned => return string,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Creates an unshared copy of the string. Assumes the string is allocated in
    /// shared space.
    #[inline]
    pub unsafe fn Unshare_String__DirectHandle(
        isolate: *mut Isolate,
        string: DirectHandle<Self>,
    ) -> DirectHandle<Self> {
        let length = Self::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if Self::IsOneByteRepresentation(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let copy = DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    length,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                )
                .ToHandleChecked(),
            );
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            Self::WriteToFlat_u8(
                string.internal_op_deref_const_6bcd5(),
                SeqOneByteString::GetChars(copy.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
                0,
                length,
            );
            DirectHandle::<Self>::new_T_669::<SeqOneByteString>(copy)
        } else {
            let copy = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    length,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                )
                .ToHandleChecked(),
            );
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            Self::WriteToFlat_u16(
                string.internal_op_deref_const_6bcd5(),
                SeqTwoByteString::GetChars(copy.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
                0,
                length,
            );
            DirectHandle::<Self>::new_T_669::<SeqTwoByteString>(copy)
        }
    }

    /// Get individual two byte char in the string.  Repeated calls
    /// to this method are not efficient unless the string is flat.
    /// If it is called from a background thread, the LocalIsolate version should
    /// be used.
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
        rt::local!(scope, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(scope, local_isolate);
        let _scope = rt::guard(scope);
        Self::GetImpl(this, index, scope)
    }

    /// Method to pass down the access_guard. Useful for recursive calls such as
    /// ThinStrings where we go String::Get into ThinString::Get into String::Get
    /// again for the internalized string.
    #[inline(always)]
    pub unsafe fn Get_SharedStringAccessGuardIfNeeded_ref(
        this: *const Self,
        index: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> u16 {
        Self::GetImpl(this, index, access_guard)
    }

    /// Implementation of the Get() public methods. Do not use directly.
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
    pub unsafe fn call_Tagged_ConsString(
        this: *const Self,
        str_: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    ) -> u16 {
        ConsString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }

    #[inline]
    pub unsafe fn call_Tagged_ExternalOneByteString(
        this: *const Self,
        str_: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> u8 {
        ExternalOneByteString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }

    #[inline]
    pub unsafe fn call_Tagged_ExternalTwoByteString(
        this: *const Self,
        str_: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> u16 {
        ExternalTwoByteString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }

    #[inline]
    pub unsafe fn call_Tagged_SeqOneByteString(
        this: *const Self,
        str_: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) -> u8 {
        SeqOneByteString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }

    #[inline]
    pub unsafe fn call_Tagged_SeqTwoByteString(
        this: *const Self,
        str_: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) -> u16 {
        SeqTwoByteString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }

    #[inline]
    pub unsafe fn call_Tagged_SlicedString(
        this: *const Self,
        str_: internal_Tagged_c3d49<SlicedString, Tagged_HeapObject>,
    ) -> u16 {
        SlicedString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }

    #[inline]
    pub unsafe fn call_Tagged_ThinString(
        this: *const Self,
        str_: internal_Tagged_c3d49<ThinString, Tagged_HeapObject>,
    ) -> u16 {
        ThinString::Get(str_.op_arrow(), *(*this).index, (*this).access_guard)
    }
}

impl String_ {
    #[inline]
    pub unsafe fn IsFlat(this: *const Self) -> bool {
        if !StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)).IsCons() {
            return true;
        }
        ConsString::IsFlat(Cast_569::<Self, ConsString>(this, SourceLocation::CurrentIfDebug()).op_arrow())
    }

    #[inline]
    pub unsafe fn IsShared(this: *const Self) -> bool {
        let result =
            StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)).IsShared();
        result
    }

    /// Returns the parent of a sliced string or first part of a flat cons string.
    /// Requires: StringShape(this).IsIndirect() && this->IsFlat()
    #[inline]
    pub unsafe fn GetUnderlying(this: *const Self) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        // Giving direct access to underlying string only makes sense if the
        // wrapping string is already flattened.
        SlicedString::parent(this as *const SlicedString)
    }

    /// May only be called when a SharedStringAccessGuard is not needed (i.e. on
    /// the main thread or on read-only strings).
    #[inline]
    pub unsafe fn VisitFlat_ContainsOnlyOneByteHelper(
        visitor: *mut ContainsOnlyOneByteHelper,
        string: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        offset: u32,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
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
        mut string: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        mut offset: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
        let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut slice_offset = offset;
        let length = Self::length(string.op_arrow());
        loop {
            let mut ret_: optional_Tagged_ConsString = {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_3b7c);
                Self::DispatchToSpecificType_74a5(string.op_arrow(), {
                    Overload_Lambda_Lambda_3b7c::ctor(
                        &raw mut t_1,
                        String__VisitFlat_Lambda_1225::<ContainsOnlyOneByteHelper, *mut u32> {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw mut offset,
                        },
                        String__VisitFlat_Lambda_1231::<ContainsOnlyOneByteHelper, *mut u32> {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw mut offset,
                        },
                        String__VisitFlat_Lambda_1237::<ContainsOnlyOneByteHelper, *mut u32> {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw mut offset,
                        },
                        String__VisitFlat_Lambda_1242::<ContainsOnlyOneByteHelper, *mut u32> {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw mut offset,
                        },
                        String__VisitFlat_Lambda_1247::<ContainsOnlyOneByteHelper> {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                        String__VisitFlat_Lambda_1252::<ContainsOnlyOneByteHelper> {
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                        String__VisitFlat_Lambda_1256::<ContainsOnlyOneByteHelper> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        },
                    );
                    &raw mut t_1
                })
            };
            if ret_.__Cr_to_bool_const_b2e93() {
                return *optional_Tagged_ConsString::__Cr_value_f7c19(&raw mut ret_);
            }
        }
    }

    #[inline]
    pub unsafe fn VisitFlat_StringCharacterStream(
        mut visitor: *mut StringCharacterStream,
        mut string: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        offset: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
        let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut slice_offset = offset;
        let length = Self::length(string.op_arrow());
        loop {
            let mut ret_: optional_Tagged_ConsString = {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_08a6);
                Self::DispatchToSpecificType_27c0(string.op_arrow(), {
                    Overload_Lambda_Lambda_08a6::ctor(
                        &raw mut t_1,
                        String__VisitFlat_Lambda_1225::<StringCharacterStream, *const u32> {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_Lambda_1231::<StringCharacterStream, *const u32> {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_Lambda_1237::<StringCharacterStream, *const u32> {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_Lambda_1242::<StringCharacterStream, *const u32> {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_Lambda_1247::<StringCharacterStream> {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                        String__VisitFlat_Lambda_1252::<StringCharacterStream> {
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                        String__VisitFlat_Lambda_1256::<StringCharacterStream> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        },
                    );
                    &raw mut t_1
                })
            };
            if ret_.__Cr_to_bool_const_b2e93() {
                return *optional_Tagged_ConsString::__Cr_value_f7c19(&raw mut ret_);
            }
        }
    }

    #[inline]
    pub unsafe fn VisitFlat_State(
        mut visitor: *mut StringComparator_State,
        mut string: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        offset: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
        let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut slice_offset = offset;
        let length = Self::length(string.op_arrow());
        loop {
            let mut ret_: optional_Tagged_ConsString = {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_e500);
                Self::DispatchToSpecificType_4930(string.op_arrow(), {
                    Overload_Lambda_Lambda_e500::ctor(
                        &raw mut t_1,
                        String__VisitFlat_Lambda_1225::<StringComparator_State, *const u32> {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_Lambda_1231::<StringComparator_State, *const u32> {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_Lambda_1237::<StringComparator_State, *const u32> {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_Lambda_1242::<StringComparator_State, *const u32> {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        String__VisitFlat_Lambda_1247::<StringComparator_State> {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                        String__VisitFlat_Lambda_1252::<StringComparator_State> {
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                        String__VisitFlat_Lambda_1256::<StringComparator_State> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        },
                    );
                    &raw mut t_1
                })
            };
            if ret_.__Cr_to_bool_const_b2e93() {
                return *optional_Tagged_ConsString::__Cr_value_f7c19(&raw mut ret_);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_Lambda_1225<Visitor, T> {
    pub visitor: *mut *mut Visitor,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: T,
}

impl String__VisitFlat_Lambda_1225<ContainsOnlyOneByteHelper, *mut u32> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqOneByteString_const_0f08b(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
        internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new()
    }
}

impl String__VisitFlat_Lambda_1225<StringCharacterStream, *const u32> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqOneByteString_const_e63d9(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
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
        internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new()
    }
}

impl String__VisitFlat_Lambda_1225<StringComparator_State, *const u32> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqOneByteString_const_47001(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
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
        internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_Lambda_1231<Visitor, T> {
    pub visitor: *mut *mut Visitor,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: T,
}

impl String__VisitFlat_Lambda_1231<ContainsOnlyOneByteHelper, *mut u32> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqTwoByteString_const_8d2a1(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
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
        internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new()
    }
}

impl String__VisitFlat_Lambda_1231<StringCharacterStream, *const u32> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqTwoByteString_const_cbc98(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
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
        internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new()
    }
}

impl String__VisitFlat_Lambda_1231<StringComparator_State, *const u32> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqTwoByteString_const_92383(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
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
        internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_Lambda_1237<Visitor, T> {
    pub visitor: *mut *mut Visitor,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: T,
}

impl String__VisitFlat_Lambda_1237<ContainsOnlyOneByteHelper, *mut u32> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalOneByteString_const_b7b2e(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
        ContainsOnlyOneByteHelper::VisitOneByteString(
            *(*this).visitor,
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new()
    }
}

impl String__VisitFlat_Lambda_1237<StringCharacterStream, *const u32> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalOneByteString_const_00b0f(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
        StringCharacterStream::VisitOneByteString(
            *(*this).visitor,
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new()
    }
}

impl String__VisitFlat_Lambda_1237<StringComparator_State, *const u32> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalOneByteString_const_93cca(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
        StringComparator_State::VisitOneByteString(
            *(*this).visitor,
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_Lambda_1242<Visitor, T> {
    pub visitor: *mut *mut Visitor,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: T,
}

impl String__VisitFlat_Lambda_1242<ContainsOnlyOneByteHelper, *mut u32> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalTwoByteString_const_179fa(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
        ContainsOnlyOneByteHelper::VisitTwoByteString(
            *(*this).visitor,
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new()
    }
}

impl String__VisitFlat_Lambda_1242<StringCharacterStream, *const u32> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalTwoByteString_const_6b242(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
        StringCharacterStream::VisitTwoByteString(
            *(*this).visitor,
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new()
    }
}

impl String__VisitFlat_Lambda_1242<StringComparator_State, *const u32> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalTwoByteString_const_b6e3b(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
        StringComparator_State::VisitTwoByteString(
            *(*this).visitor,
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_Lambda_1247<Visitor> {
    pub slice_offset: *mut u32,
    pub string: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    pub _of: std::marker::PhantomData<Visitor>,
}

impl<Visitor: Copy> String__VisitFlat_Lambda_1247<Visitor> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: internal_Tagged_c3d49<SlicedString, Tagged_HeapObject>) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.op_arrow()) as u32);
        *(*this).string = SlicedString::parent(s.op_arrow());
        nullopt
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_Lambda_1252<Visitor> {
    pub string: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    pub _of: std::marker::PhantomData<Visitor>,
}

impl<Visitor: Copy> String__VisitFlat_Lambda_1252<Visitor> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: internal_Tagged_c3d49<ThinString, Tagged_HeapObject>) -> nullopt_t {
        internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
            (*this).string,
            ThinString::actual(s.op_arrow()),
        );
        nullopt
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__VisitFlat_Lambda_1256<Visitor> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Visitor>,
}

impl<Visitor: Copy> String__VisitFlat_Lambda_1256<Visitor> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        s: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<ConsString, Tagged_HeapObject> {
        s
    }
}

impl String_ {
    /// Computes the number of bytes required for the Utf8 encoding of the string.
    ///
    /// Note: if the given string is not already flat, it will be flattened by
    /// this operation to improve the performance of utf8 encoding.
    #[inline]
    pub unsafe fn Utf8Length(isolate: *mut Isolate, mut string: DirectHandle<Self>) -> usize {
        string = Self::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut content = rt::room!(String__FlatContent);
        Self::GetFlatContent(
            &raw mut content,
            string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        if String__FlatContent::IsOneByte(&raw const content) {
            let vec = String__FlatContent::ToOneByteVector(&raw const content);
            return utf8_length_from_latin1(vec.begin() as *const i8, vec.size());
        }
        let vec = String__FlatContent::ToUC16Vector(&raw const content);
        let data = vec.begin();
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

    /// Returns true if this string has no unpaired surrogates and false otherwise.
    #[inline]
    pub unsafe fn IsWellFormedUnicode(isolate: *mut Isolate, mut string: DirectHandle<Self>) -> bool {
        // One-byte strings are definitionally well formed and cannot have unpaired
        // surrogates.
        if Self::IsOneByteRepresentation(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return true;
        }
        // TODO(v8:13557): The two-byte case can be optimized by extending the
        // InstanceType. See
        // https://docs.google.com/document/d/15f-1c_Ysw3lvjy_Gx0SmmD9qeO8UuXuAbWIpWCnTDO8/
        string = Self::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
        if Self::IsOneByteRepresentationUnderneath(string.internal_op_deref_const_6bcd5()) {
            return true;
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut flat = rt::room!(String__FlatContent);
        Self::GetFlatContent(
            &raw mut flat,
            string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        let data = String__FlatContent::ToUC16Vector(&raw const flat).begin();
        !Utf16::HasUnpairedSurrogate(
            data,
            Self::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as usize,
        )
    }

    #[inline]
    pub unsafe fn GetCharVector_u8(
        this: *mut Self,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> base_Vector_d161b<u8> {
        let mut flat = rt::room!(String__FlatContent);
        Self::GetFlatContent(&raw mut flat, this, no_gc);
        String__FlatContent::ToOneByteVector(&raw const flat)
    }

    #[inline]
    pub unsafe fn GetCharVector_u16(
        this: *mut Self,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> base_Vector_d161b<u16> {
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

    /// Get the address of the characters in this string.
    #[inline]
    pub unsafe fn GetCharsAddress(this: *const Self) -> usize { (Self::chars_const(this) as *const u8).add(0) as usize }

    /// Get a pointer to the characters of the string. May only be called when a
    /// SharedStringAccessGuard is not needed (i.e. on the main thread or on
    /// read-only strings).
    #[inline(always)]
    pub unsafe fn GetChars(this: *mut Self, no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>) -> *mut u8 {
        Self::chars(this) as *mut u8
    }

    /// Get a pointer to the characters of the string.
    #[inline(always)]
    pub unsafe fn GetChars_SharedStringAccessGuardIfNeeded_ref(
        this: *mut Self,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *mut u8 {
        Self::chars(this) as *mut u8
    }
}

impl SeqTwoByteString {
    /// Get the address of the characters in this string.
    #[inline]
    pub unsafe fn GetCharsAddress(this: *const Self) -> usize {
        (Self::chars_const(this) as *const u16).add(0) as usize
    }

    /// Get a pointer to the characters of the string. May only be called when a
    /// SharedStringAccessGuard is not needed (i.e. on the main thread or on
    /// read-only strings).
    #[inline]
    pub unsafe fn GetChars(this: *mut Self, no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>) -> *mut u16 {
        Self::chars(this) as *mut u16
    }

    /// Get a pointer to the characters of the string.
    #[inline]
    pub unsafe fn GetChars_SharedStringAccessGuardIfNeeded_ref(
        this: *mut Self,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *mut u16 {
        Self::chars(this) as *mut u16
    }

    /// Dispatched behavior.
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
    /// Due to ThinString rewriting, concurrent visitors need to read the length with
    /// acquire semantics.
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
    pub unsafe fn parent(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).parent_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_parent(
        this: *mut Self,
        parent: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).parent_,
            &raw mut (*this).base.base.base.base,
            parent,
            mode,
        );
    }

    #[inline]
    pub unsafe fn offset(this: *const Self) -> i32 { (*this).offset_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_offset(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).offset_,
            &raw mut (*this).base.base.base.base,
            Smi::FromInt(value),
            SKIP_WRITE_BARRIER,
        );
    }
}

impl ConsString {
    #[inline]
    pub unsafe fn first(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).first_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_first(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).first_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn second(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).second_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_second(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).second_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    /// Doesn't check that the result is a string, even in debug mode.  This is
    /// useful during GC where the mark bits confuse the checks.
    #[inline]
    pub unsafe fn unchecked_first(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize((*this).first_.internal_load_const_2c95f().base.base)
    }

    /// Doesn't check that the result is a string, even in debug mode.  This is
    /// useful during GC where the mark bits confuse the checks.
    #[inline]
    pub unsafe fn unchecked_second(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize(
            TaggedMember_String_::internal_Relaxed_Load_const_4fbeb(&raw const (*this).second_).base.base,
        )
    }

    #[inline(always)]
    pub unsafe fn IsFlat(this: *const Self) -> bool { String_::length(Self::second(this).op_arrow()) == 0 }
}

impl ThinString {
    #[inline]
    pub unsafe fn actual(this: *const Self) -> internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject> {
        (*this).actual_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_actual(
        this: *mut Self,
        value: internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_InternalizedString::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).actual_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn unchecked_actual(this: *const Self) -> Tagged_HeapObject {
        (*this).actual_.internal_load_const_2c95f().base
    }
}

impl ExternalString {
    /// Return whether the external string data pointer is not cached.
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
        internal_ExternalPointerMember_b9afb::Init(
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
            TagRange::new(kExternalStringResourceTag),
        ) as *mut ExternalStringResourceWrapper
    }

    /// The underlying resource, or null if there is none.
    #[inline]
    pub unsafe fn resource(this: *const Self, isolate: *mut Isolate) -> *mut String__ExternalStringResourceBase {
        let wrapper = Self::resource_wrapper(this, isolate);
        if !wrapper.is_null() {
            ExternalStringResourceWrapper::resource(wrapper)
        } else {
            std::ptr::null_mut::<String__ExternalStringResourceBase>()
        }
    }

    /// Used in the serializer/deserializer.
    #[inline]
    pub unsafe fn InitResourceDataAfterDeserialization(this: *mut Self, isolate: *mut Isolate) {
        if !Self::is_uncached(this) {
            internal_ExternalPointerMember_b9afb::Init(
                &raw mut (*this).resource_data_,
                HeapObject::address(&raw const (*this).base.base.base.base.base),
                IsolateForSandbox::new_Isolate(isolate),
                kNullAddress,
            );
        }
        let value = Self::resource(this, isolate);
        Self::UpdateDataCache(this, isolate, value);
    }

    /// Installs the already allocated `wrapper`.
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
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<Self>(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            ),
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*this).base.resource_),
            wrapper as *mut rt::c_void,
        );
        Self::UpdateDataCache(this, isolate, ExternalStringResourceWrapper::resource(wrapper));
    }

    /// Update the pointer cache to the external character array.
    /// The cached pointer is always valid, as the external character array does
    /// not move during lifetime.  Deserialization is the only exception, after
    /// which the pointer cache has to be refreshed.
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
            internal_ExternalPointerMember_b9afb::store(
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
            internal_ExternalPointerMember_b9afb::store(
                &raw mut (*this).resource_data_,
                IsolateForSandbox::new_Isolate(isolate),
                ((**(resource as *const *const String__ExternalStringResource_vtable)).data)(resource) as usize,
            );
        }
    }

    /// Releases the ownership of the resource, if any, to the caller.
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
    /// The underlying resource.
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

    /// Dispatched behavior.
    #[inline]
    pub unsafe fn Get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u8 {
        *Self::GetChars(this).offset(index as isize)
    }
}

impl ExternalTwoByteString {
    /// The underlying string resource.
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

    /// Dispatched behavior.
    #[inline]
    pub unsafe fn Get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 {
        *Self::GetChars(this).offset(index as isize)
    }
}

impl ConsStringIterator {
    #[inline]
    pub unsafe fn OffsetForDepth(depth: i32) -> i32 { depth & Self::kDepthMask }

    #[inline]
    pub unsafe fn PushLeft(this: *mut Self, string: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>) {
        let v_1 = (*this).depth_;
        (*this).depth_ = v_1.wrapping_add(1);
        *(&raw mut (*this).frames_ as *mut internal_Tagged_c3d49<ConsString, Tagged_HeapObject>)
            .offset((v_1 & Self::kDepthMask) as isize) = string;
    }

    #[inline]
    pub unsafe fn PushRight(this: *mut Self, string: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>) {
        // Inplace update.
        *(&raw mut (*this).frames_ as *mut internal_Tagged_c3d49<ConsString, Tagged_HeapObject>)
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

    /// TODO(solanes, v8:7790, chromium:1166095): Assess if we need to use
    /// Isolate/LocalIsolate and pipe them through, instead of using the slow
    /// version of the SharedStringAccessGuardIfNeeded.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, string: internal_Tagged_c3d49<String_, Tagged_HeapObject>, offset: u32) {
        ConsStringIterator::ctor(&raw mut (*this).iter_);
        (*this).is_one_byte_ = false;
        SharedStringAccessGuardIfNeeded::ctor(&raw mut (*this).access_guard_, string);
        Self::Reset(this, string, offset);
    }

    #[inline]
    pub unsafe fn Reset(
        this: *mut Self,
        mut string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mut offset: u32,
    ) {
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

    /// Counts the number of UTF-8 bytes for `length` characters,
    /// advancing the stream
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

    /// Counts the number of UTF-8 bytes for `length` characters,
    /// advancing the stream
    ///
    /// Returns the number of UTF-8 bytes written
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
            // Ensure that there's sufficient space for this character.
            //
            // This should normally always be the case, unless there is
            // in-sandbox memory corruption.
            // Alternatively, we could also over-allocate the output buffer by three
            // bytes (the maximum we can write OOB) or consider allocating it inside
            // the sandbox, but it's not clear if that would be worth the effort as the
            // performance overhead of this check appears to be negligible in practice.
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
    /// Conversion.
    /// "array index": an index allowed by the ES spec for JSArrays.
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

    /// "integer index": the string is the decimal representation of an
    /// integer in the range of a size_t. Useful for TypedArray accesses.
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
    /// Conversion.
    /// The following methods are defined on the Name class for convenience,
    /// but implemented here because they depend on String methods defined
    /// in this file.
    #[inline]
    pub unsafe fn IsArrayIndex(this: *mut Self) -> bool {
        let mut index: u32 = 0;
        Self::AsArrayIndex(this, &raw mut index)
    }

    #[inline]
    pub unsafe fn AsArrayIndex(this: *mut Self, index: *mut u32) -> bool {
        Is_String_(&raw const (*this).base.base)
            && String_::AsArrayIndex(
                Cast_569::<Self, String_>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                index,
            )
    }

    #[inline]
    pub unsafe fn AsIntegerIndex(this: *mut Self, index: *mut usize) -> bool {
        Is_String_(&raw const (*this).base.base)
            && String_::AsIntegerIndex(
                Cast_569::<Self, String_>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                index,
            )
    }
}

impl SubStringRange {
    #[inline]
    pub unsafe fn new(
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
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
    pub unsafe fn new(
        from: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        offset: i32,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> Self {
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
    /// Initializes padding bytes. Potentially zeros tail of the payload too!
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
    /// Initializes padding bytes. Potentially zeros tail of the payload too!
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
    /// Returns true if string can be internalized without copying. In such cases
    /// the string is inserted into the string table and its map is changed to an
    /// internalized equivalent.
    #[inline]
    pub unsafe fn IsInPlaceInternalizable_Tagged_String_(
        string: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
    ) -> bool {
        Self::IsInPlaceInternalizable(Map::instance_type(
            HeapObject::map(string.op_arrow() as *const HeapObject).op_arrow(),
        ))
    }

    #[inline]
    pub unsafe fn IsInPlaceInternalizable(instance_type: InstanceType) -> bool {
        match instance_type {
            instance_types::SEQ_TWO_BYTE_STRING_TYPE
            | instance_types::SEQ_ONE_BYTE_STRING_TYPE
            | instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE
            | instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE
            | instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE => true,
            _ => false,
        }
    }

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
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        SeqOneByteString::AllocatedSize(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SeqOneByteString>(raw_object).op_arrow(),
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
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        SeqTwoByteString::AllocatedSize(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SeqTwoByteString>(raw_object).op_arrow(),
        )
    }
}

impl String_ {
    pub unsafe fn SlowShare_DirectHandle(isolate: *mut Isolate, source: DirectHandle<Self>) -> DirectHandle<Self> {
        let flat = Self::Flatten_String__DirectHandle(isolate, source, allocation_type::kSharedOld);
        // Do not recursively call Share, so directly compute the sharing strategy for
        // the flat string, which could already be a copy or an existing string from
        // e.g. a shortcut ConsString.
        let mut new_map = MaybeDirectHandle::<Map>::new();
        match Factory::ComputeSharingStrategyForString(Isolate::factory(isolate), flat, &raw mut new_map) {
            string_transition_strategy::kCopy => {}
            string_transition_strategy::kInPlace => {
                // A relaxed write is sufficient here, because at this point the string
                // has not yet escaped the current thread.
                HeapObject::set_map_no_write_barrier(
                    flat.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
                    isolate,
                    new_map.ToHandleChecked().internal_op_deref_const_6bcd5(),
                    kRelaxedStore,
                );
                return flat;
            }
            string_transition_strategy::kAlreadyTransitioned => return flat,
            _ => {}
        }
        let length = Self::length(flat.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if Self::IsOneByteRepresentation(flat.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let copy = DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewRawSharedOneByteString_u32_51568(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    length,
                )
                .ToHandleChecked(),
            );
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            Self::WriteToFlat_u8(
                flat.internal_op_deref_const_6bcd5(),
                SeqOneByteString::GetChars(copy.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
                0,
                length,
            );
            return DirectHandle::<Self>::new_T_669::<SeqOneByteString>(copy);
        }
        let copy = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewRawSharedTwoByteString_u32_b88fb(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
            )
            .ToHandleChecked(),
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        Self::WriteToFlat_u16(
            flat.internal_op_deref_const_6bcd5(),
            SeqTwoByteString::GetChars(copy.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
            0,
            length,
        );
        DirectHandle::<Self>::new_T_669::<SeqTwoByteString>(copy)
    }

    pub unsafe fn SlowShare_Handle(isolate: *mut Isolate, source: Handle<Self>) -> Handle<Self> {
        let flat = Self::Flatten_String__Handle(isolate, source, allocation_type::kSharedOld);
        // Do not recursively call Share, so directly compute the sharing strategy for
        // the flat string, which could already be a copy or an existing string from
        // e.g. a shortcut ConsString.
        let mut new_map = MaybeDirectHandle::<Map>::new();
        match Factory::ComputeSharingStrategyForString(
            Isolate::factory(isolate),
            DirectHandle::<Self>::internal_new_T_674_f08ef(flat),
            &raw mut new_map,
        ) {
            string_transition_strategy::kCopy => {}
            string_transition_strategy::kInPlace => {
                // A relaxed write is sufficient here, because at this point the string
                // has not yet escaped the current thread.
                HeapObject::set_map_no_write_barrier(
                    flat.internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
                    isolate,
                    new_map.ToHandleChecked().internal_op_deref_const_6bcd5(),
                    kRelaxedStore,
                );
                return flat;
            }
            string_transition_strategy::kAlreadyTransitioned => return flat,
            _ => {}
        }
        let length = Self::length(flat.internal_op_arrow_const_e867b().op_arrow());
        if Self::IsOneByteRepresentation(flat.internal_op_arrow_const_e867b().op_arrow()) {
            let copy = FactoryBase::<Factory>::internal_NewRawSharedOneByteString_u32_51568(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
            )
            .ToHandleChecked();
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            Self::WriteToFlat_u8(
                flat.internal_op_deref_const_a21ff(),
                SeqOneByteString::GetChars(copy.internal_op_arrow_const_e867b().op_arrow(), no_gc),
                0,
                length,
            );
            return Handle::<Self>::new_T_172::<SeqOneByteString>(copy);
        }
        let copy = FactoryBase::<Factory>::internal_NewRawSharedTwoByteString_u32_b88fb(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
        )
        .ToHandleChecked();
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        Self::WriteToFlat_u16(
            flat.internal_op_deref_const_a21ff(),
            SeqTwoByteString::GetChars(copy.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            0,
            length,
        );
        Handle::<Self>::new_T_172::<SeqTwoByteString>(copy)
    }
}

pub unsafe fn MigrateExternalString(
    isolate: *mut Isolate,
    string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    internalized: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
) {
    let from_wrapper = ExternalString::resource_wrapper(
        internal_Cast_T_SourceLocation_520_d1ea1::<String_, ExternalString>(string, SourceLocation::CurrentIfDebug())
            .op_arrow(),
        isolate,
    );
    let mut to = internal_Tagged_c3d49::<ExternalString, Tagged_HeapObject>::new();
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
        new_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        isolate: *mut Isolate,
    ) {
        CppHeapPointerMember::SetupLazilyInitialized(&raw mut (*this).base.resource_);
        let is_uncached =
            (Map::instance_type(new_map.op_arrow()) as u32 & kUncachedExternalStringMask) == kUncachedExternalStringTag;
        if !is_uncached {
            internal_ExternalPointerMember_b9afb::Init(
                &raw mut (*this).resource_data_,
                HeapObject::address(&raw const (*this).base.base.base.base.base),
                IsolateForSandbox::new_Isolate(isolate),
                kNullAddress,
            );
        }
    }
}

impl String_ {
    pub unsafe fn MakeThin_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        internalized: internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
    ) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"MakeThinString".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
        );
        let initial_map = HeapObject::map_AcquireLoadTag(&raw const (*this).base.base.base, kAcquireLoad);
        let initial_shape = StringShape::new(initial_map);
        let mut may_contain_recorded_slots = initial_shape.IsIndirect();
        // Recorded slots never live on young-generation pages, so for a young string
        // there is nothing to remove. Checking that here lets
        // Heap::NotifyObjectSizeChange() skip its call to
        // Heap::ClearRecordedSlotRange() for a sizable fraction of all transitions: a
        // freshly built cons or sliced string that gets internalized has often never
        // been promoted.
        if may_contain_recorded_slots
            && HeapLayout::InYoungGeneration_Tagged_HeapObject(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            )
        {
            may_contain_recorded_slots = false;
        }
        let old_size = HeapObject::SizeFromMap(&raw const (*this).base.base.base, initial_map);
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let target_map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
            if Self::IsOneByteRepresentation(internalized.op_arrow() as *const Self) {
                roots.thin_one_byte_string_map()
            } else {
                roots.thin_two_byte_string_map()
            },
        );
        if initial_shape.IsExternal() {
            // Notify GC about the layout change before the transition to avoid
            // concurrent marking from observing any in-between state (e.g.
            // ExternalString map where the resource_ field is overwritten with a
            // tagged pointer).
            // ExternalString -> ThinString transitions can only happen on the
            // main-thread.
            Heap::NotifyObjectLayoutChange(
                Isolate::heap(Isolate::AsIsolate(isolate)),
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
                &raw const no_gc,
                StrongAlias::<InvalidateRecordedSlotsTag, bool>::base_new_T_68e01(true),
                StrongAlias::<InvalidateExternalPointerSlotsTag, bool>::base_new_T_68e01(true),
                size_of::<ThinString>() as i32,
            );
            MigrateExternalString(
                Isolate::AsIsolate(isolate),
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
                    internalized,
                ),
            );
        }
        // Update actual first and then do release store on the map word. This ensures
        // that the concurrent marker will read the pointer when visiting a
        // ThinString.
        let thin = internal_UncheckedCast_T_244_a746d::<Self, ThinString>(internal_Tagged_c3d49::<
            Self,
            Tagged_HeapObject,
        >::new_T(this));
        ThinString::set_actual(thin.op_arrow(), internalized, UPDATE_WRITE_BARRIER);
        let size_delta = old_size.wrapping_sub(size_of::<ThinString>() as i32);
        if size_delta != 0 {
            if !HeapLayout::InAnyLargeSpace(thin.base) {
                Heap::NotifyObjectSizeChange(
                    Isolate::heap(isolate),
                    thin.base,
                    old_size,
                    size_of::<ThinString>() as i32,
                    if may_contain_recorded_slots {
                        StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(true)
                    } else {
                        StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false)
                    },
                );
            } else {
                // We don't need special handling for the combination InAnyLargeSpace &&
                // may_contain_recorded_slots, because indirect strings never get that
                // large.
            }
        }
        if initial_shape.IsExternal() {
            HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
                &raw mut (*this).base.base.base,
                isolate,
                target_map,
                kReleaseStore,
            );
        } else {
            HeapObject::set_map_safe_transition::<Isolate>(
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
        internalized: internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
    ) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"MakeThinString".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
        );
        let initial_map = HeapObject::map_AcquireLoadTag(&raw const (*this).base.base.base, kAcquireLoad);
        let initial_shape = StringShape::new(initial_map);
        let mut may_contain_recorded_slots = initial_shape.IsIndirect();
        // Recorded slots never live on young-generation pages, so for a young string
        // there is nothing to remove. Checking that here lets
        // Heap::NotifyObjectSizeChange() skip its call to
        // Heap::ClearRecordedSlotRange() for a sizable fraction of all transitions: a
        // freshly built cons or sliced string that gets internalized has often never
        // been promoted.
        if may_contain_recorded_slots
            && HeapLayout::InYoungGeneration_Tagged_HeapObject(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            )
        {
            may_contain_recorded_slots = false;
        }
        let old_size = HeapObject::SizeFromMap(&raw const (*this).base.base.base, initial_map);
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let target_map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
            if Self::IsOneByteRepresentation(internalized.op_arrow() as *const Self) {
                roots.thin_one_byte_string_map()
            } else {
                roots.thin_two_byte_string_map()
            },
        );
        if initial_shape.IsExternal() {
            // Notify GC about the layout change before the transition to avoid
            // concurrent marking from observing any in-between state (e.g.
            // ExternalString map where the resource_ field is overwritten with a
            // tagged pointer).
            // ExternalString -> ThinString transitions can only happen on the
            // main-thread.
            Heap::NotifyObjectLayoutChange(
                Isolate::heap(LocalIsolate::AsIsolate(isolate)),
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
                &raw const no_gc,
                StrongAlias::<InvalidateRecordedSlotsTag, bool>::base_new_T_68e01(true),
                StrongAlias::<InvalidateExternalPointerSlotsTag, bool>::base_new_T_68e01(true),
                size_of::<ThinString>() as i32,
            );
            MigrateExternalString(
                LocalIsolate::AsIsolate(isolate),
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
                    internalized,
                ),
            );
        }
        // Update actual first and then do release store on the map word. This ensures
        // that the concurrent marker will read the pointer when visiting a
        // ThinString.
        let thin = internal_UncheckedCast_T_244_a746d::<Self, ThinString>(internal_Tagged_c3d49::<
            Self,
            Tagged_HeapObject,
        >::new_T(this));
        ThinString::set_actual(thin.op_arrow(), internalized, UPDATE_WRITE_BARRIER);
        let size_delta = old_size.wrapping_sub(size_of::<ThinString>() as i32);
        if size_delta != 0 {
            if !HeapLayout::InAnyLargeSpace(thin.base) {
                LocalHeap::NotifyObjectSizeChange(
                    LocalIsolate::heap(isolate),
                    thin.base,
                    old_size,
                    size_of::<ThinString>() as i32,
                    if may_contain_recorded_slots {
                        StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(true)
                    } else {
                        StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false)
                    },
                );
            } else {
                // We don't need special handling for the combination InAnyLargeSpace &&
                // may_contain_recorded_slots, because indirect strings never get that
                // large.
            }
        }
        if initial_shape.IsExternal() {
            HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<LocalIsolate>(
                &raw mut (*this).base.base.base,
                isolate,
                target_map,
                kReleaseStore,
            );
        } else {
            HeapObject::set_map_safe_transition::<LocalIsolate>(
                &raw mut (*this).base.base.base,
                isolate,
                target_map,
                kReleaseStore,
            );
        }
    }
}

pub unsafe fn ComputeExternalStringMap_0(
    isolate: *mut Isolate,
    string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    size: i32,
) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let shape = StringShape::new_Tagged_String_(string);
    let is_internalized = shape.IsInternalized();
    let is_shared = shape.IsShared();
    if size < size_of::<ExternalString>() as i32 {
        if is_internalized {
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.uncached_external_internalized_two_byte_string_map(),
            )
        } else {
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(if is_shared {
                roots.shared_uncached_external_two_byte_string_map()
            } else {
                roots.uncached_external_two_byte_string_map()
            })
        }
    } else if is_internalized {
        internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
            roots.external_internalized_two_byte_string_map(),
        )
    } else {
        internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(if is_shared {
            roots.shared_external_two_byte_string_map()
        } else {
            roots.external_two_byte_string_map()
        })
    }
}

pub unsafe fn ComputeExternalStringMap_1(
    isolate: *mut Isolate,
    string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    size: i32,
) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let shape = StringShape::new_Tagged_String_(string);
    let is_internalized = shape.IsInternalized();
    let is_shared = shape.IsShared();
    if size < size_of::<ExternalString>() as i32 {
        if is_internalized {
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                roots.uncached_external_internalized_one_byte_string_map(),
            )
        } else {
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(if is_shared {
                roots.shared_uncached_external_one_byte_string_map()
            } else {
                roots.uncached_external_one_byte_string_map()
            })
        }
    } else if is_internalized {
        internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
            roots.external_internalized_one_byte_string_map(),
        )
    } else {
        internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(if is_shared {
            roots.shared_external_one_byte_string_map()
        } else {
            roots.external_one_byte_string_map()
        })
    }
}

impl String_ {
    /// TODO(crbug.com/40096219): Unreachable, see SupportsExternalization().
    pub unsafe fn MakeExternalDuringGC_ExternalOneByteStringResource(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut String__ExternalOneByteStringResource,
    ) {
        let size = HeapObject::Size(&raw const (*this).base.base.base); // Byte size of the original string.
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map =
            ComputeExternalStringMap_1(isolate, internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), size);
        // Byte size of the external String object.
        let new_size = HeapObject::SizeFromMap(&raw const (*this).base.base.base, new_map);
        // Shared strings are never indirect.
        if !HeapLayout::InAnyLargeSpace(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base)) {
            Heap::NotifyObjectSizeChange(
                Isolate::heap(isolate),
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                size,
                new_size,
                StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false),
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
        let self_ = Cast_569::<Self, ExternalOneByteString>(this, SourceLocation::CurrentIfDebug());
        ExternalString::SetResourceWrapper(self_.op_arrow() as *mut ExternalString, isolate, wrapper);
        Heap::RegisterExternalString(
            Isolate::heap(isolate),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
        );
    }

    pub unsafe fn MakeExternalDuringGC_ExternalStringResource(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut String__ExternalStringResource,
    ) {
        let size = HeapObject::Size(&raw const (*this).base.base.base); // Byte size of the original string.
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map =
            ComputeExternalStringMap_0(isolate, internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), size);
        // Byte size of the external String object.
        let new_size = HeapObject::SizeFromMap(&raw const (*this).base.base.base, new_map);
        // Shared strings are never indirect.
        if !HeapLayout::InAnyLargeSpace(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base)) {
            Heap::NotifyObjectSizeChange(
                Isolate::heap(isolate),
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                size,
                new_size,
                StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false),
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
        let self_ = Cast_569::<Self, ExternalTwoByteString>(this, SourceLocation::CurrentIfDebug());
        ExternalString::SetResourceWrapper(self_.op_arrow() as *mut ExternalString, isolate, wrapper);
        Heap::RegisterExternalString(
            Isolate::heap(isolate),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
        );
    }

    pub unsafe fn MakeExternal(
        isolate: *mut Isolate,
        string: DirectHandle<Self>,
        resource: *mut String__ExternalStringResource,
    ) -> bool {
        // The wrapper is allocated up front, as this may trigger a GC, which isn't
        // allowed anymore once the transition starts. It takes over the resource only
        // if the transition happens.
        let wrapper = ExternalStringResourceWrapper::New(isolate);
        Self::MakeExternalWithWrapper(
            string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            resource,
            wrapper,
        )
    }

    pub unsafe fn MakeExternal_ExternalOneByteStringResource_ptr(
        isolate: *mut Isolate,
        string: DirectHandle<Self>,
        resource: *mut String__ExternalOneByteStringResource,
    ) -> bool {
        // See above.
        let wrapper = ExternalStringResourceWrapper::New(isolate);
        Self::MakeExternalWithWrapper_ExternalOneByteStringResource_ptr(
            string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            resource,
            wrapper,
        )
    }

    /// The non-allocating part of MakeExternal().
    pub unsafe fn MakeExternalWithWrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut String__ExternalStringResource,
        wrapper: *mut ExternalStringResourceWrapper,
    ) -> bool {
        // Disallow garbage collection to avoid possible GC vs string access deadlock.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"MakeExternalTwoByteString".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
        );
        // Externalizing twice leaks the external resource, so it's
        // prohibited by the API.
        let size = HeapObject::Size(&raw const (*this).base.base.base); // Byte size of the original string.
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
            return Self::MarkForExternalizationDuringGC::<String__ExternalStringResource, false>(
                this, isolate, resource,
            );
        }
        let is_internalized = Is_InternalizedString(&raw const (*this).base.base.base);
        let has_pointers =
            StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)).IsIndirect();
        rt::local!(mutex_guard, MutexGuardIf);
        MutexGuardIf::ctor(mutex_guard, Isolate::internalized_string_access(isolate), is_internalized);
        let _mutex_guard = rt::guard(mutex_guard);
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map =
            ComputeExternalStringMap_0(isolate, internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), size);
        // Byte size of the external String object.
        let new_size = HeapObject::SizeFromMap(&raw const (*this).base.base.base, new_map);
        if has_pointers {
            Heap::NotifyObjectLayoutChange(
                Isolate::heap(isolate),
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                &raw const no_gc,
                StrongAlias::<InvalidateRecordedSlotsTag, bool>::base_new_T_68e01(true),
                StrongAlias::<InvalidateExternalPointerSlotsTag, bool>::base_new_T_68e01(false),
                new_size,
            );
        }
        if !HeapLayout::InAnyLargeSpace(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base)) {
            Heap::NotifyObjectSizeChange(
                Isolate::heap(isolate),
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                size,
                new_size,
                if has_pointers {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(true)
                } else {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false)
                },
            );
        } else {
            // We don't need special handling for the combination InAnyLargeSpace &&
            // has_pointers, because indirect strings never get that large.
        }
        // The pointer table slots must be initialized before the new map is
        // installed. Otherwise, a GC marking thread may see the new map before the
        // slots are initialized and attempt to mark the (invalid) table entries as
        // alive.
        ExternalString::InitPointerTableFieldsDuringExternalization(this as *mut ExternalString, new_map, isolate);
        // We are storing the new map using release store after creating a filler in
        // the NotifyObjectSizeChange call for the left-over space to avoid races with
        // the sweeper thread.
        HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
            &raw mut (*this).base.base.base,
            isolate,
            new_map,
            kReleaseStore,
        );
        let self_ = Cast_569::<Self, ExternalTwoByteString>(this, SourceLocation::CurrentIfDebug());
        ExternalStringResourceWrapper::SetResource(wrapper, resource as *mut String__ExternalStringResourceBase);
        ExternalString::SetResourceWrapper(self_.op_arrow() as *mut ExternalString, isolate, wrapper);
        Heap::RegisterExternalString(
            Isolate::heap(isolate),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
        );
        // Force regeneration of the hash value.
        if is_internalized {
            Name::EnsureHash(self_.op_arrow() as *mut Name);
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
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"MakeExternalOneByteString".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
        );
        // Externalizing twice leaks the external resource, so it's
        // prohibited by the API.
        let size = HeapObject::Size(&raw const (*this).base.base.base); // Byte size of the original string.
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
            return Self::MarkForExternalizationDuringGC::<String__ExternalOneByteStringResource, true>(
                this, isolate, resource,
            );
        }
        let is_internalized = Is_InternalizedString(&raw const (*this).base.base.base);
        let has_pointers =
            StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this)).IsIndirect();
        rt::local!(mutex_guard, MutexGuardIf);
        MutexGuardIf::ctor(mutex_guard, Isolate::internalized_string_access(isolate), is_internalized);
        let _mutex_guard = rt::guard(mutex_guard);
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map =
            ComputeExternalStringMap_1(isolate, internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), size);
        if !HeapLayout::InAnyLargeSpace(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base)) {
            // Byte size of the external String object.
            let new_size = HeapObject::SizeFromMap(&raw const (*this).base.base.base, new_map);
            if has_pointers {
                Heap::NotifyObjectLayoutChange(
                    Isolate::heap(isolate),
                    Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                    &raw const no_gc,
                    StrongAlias::<InvalidateRecordedSlotsTag, bool>::base_new_T_68e01(true),
                    StrongAlias::<InvalidateExternalPointerSlotsTag, bool>::base_new_T_68e01(false),
                    new_size,
                );
            }
            Heap::NotifyObjectSizeChange(
                Isolate::heap(isolate),
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                size,
                new_size,
                if has_pointers {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(true)
                } else {
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false)
                },
            );
        } else {
            // We don't need special handling for the combination InAnyLargeSpace &&
            // has_pointers, because indirect strings never get that large.
        }
        // The pointer table slots must be initialized before the new map is
        // installed. Otherwise, a GC marking thread may see the new map before the
        // slots are initialized and attempt to mark the (invalid) table entries as
        // alive.
        ExternalString::InitPointerTableFieldsDuringExternalization(this as *mut ExternalString, new_map, isolate);
        // We are storing the new map using release store after creating a filler in
        // the NotifyObjectSizeChange call for the left-over space to avoid races with
        // the sweeper thread.
        HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
            &raw mut (*this).base.base.base,
            isolate,
            new_map,
            kReleaseStore,
        );
        let self_ = Cast_569::<Self, ExternalOneByteString>(this, SourceLocation::CurrentIfDebug());
        ExternalStringResourceWrapper::SetResource(wrapper, resource as *mut String__ExternalStringResourceBase);
        ExternalString::SetResourceWrapper(self_.op_arrow() as *mut ExternalString, isolate, wrapper);
        Heap::RegisterExternalString(
            Isolate::heap(isolate),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
        );
        // Force regeneration of the hash value.
        if is_internalized {
            Name::EnsureHash(self_.op_arrow() as *mut Name);
        }
        true
    }

    pub unsafe fn SupportsExternalization(
        this: *mut Self,
        encoding: crate::include::v8_primitive::String__Encoding,
    ) -> bool {
        if Is_ThinString(&raw const (*this).base.base.base) {
            return Self::SupportsExternalization(
                ThinString::actual(Cast_569::<Self, ThinString>(this, SourceLocation::CurrentIfDebug()).op_arrow())
                    .op_arrow() as *mut Self,
                encoding,
            );
        }
        // RO_SPACE strings cannot be externalized.
        if HeapLayout::InReadOnlySpace(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base)) {
            return false;
        }
        let shape = StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this));
        // Already an external string.
        if shape.IsExternal() {
            return false;
        }
        // Only strings in old space can be externalized.
        if HeapLayout::InYoungGeneration_Tagged_HeapObject(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
        ) {
            return false;
        }
        let page = MemoryChunk::MetadataNoIsolateCheck(MemoryChunk::FromHeapObject::<Self>(internal_Tagged_c3d49::<
            Self,
            Tagged_HeapObject,
        >::new_T(this)));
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

    /// Printing utility functions.
    /// - PrintUC16 prints the raw string contents to the given stream.
    ///   Non-printable characters are formatted as hex, but otherwise the string
    ///   is printed as-is.
    /// - StringShortPrint and StringPrint have extra formatting: they add a
    ///   prefix and suffix depending on the string kind, may add other information
    ///   such as the string heap object address, may truncate long strings, etc.
    pub unsafe fn PrefixForDebugPrint(this: *const Self) -> *const i8 {
        let shape = StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this));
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
        let shape = StringShape::new_Tagged_String_(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this));
        if shape.IsInternalized() {
            return rt::EMPTY.as_ptr();
        }
        c"\"".as_ptr()
    }

    pub unsafe fn StringShortPrint(this: *mut Self, accumulator: *mut StringStream) {
        let len = Self::length(this);
        StringStream::Add_u32(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"<String[%u]: ".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            len,
        );
        StringStream::Add(
            accumulator,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Self::PrefixForDebugPrint(this)),
        );
        if len > Self::kMaxShortPrintLength {
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"...<truncated>>".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
            );
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Self::SuffixForDebugPrint(this)),
            );
            StringStream::Put(accumulator, b'>' as i8);
            return;
        }
        Self::PrintUC16_StringStream_ptr(this, accumulator, 0, len as i32);
        StringStream::Add(
            accumulator,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Self::SuffixForDebugPrint(this)),
        );
        StringStream::Put(accumulator, b'>' as i8);
    }

    pub unsafe fn PrintUC16(this: *mut Self, os: *mut ostream, start: i32, mut end: i32) {
        if end < 0 {
            end = Self::length(this) as i32;
        }
        rt::local!(stream, StringCharacterStream);
        StringCharacterStream::ctor(
            stream,
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            start as u32,
        );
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
        rt::local!(stream, StringCharacterStream);
        StringCharacterStream::ctor(
            stream,
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            start as u32,
        );
        let _stream = rt::guard(stream);
        let mut i = start;
        while i < end && StringCharacterStream::HasMore(stream) {
            let c = StringCharacterStream::GetNext(stream);
            if c == b'\n' as u16 {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"\\n".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                );
            } else if c == 13 {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"\\r".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                );
            } else if c == 92 {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"\\\\".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                );
            } else if isprint(c as i32) == 0 {
                StringStream::Add_u16(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"\\x%02x".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    c,
                );
            } else {
                StringStream::Put(accumulator, c as i8);
            }
            i = i.wrapping_add(1);
        }
    }

    /// This is used for calculating array indices but differs from an
    /// Array Index in the regard that this does not support the full
    /// array index range. This only supports positive numbers less than
    /// or equal to INT_MAX.
    ///
    /// String::AsArrayIndex might be a better fit if you're looking to
    /// calculate the array index.
    ///
    /// if val < 0 or val > INT_MAX, returns -1
    /// if 0 <= val <= INT_MAX, returns val
    pub unsafe fn ToArrayIndex(addr: usize) -> i32 {
        let key = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_usize_70aa1(addr);
        let mut index: u32 = 0;
        if !Self::AsArrayIndex(key.op_arrow(), &raw mut index) {
            return -1;
        }
        if index <= 2147483647 {
            return index as i32;
        }
        -1
    }

    /// ES6 section 7.1.3.1 ToNumber Applied to the String Type
    pub unsafe fn ToNumber_DirectHandle(isolate: *mut Isolate, subject: DirectHandle<Self>) -> DirectHandle_Number {
        DirectHandle_Number::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            StringToDouble_Isolate_ptr(isolate, subject, ALLOW_NON_DECIMAL_PREFIX, 0.0),
        ))
    }

    pub unsafe fn ToNumber_Handle(isolate: *mut Isolate, subject: Handle<Self>) -> Handle_Number {
        FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            StringToDouble_Isolate_ptr(
                isolate,
                DirectHandle::<Self>::internal_new_T_674_f08ef(subject),
                ALLOW_NON_DECIMAL_PREFIX,
                0.0,
            ),
        )
    }

    pub unsafe fn SlowGetFlatContent(
        ret: *mut String__FlatContent,
        this: *mut Self,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        let mut string = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this);
        let mut shape = StringShape::new_Tagged_String_(string);
        let mut offset: u32 = 0;
        // Extract cons- and sliced strings.
        if shape.IsCons() {
            let cons =
                internal_Cast_T_SourceLocation_520_d1ea1::<Self, ConsString>(string, SourceLocation::CurrentIfDebug());
            if !ConsString::IsFlat(cons.op_arrow()) {
                *ret = String__FlatContent::new(no_gc);
                return;
            }
            string = ConsString::first(cons.op_arrow());
            shape = StringShape::new_Tagged_String_(string);
        } else if shape.IsSliced() {
            let slice = internal_Cast_T_SourceLocation_520_d1ea1::<Self, SlicedString>(
                string,
                SourceLocation::CurrentIfDebug(),
            );
            offset = SlicedString::offset(slice.op_arrow()) as u32;
            string = SlicedString::parent(slice.op_arrow());
            shape = StringShape::new_Tagged_String_(string);
        }
        // Extract thin strings.
        if shape.IsThin() {
            let thin =
                internal_Cast_T_SourceLocation_520_d1ea1::<Self, ThinString>(string, SourceLocation::CurrentIfDebug());
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
                &raw mut string,
                ThinString::actual(thin.op_arrow()),
            );
            shape = StringShape::new_Tagged_String_(string);
        }
        *ret = {
            rt::temp!(t_1, __Cr_optional_695cf<String__FlatContent, __optional_move_base_FlatContent_0>);
            Self::TryGetFlatContentFromDirectString(t_1.p(), no_gc, string, offset, Self::length(this), access_guard);
            *__Cr_optional_695cf::<String__FlatContent, __optional_move_base_FlatContent_0>::__Cr_value_afa9d(
                t_1.live(),
            )
        };
    }

    /// Return a UTF8 representation of this string.
    ///
    /// The output string is null terminated and any null characters in the source
    /// string are replaced with spaces. The length of the output buffer is
    /// returned in length_output if that is not a null pointer. This string
    /// should be nearly flat, otherwise the performance of this method may be
    /// very slow (quadratic in the length).
    pub unsafe fn ToCString_u32(
        this: *mut Self,
        offset: u32,
        length: u32,
        length_return: *mut usize,
    ) -> unique_ptr_i8_array {
        let _cmp = CmpLEImpl_u32_u32(length, Self::kMaxLength);
        rt::check!(_cmp, V8_Fatal, c"length <= String::kMaxLength");
        rt::local!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), offset);
        let _stream = rt::guard(stream);
        // First, compute the required size of the output buffer.
        let utf8_bytes = StringCharacterStream::CountUtf8Bytes(stream, length);
        if !length_return.is_null() {
            *length_return = utf8_bytes;
        }
        // Second, allocate the output buffer.
        let capacity = utf8_bytes.wrapping_add(1);
        let result = NewArray::<i8>(capacity);
        // Third, encode the string into the output buffer.
        StringCharacterStream::Reset(stream, internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), offset);
        let pos = StringCharacterStream::WriteUtf8Bytes(stream, length, result, utf8_bytes);
        // Add an explicit null terminator
        *result.add(pos) = 0;
        unique_ptr_i8_array::new_445(result)
    }

    pub unsafe fn ToCString(this: *mut Self, length_return: *mut usize) -> unique_ptr_i8_array {
        Self::ToCString_u32(this, 0, Self::length(this), length_return)
    }

    pub unsafe fn ToStdString(ret: *mut string, this: *mut Self) {
        let length = Self::length(this);
        let _cmp = CmpLEImpl_u32_u32(length, Self::kMaxLength);
        rt::check!(_cmp, V8_Fatal, c"length <= String::kMaxLength");
        rt::local!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), 0);
        let _stream = rt::guard(stream);
        let utf8_bytes = StringCharacterStream::CountUtf8Bytes(stream, length);
        string::ctor(ret);
        let _result = rt::guard(ret);
        string::__Cr_resize_usize_e5ae4(ret, utf8_bytes);
        StringCharacterStream::Reset(stream, internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), 0);
        StringCharacterStream::WriteUtf8Bytes(stream, length, string::__Cr_data_2ff9e(ret), utf8_bytes);
        core::mem::forget(_result);
    }

    /// Helper function for flattening strings.
    pub unsafe fn WriteToFlat_u8(
        source: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        sink: *mut u8,
        start: u32,
        length: u32,
    ) {
        {
            rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
            SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
            Self::WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(source, sink, start, length, t_1.live());
        }
    }

    pub unsafe fn WriteToFlat_u16(
        source: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        sink: *mut u16,
        start: u32,
        length: u32,
    ) {
        {
            rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
            SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
            Self::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(source, sink, start, length, t_1.live());
        }
    }

    pub unsafe fn WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(
        mut source: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        mut sink: *mut u8,
        mut start: u32,
        mut length: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        if length == 0 {
            return;
        }
        loop {
            if {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_2ae9);
                Self::DispatchToSpecificType_5bc0(source.op_arrow(), {
                    Overload_Lambda_Lambda_2ae9::ctor(
                        &raw mut t_1,
                        String__WriteToFlat_Lambda_821::<u8> {
                            sink: &raw mut sink,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_Lambda_828::<u8> {
                            sink: &raw mut sink,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_Lambda_835::<u8> {
                            sink: &raw mut sink,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_Lambda_841::<u8> {
                            sink: &raw mut sink,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_Lambda_847::<u8> {
                            start: &raw mut start,
                            length: &raw mut length,
                            sink: &raw mut sink,
                            access_guard,
                            source: &raw mut source,
                            no_gc: &raw mut no_gc,
                        },
                        String__WriteToFlat_Lambda_910::<u8> {
                            source: &raw mut source,
                            start: &raw mut start,
                            _of: std::marker::PhantomData,
                        },
                        String__WriteToFlat_Lambda_917::<u8> { source: &raw mut source, _of: std::marker::PhantomData },
                    );
                    &raw mut t_1
                })
            } {
                return;
            }
        }
    }

    pub unsafe fn WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
        mut source: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        mut sink: *mut u16,
        mut start: u32,
        mut length: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        if length == 0 {
            return;
        }
        loop {
            if {
                let mut t_1 = rt::room!(Overload_Lambda_Lambda_9449);
                Self::DispatchToSpecificType_a650(source.op_arrow(), {
                    Overload_Lambda_Lambda_9449::ctor(
                        &raw mut t_1,
                        String__WriteToFlat_Lambda_821::<u16> {
                            sink: &raw mut sink,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_Lambda_828::<u16> {
                            sink: &raw mut sink,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_Lambda_835::<u16> {
                            sink: &raw mut sink,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_Lambda_841::<u16> {
                            sink: &raw mut sink,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        String__WriteToFlat_Lambda_847::<u16> {
                            start: &raw mut start,
                            length: &raw mut length,
                            sink: &raw mut sink,
                            access_guard,
                            source: &raw mut source,
                            no_gc: &raw mut no_gc,
                        },
                        String__WriteToFlat_Lambda_910::<u16> {
                            source: &raw mut source,
                            start: &raw mut start,
                            _of: std::marker::PhantomData,
                        },
                        String__WriteToFlat_Lambda_917::<u16> {
                            source: &raw mut source,
                            _of: std::marker::PhantomData,
                        },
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
pub struct String__WriteToFlat_Lambda_821<SinkCharT> {
    pub sink: *mut *mut SinkCharT,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl String__WriteToFlat_Lambda_821<u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqOneByteString_const_0e9f1(
        this: *const Self,
        str_: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"StringWriteToFlatSeqOneByteString".as_ptr(),
                __size_: 33,
                _of: std::marker::PhantomData,
            },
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

impl String__WriteToFlat_Lambda_821<u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqOneByteString_const_1a858(
        this: *const Self,
        str_: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"StringWriteToFlatSeqOneByteString".as_ptr(),
                __size_: 33,
                _of: std::marker::PhantomData,
            },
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
pub struct String__WriteToFlat_Lambda_828<SinkCharT> {
    pub sink: *mut *mut SinkCharT,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl String__WriteToFlat_Lambda_828<u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqTwoByteString_const_5be19(
        this: *const Self,
        str_: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"StringWriteToFlatSeqTwoByteString".as_ptr(),
                __size_: 33,
                _of: std::marker::PhantomData,
            },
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

impl String__WriteToFlat_Lambda_828<u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_SeqTwoByteString_const_6ba72(
        this: *const Self,
        str_: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"StringWriteToFlatSeqTwoByteString".as_ptr(),
                __size_: 33,
                _of: std::marker::PhantomData,
            },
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
pub struct String__WriteToFlat_Lambda_835<SinkCharT> {
    pub sink: *mut *mut SinkCharT,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl String__WriteToFlat_Lambda_835<u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalOneByteString_const_a5b3d(
        this: *const Self,
        str_: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"StringWriteToFlatExternalOneByteString".as_ptr(),
                __size_: 38,
                _of: std::marker::PhantomData,
            },
        );
        CopyChars_u8_u8(
            *(*this).sink,
            ExternalOneByteString::GetChars(str_.op_arrow()).offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

impl String__WriteToFlat_Lambda_835<u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalOneByteString_const_6fcb0(
        this: *const Self,
        str_: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"StringWriteToFlatExternalOneByteString".as_ptr(),
                __size_: 38,
                _of: std::marker::PhantomData,
            },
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
pub struct String__WriteToFlat_Lambda_841<SinkCharT> {
    pub sink: *mut *mut SinkCharT,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl String__WriteToFlat_Lambda_841<u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalTwoByteString_const_57c58(
        this: *const Self,
        str_: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"StringWriteToFlatExternalTwoByteString".as_ptr(),
                __size_: 38,
                _of: std::marker::PhantomData,
            },
        );
        CopyChars_u16_u8(
            *(*this).sink,
            ExternalTwoByteString::GetChars(str_.op_arrow()).offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

impl String__WriteToFlat_Lambda_841<u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ExternalTwoByteString_const_a7952(
        this: *const Self,
        str_: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"StringWriteToFlatExternalTwoByteString".as_ptr(),
                __size_: 38,
                _of: std::marker::PhantomData,
            },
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
pub struct String__WriteToFlat_Lambda_847<SinkCharT> {
    pub start: *mut u32,
    pub length: *mut u32,
    pub sink: *mut *mut SinkCharT,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub source: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}

impl String__WriteToFlat_Lambda_847<u8> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ConsString_const_9782a(
        this: *const Self,
        cons_string: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"StringWriteToFlatConsString".as_ptr(),
                __size_: 27,
                _of: std::marker::PhantomData,
            },
        );
        let first = ConsString::first(cons_string.op_arrow());
        let boundary = String_::length(first.op_arrow());
        // Here we explicitly use signed ints as the values can become
        // negative. The sum of {first_length} and {second_length} is
        // always {length}, but the values can become negative, in which
        // case no characters of the respective string are needed.
        let first_length = boundary.wrapping_sub(*(*this).start) as i32;
        let second_length = (*(*this).length as i32).wrapping_sub(first_length);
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
                    && ConsString::second(cons_string.op_arrow()).base.base.op_eq::<1>(first.base.base)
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
                            internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
                                second,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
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

impl String__WriteToFlat_Lambda_847<u16> {
    #[inline]
    pub unsafe fn internal_call_Tagged_ConsString_const_1227c(
        this: *const Self,
        cons_string: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"StringWriteToFlatConsString".as_ptr(),
                __size_: 27,
                _of: std::marker::PhantomData,
            },
        );
        let first = ConsString::first(cons_string.op_arrow());
        let boundary = String_::length(first.op_arrow());
        // Here we explicitly use signed ints as the values can become
        // negative. The sum of {first_length} and {second_length} is
        // always {length}, but the values can become negative, in which
        // case no characters of the respective string are needed.
        let first_length = boundary.wrapping_sub(*(*this).start) as i32;
        let second_length = (*(*this).length as i32).wrapping_sub(first_length);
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
                    && ConsString::second(cons_string.op_arrow()).base.base.op_eq::<1>(first.base.base)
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
                            internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
                                second,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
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
pub struct String__WriteToFlat_Lambda_910<SinkCharT> {
    pub source: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    pub start: *mut u32,
    pub _of: std::marker::PhantomData<SinkCharT>,
}

impl<SinkCharT: Copy> String__WriteToFlat_Lambda_910<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, slice: internal_Tagged_c3d49<SlicedString, Tagged_HeapObject>) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"StringWriteToFlatSlicedString".as_ptr(),
                __size_: 29,
                _of: std::marker::PhantomData,
            },
        );
        let offset = SlicedString::offset(slice.op_arrow()) as u32;
        *(*this).source = SlicedString::parent(slice.op_arrow());
        *(*this).start = (*(*this).start).wrapping_add(offset);
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__WriteToFlat_Lambda_917<SinkCharT> {
    pub source: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    pub _of: std::marker::PhantomData<SinkCharT>,
}

impl<SinkCharT: Copy> String__WriteToFlat_Lambda_917<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, thin_string: internal_Tagged_c3d49<ThinString, Tagged_HeapObject>) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"StringWriteToFlatThinString".as_ptr(),
                __size_: 27,
                _of: std::marker::PhantomData,
            },
        );
        internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
            (*this).source,
            ThinString::actual(thin_string.op_arrow()),
        );
        false
    }
}

pub unsafe fn WriteNonConsToFlat2_u8(
    mut src: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    shape: StringShape,
    mut dst: *mut u8,
    mut src_index: u32,
    mut length: u32,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> *mut u8 {
    let mut t_1 = rt::room!(Overload_Lambda_Lambda_6273);
    StringShape::DispatchToSpecificType_7876(&raw const shape, src, {
        Overload_Lambda_Lambda_6273::ctor(
            &raw mut t_1,
            WriteNonConsToFlat2_Lambda_940::<u8> {
                dst: &raw mut dst,
                no_gc,
                aguard,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_Lambda_944::<u8> {
                dst: &raw mut dst,
                no_gc,
                aguard,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_Lambda_948::<u8> {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_Lambda_952::<u8> {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_Lambda_956::<u8> {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
                aguard,
                no_gc,
            },
            WriteNonConsToFlat2_Lambda_962::<u8> {
                src: &raw mut src,
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
                aguard,
                no_gc,
            },
            WriteNonConsToFlat2_Lambda_967::<u8> { _empty: 0, _of: std::marker::PhantomData },
        );
        &raw mut t_1
    })
}

pub unsafe fn WriteNonConsToFlat2_u16(
    mut src: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    shape: StringShape,
    mut dst: *mut u16,
    mut src_index: u32,
    mut length: u32,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> *mut u16 {
    let mut t_1 = rt::room!(Overload_Lambda_Lambda_4747);
    StringShape::DispatchToSpecificType_050a(&raw const shape, src, {
        Overload_Lambda_Lambda_4747::ctor(
            &raw mut t_1,
            WriteNonConsToFlat2_Lambda_940::<u16> {
                dst: &raw mut dst,
                no_gc,
                aguard,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_Lambda_944::<u16> {
                dst: &raw mut dst,
                no_gc,
                aguard,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_Lambda_948::<u16> {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_Lambda_952::<u16> {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2_Lambda_956::<u16> {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
                aguard,
                no_gc,
            },
            WriteNonConsToFlat2_Lambda_962::<u16> {
                src: &raw mut src,
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
                aguard,
                no_gc,
            },
            WriteNonConsToFlat2_Lambda_967::<u16> { _empty: 0, _of: std::marker::PhantomData },
        );
        &raw mut t_1
    })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2_Lambda_940<SinkCharT> {
    pub dst: *mut *mut SinkCharT,
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

impl WriteNonConsToFlat2_Lambda_940<u8> {
    #[inline]
    pub unsafe fn local_call_Tagged_SeqOneByteString_const_81b09(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) -> *mut u8 {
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

impl WriteNonConsToFlat2_Lambda_940<u16> {
    #[inline]
    pub unsafe fn local_call_Tagged_SeqOneByteString_const_6a50c(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>,
    ) -> *mut u16 {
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
pub struct WriteNonConsToFlat2_Lambda_944<SinkCharT> {
    pub dst: *mut *mut SinkCharT,
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

impl WriteNonConsToFlat2_Lambda_944<u8> {
    #[inline]
    pub unsafe fn local_call_Tagged_SeqTwoByteString_const_88b6a(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) -> *mut u8 {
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

impl WriteNonConsToFlat2_Lambda_944<u16> {
    #[inline]
    pub unsafe fn local_call_Tagged_SeqTwoByteString_const_276e7(
        this: *const Self,
        s: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>,
    ) -> *mut u16 {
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
pub struct WriteNonConsToFlat2_Lambda_948<SinkCharT> {
    pub dst: *mut *mut SinkCharT,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

impl WriteNonConsToFlat2_Lambda_948<u8> {
    #[inline]
    pub unsafe fn local_call_Tagged_ExternalOneByteString_const_7b7a9(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> *mut u8 {
        CopyChars_u8_u8(
            *(*this).dst,
            ExternalOneByteString::GetChars(s.op_arrow()).offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

impl WriteNonConsToFlat2_Lambda_948<u16> {
    #[inline]
    pub unsafe fn local_call_Tagged_ExternalOneByteString_const_a52f8(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> *mut u16 {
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
pub struct WriteNonConsToFlat2_Lambda_952<SinkCharT> {
    pub dst: *mut *mut SinkCharT,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

impl WriteNonConsToFlat2_Lambda_952<u8> {
    #[inline]
    pub unsafe fn local_call_Tagged_ExternalTwoByteString_const_89a0e(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> *mut u8 {
        CopyChars_u16_u8(
            *(*this).dst,
            ExternalTwoByteString::GetChars(s.op_arrow()).offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

impl WriteNonConsToFlat2_Lambda_952<u16> {
    #[inline]
    pub unsafe fn local_call_Tagged_ExternalTwoByteString_const_d11e7(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> *mut u16 {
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
pub struct WriteNonConsToFlat2_Lambda_956<SinkCharT> {
    pub dst: *mut *mut SinkCharT,
    pub src_index: *mut u32,
    pub length: *mut u32,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}

impl WriteNonConsToFlat2_Lambda_956<u8> {
    #[inline]
    pub unsafe fn local_call_Tagged_SlicedString_const_1b882(
        this: *const Self,
        s: internal_Tagged_c3d49<SlicedString, Tagged_HeapObject>,
    ) -> *mut u8 {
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

impl WriteNonConsToFlat2_Lambda_956<u16> {
    #[inline]
    pub unsafe fn local_call_Tagged_SlicedString_const_f9296(
        this: *const Self,
        s: internal_Tagged_c3d49<SlicedString, Tagged_HeapObject>,
    ) -> *mut u16 {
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
pub struct WriteNonConsToFlat2_Lambda_962<SinkCharT> {
    pub src: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    pub dst: *mut *mut SinkCharT,
    pub src_index: *mut u32,
    pub length: *mut u32,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}

impl WriteNonConsToFlat2_Lambda_962<u8> {
    #[inline]
    pub unsafe fn local_call_Tagged_ThinString_const_5f814(
        this: *const Self,
        s: internal_Tagged_c3d49<ThinString, Tagged_HeapObject>,
    ) -> *mut u8 {
        let actual = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
            ThinString::actual(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, ThinString>(
                    *(*this).src,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
        );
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

impl WriteNonConsToFlat2_Lambda_962<u16> {
    #[inline]
    pub unsafe fn local_call_Tagged_ThinString_const_6cd5b(
        this: *const Self,
        s: internal_Tagged_c3d49<ThinString, Tagged_HeapObject>,
    ) -> *mut u16 {
        let actual = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
            ThinString::actual(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, ThinString>(
                    *(*this).src,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
        );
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
pub struct WriteNonConsToFlat2_Lambda_967<SinkCharT> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<SinkCharT>,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2_Lambda_967<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>) -> *mut SinkCharT {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[inline(always)]
pub unsafe fn wtf_push(
    top: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    stack: *mut SmallVector_Tagged_String__32,
    value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
) {
    if !(*top).base.is_null() {
        SmallVector_Tagged_String__32::push_back(stack, *top);
    }
    *top = value;
}

#[inline(always)]
pub unsafe fn wtf_try_pop(
    top: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    stack: *mut SmallVector_Tagged_String__32,
    value: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
) -> bool {
    if !(*top).base.is_null() {
        *value = *top;
        *top = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
        return true;
    }
    if !SmallVector_Tagged_String__32::empty(stack) {
        *value = *SmallVector_Tagged_String__32::back(stack);
        SmallVector_Tagged_String__32::base_pop_back_usize_7af63(stack, 1);
        return true;
    }
    false
}

/// Omits repeated flattening of one string (based on pointer identity) by
/// remembering its first flattened position, and simply copying that region
/// when encountering it again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteToFlat_RepeatOptimizer<SinkCharT> {
    /// Only enable once we've seen a candidate, to reduce overhead.
    pub enabled_: bool,
    /// Maps a Tagged<String>::ptr() to its first flattened occurrence.
    pub first_occurrence_:
        __Cr_unordered_map_1adad<usize, *const SinkCharT, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
    pub _of: std::marker::PhantomData<SinkCharT>,
}

impl<SinkCharT: Copy> rt::Destroy for WriteToFlat_RepeatOptimizer<SinkCharT> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WriteToFlat_RepeatOptimizer<SinkCharT>) {
        WriteToFlat_RepeatOptimizer::<SinkCharT>::dtor(this)
    }
}

impl<SinkCharT: Copy> WriteToFlat_RepeatOptimizer<SinkCharT> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            enabled_: false,
            first_occurrence_: __Cr_unordered_map_1adad::<
                usize,
                *const SinkCharT,
                __Cr_hash_27b25<usize>,
                __Cr_equal_to_7c429<usize>,
            >::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unordered_map_1adad::<usize, *const SinkCharT, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>::__Cr_dtor_0fbf7(&raw mut (*this).first_occurrence_);
    }

    #[inline(always)]
    pub unsafe fn RecordFirstOccurrence(
        this: *mut Self,
        s: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        position: *const SinkCharT,
    ) where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<usize, *const SinkCharT>, pair<usize, *const SinkCharT>>,
            __hash_node_destructor<
                allocator<__hash_node<__hash_value_type<usize, *const SinkCharT>, pair<usize, *const SinkCharT>>>,
            >,
            __hash_node<__hash_value_type<usize, *const SinkCharT>, pair<usize, *const SinkCharT>>,
        >: rt::Destroy,
    {
        (*this).enabled_ = true;
        let it = __Cr_unordered_map_1adad::<usize, *const SinkCharT, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>::__Cr_find_usize_ref_ddded(&raw mut (*this).first_occurrence_, &s.base.base.ptr());
        if __Cr_op_eq_T_T_95895::<usize, *const SinkCharT>(it, __Cr_unordered_map_1adad::<usize, *const SinkCharT, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>::end(&raw mut (*this).first_occurrence_)) {
            __Cr_unordered_map_1adad::<usize, *const SinkCharT, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>::__Cr_insert_T_c5501(&raw mut (*this).first_occurrence_, &mut pair::<usize, *const SinkCharT>::__Cr_new_T_T_155_a811d(s.base.base.ptr(), position));
        }
    }

    #[inline(always)]
    pub unsafe fn enabled(this: *const Self) -> bool { (*this).enabled_ }
}

impl WriteToFlat_RepeatOptimizer<u8> {
    #[inline(always)]
    pub unsafe fn TryApply(
        this: *mut Self,
        s: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        current_position: *mut *mut u8,
    ) -> bool {
        if (*this).enabled_ {
            let it = unordered_map_usize_const_u8_ptr::__Cr_find_usize_ref_ddded(
                &raw mut (*this).first_occurrence_,
                &s.base.base.ptr(),
            );
            if !__Cr_op_eq_T_T_95895::<usize, *const u8>(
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

impl WriteToFlat_RepeatOptimizer<u16> {
    #[inline(always)]
    pub unsafe fn TryApply_u16_ptr_ptr(
        this: *mut Self,
        s: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        current_position: *mut *mut u16,
    ) -> bool {
        if (*this).enabled_ {
            let it = unordered_map_usize_const_u16_ptr::__Cr_find_usize_ref_ddded(
                &raw mut (*this).first_occurrence_,
                &s.base.base.ptr(),
            );
            if !__Cr_op_eq_T_T_95895::<usize, *const u16>(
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

#[inline(always)]
pub unsafe fn WriteToFlat2Impl_1_u8(
    rdst: *mut *mut u8,
    top: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    stack: *mut SmallVector_Tagged_String__32,
    ropt: *mut WriteToFlat_RepeatOptimizer<u8>,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    let mut s = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
    while wtf_try_pop(top, stack, &raw mut s) {
        let mut shape = StringShape::new_Tagged_String_(s);
        if WriteToFlat_RepeatOptimizer::<u8>::TryApply(ropt, s, rdst) {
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
            let cons =
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(s, SourceLocation::CurrentIfDebug());
            let first = ConsString::first(cons.op_arrow());
            wtf_push(top, stack, first);
            s = ConsString::second(cons.op_arrow());
            if s.base.base.op_eq::<1>(first.base.base) {
                WriteToFlat_RepeatOptimizer::<u8>::RecordFirstOccurrence(ropt, s, *rdst);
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
    top: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    stack: *mut SmallVector_Tagged_String__32,
    ropt: *mut WriteToFlat_RepeatOptimizer<u16>,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    let mut s = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
    while wtf_try_pop(top, stack, &raw mut s) {
        let mut shape = StringShape::new_Tagged_String_(s);
        if WriteToFlat_RepeatOptimizer::<u16>::TryApply_u16_ptr_ptr(ropt, s, rdst) {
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
            let cons =
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(s, SourceLocation::CurrentIfDebug());
            let first = ConsString::first(cons.op_arrow());
            wtf_push(top, stack, first);
            s = ConsString::second(cons.op_arrow());
            if s.base.base.op_eq::<1>(first.base.base) {
                WriteToFlat_RepeatOptimizer::<u16>::RecordFirstOccurrence(ropt, s, *rdst);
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
    top: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    stack: *mut SmallVector_Tagged_String__32,
    ropt: *mut WriteToFlat_RepeatOptimizer<u8>,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    let mut s = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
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
            let cons =
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(s, SourceLocation::CurrentIfDebug());
            let first = ConsString::first(cons.op_arrow());
            wtf_push(top, stack, first);
            s = ConsString::second(cons.op_arrow());
            if s.base.base.op_eq::<1>(first.base.base) {
                WriteToFlat_RepeatOptimizer::<u8>::RecordFirstOccurrence(ropt, s, *rdst);
            }
            shape = StringShape::new_Tagged_String_(s);
        }
        if !shape.IsSequentialOneByte() || WriteToFlat_RepeatOptimizer::<u8>::enabled(ropt) {
            // Exit the specialized variant. Note the caller MUST follow up with
            // the kGeneric variant.
            wtf_push(top, stack, s);
            return;
        }
        let chars = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
            internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(s, SourceLocation::CurrentIfDebug())
                .op_arrow(),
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
    top: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    stack: *mut SmallVector_Tagged_String__32,
    ropt: *mut WriteToFlat_RepeatOptimizer<u16>,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) {
    let mut s = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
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
            let cons =
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(s, SourceLocation::CurrentIfDebug());
            let first = ConsString::first(cons.op_arrow());
            wtf_push(top, stack, first);
            s = ConsString::second(cons.op_arrow());
            if s.base.base.op_eq::<1>(first.base.base) {
                WriteToFlat_RepeatOptimizer::<u16>::RecordFirstOccurrence(ropt, s, *rdst);
            }
            shape = StringShape::new_Tagged_String_(s);
        }
        if !shape.IsSequentialOneByte() || WriteToFlat_RepeatOptimizer::<u16>::enabled(ropt) {
            // Exit the specialized variant. Note the caller MUST follow up with
            // the kGeneric variant.
            wtf_push(top, stack, s);
            return;
        }
        let chars = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
            internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(s, SourceLocation::CurrentIfDebug())
                .op_arrow(),
            *no_gc,
            aguard,
        );
        let length = String_::length(s.op_arrow());
        *rdst = (*rdst).offset((length as isize).wrapping_neg());
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(*rdst, chars, length as usize);
    }
}

impl String_ {
    /// Note: this WriteToFlat variant is optimized for the common append-to-end
    /// string builder pattern. Unlike the more generic WriteToFlat, it supports
    /// only full string serialization (and *not* substring extraction).
    ///
    /// TODO(jgruber): Rename this and helper functions. Change the signature to
    /// remove src_index and length arguments, which are required to be 0 and
    /// src->length() due to the implementation.
    ///
    /// `src_index` and `length` always refer to the desired substring within
    /// `src`. `dst` is guaranteed to fit `length`, and is written to
    /// starting at index 0.
    pub unsafe fn WriteToFlat2_u8(
        dst: *mut u8,
        src: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
        src_index: u32,
        length: u32,
        aguard: *const SharedStringAccessGuardIfNeeded,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        // Limitations of the current implementation, which only supports flattening
        // the entire string.
        // See also: https://crbug.com/415407113.
        // The most common form of cons strings are degenerate unbalanced left-heavy
        // binary trees (i.e. where `second` is a flat string and `first` another
        // cons string). This form is created when building a string by appending
        // repeatedly: `str = "a" + "b" + ... + "z";
        //
        // To optimize for this, we flatten in reverse-DFS order, i.e. right-to-left.
        // This way, the stack never grows beyond size 1. Additionally, we elide the
        // stack push for the element that will immediately be processed next.
        // Finally, the iterative algorithm is split into two physically separate
        // loops - the first is optimized for cases when the cons tree contains only
        // sequential one-byte strings. The second handles all other cases
        // generically.
        //
        // Note this implementation is highly tuned. Please don't change anything
        // without watching benchmark scores.

        let mut rdst = dst.offset(length as isize); // Reverse cursor.
        rt::local!(stack, SmallVector_Tagged_String__32);
        SmallVector_Tagged_String__32::base_ctor_T_T_d881b::<{ base_kInlineSize_ac348 }>(
            stack,
            initializer_list::<internal_Tagged_c3d49<Self, Tagged_HeapObject>> {
                __begin_: &[ConsString::first(src.op_arrow())]
                    as *const [internal_Tagged_c3d49<Self, Tagged_HeapObject>; 1]
                    as *const internal_Tagged_c3d49<Self, Tagged_HeapObject>,
                __size_: 1,
            },
            rt::zeroed!(allocator<internal_Tagged_c3d49<Self, Tagged_HeapObject>>),
        );
        let _stack = rt::guard(stack);
        let mut top = ConsString::second(src.op_arrow());
        let mut ropt = WriteToFlat_RepeatOptimizer::<u8>::new();
        let _ropt = rt::guard(&raw mut ropt);
        WriteToFlat2Impl_0_u8(&raw mut rdst, &raw mut top, stack, &raw mut ropt, aguard, no_gc);
        WriteToFlat2Impl_1_u8(&raw mut rdst, &raw mut top, stack, &raw mut ropt, aguard, no_gc);
    }

    pub unsafe fn WriteToFlat2_u16(
        dst: *mut u16,
        src: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
        src_index: u32,
        length: u32,
        aguard: *const SharedStringAccessGuardIfNeeded,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        // Limitations of the current implementation, which only supports flattening
        // the entire string.
        // See also: https://crbug.com/415407113.
        // The most common form of cons strings are degenerate unbalanced left-heavy
        // binary trees (i.e. where `second` is a flat string and `first` another
        // cons string). This form is created when building a string by appending
        // repeatedly: `str = "a" + "b" + ... + "z";
        //
        // To optimize for this, we flatten in reverse-DFS order, i.e. right-to-left.
        // This way, the stack never grows beyond size 1. Additionally, we elide the
        // stack push for the element that will immediately be processed next.
        // Finally, the iterative algorithm is split into two physically separate
        // loops - the first is optimized for cases when the cons tree contains only
        // sequential one-byte strings. The second handles all other cases
        // generically.
        //
        // Note this implementation is highly tuned. Please don't change anything
        // without watching benchmark scores.

        let mut rdst = dst.offset(length as isize); // Reverse cursor.
        rt::local!(stack, SmallVector_Tagged_String__32);
        SmallVector_Tagged_String__32::base_ctor_T_T_d881b::<{ base_kInlineSize_ac348 }>(
            stack,
            initializer_list::<internal_Tagged_c3d49<Self, Tagged_HeapObject>> {
                __begin_: &[ConsString::first(src.op_arrow())]
                    as *const [internal_Tagged_c3d49<Self, Tagged_HeapObject>; 1]
                    as *const internal_Tagged_c3d49<Self, Tagged_HeapObject>,
                __size_: 1,
            },
            rt::zeroed!(allocator<internal_Tagged_c3d49<Self, Tagged_HeapObject>>),
        );
        let _stack = rt::guard(stack);
        let mut top = ConsString::second(src.op_arrow());
        let mut ropt = WriteToFlat_RepeatOptimizer::<u16>::new();
        let _ropt = rt::guard(&raw mut ropt);
        WriteToFlat2Impl_0_u16(&raw mut rdst, &raw mut top, stack, &raw mut ropt, aguard, no_gc);
        WriteToFlat2Impl_1_u16(&raw mut rdst, &raw mut top, stack, &raw mut ropt, aguard, no_gc);
    }

    pub unsafe fn WriteUtf8(
        isolate: *mut Isolate,
        mut string: DirectHandle<Self>,
        buffer: *mut i8,
        capacity: usize,
        flags: Flags<i32, i32>,
        processed_characters_return: *mut usize,
    ) -> usize {
        string = Self::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut content = rt::room!(String__FlatContent);
        Self::GetFlatContent(
            &raw mut content,
            string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        let encoding_result: Utf8_EncodingResult = if String__FlatContent::IsOneByte(&raw const content) {
            Utf8::Encode_u8(
                String__FlatContent::ToOneByteVector(&raw const content),
                buffer,
                capacity,
                base_op_and_T_T_10d27(flags, string__utf8_encoding_flag::kNullTerminate).to_i32() != 0,
                base_op_and_T_T_10d27(flags, string__utf8_encoding_flag::kReplaceInvalid).to_i32() != 0,
            )
        } else {
            Utf8::Encode_u16(
                String__FlatContent::ToUC16Vector(&raw const content),
                buffer,
                capacity,
                base_op_and_T_T_10d27(flags, string__utf8_encoding_flag::kNullTerminate).to_i32() != 0,
                base_op_and_T_T_10d27(flags, string__utf8_encoding_flag::kReplaceInvalid).to_i32() != 0,
            )
        };
        if !processed_characters_return.is_null() {
            *processed_characters_return = encoding_result.characters_processed;
        }
        encoding_result.bytes_written
    }

    /// LINT.IfChange(StringDoesNotContainEscapeCharacters)
    /// static
    pub unsafe fn DoesNotContainEscapeCharacters(string: internal_Tagged_c3d49<Self, Tagged_HeapObject>) -> bool {
        // This method is not optimized. It is only meant to be used in verification
        // code.
        let mut requires_escape = false;
        rt::local!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, string, 0);
        let _stream = rt::guard(stream);
        while StringCharacterStream::HasMore(stream) && !requires_escape {
            let c = StringCharacterStream::GetNext(stream);
            requires_escape = c < 0x20 || c == 0x22 || c == 0x5c || (c >= 0xD800 && c <= 0xDFFF);
        }
        !requires_escape
    }
}

// LINT.ThenChange(/src/json/json-stringifier.cc:StringDoesNotContainEscapeCharacters)

pub unsafe fn CalculateLineEndsImpl_u8(
    line_ends: *mut SmallVector_i32_32,
    src: base_Vector_d161b<u8>,
    include_ending_line: bool,
) {
    let src_len = src.length();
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
        let data = src.begin();
        let tag = rt::room!(Simd<u8, 16>);
        let stride: usize = 16;
        let v_lf = Set_Simd_u8_16_0(tag, 0x0A);
        let v_cr = Set_Simd_u8_16_0(tag, 0x0D);
        let mut i: i32 = 0;
        // Ensure every SIMD load is in-bounds AND that the scalar fallback can
        // always peek one character ahead for \r\n detection.
        let simd_end = src_len.wrapping_sub(1).wrapping_sub(stride as i32);
        while i <= simd_end {
            let chunk = LoadU::<u8, 16>(tag, data.offset(i as isize));
            let is_line_end = Or_1978::<u8, 16>(Eq_Vec128_u8_16(chunk, v_lf), Eq_Vec128_u8_16(chunk, v_cr));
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
    src: base_Vector_d161b<u16>,
    include_ending_line: bool,
) {
    let src_len = src.length();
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
        mut src: DirectHandle<Self>,
        include_ending_line: bool,
    ) {
        src = Self::Flatten_String__DirectHandle(isolate, src, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        Self::CalculateLineEndsVector(ret, src.internal_op_deref_const_6bcd5(), include_ending_line, &raw const no_gc);
    }

    pub unsafe fn CalculateLineEndsVector_LocalIsolate(
        ret: *mut SmallVector_i32_32,
        isolate: *mut LocalIsolate,
        mut src: DirectHandle<Self>,
        include_ending_line: bool,
    ) {
        src = Self::Flatten_String__DirectHandle_LocalIsolate_ptr(isolate, src, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        Self::CalculateLineEndsVector(ret, src.internal_op_deref_const_6bcd5(), include_ending_line, &raw const no_gc);
    }

    /// Like the above, but guaranteed to not allocate on the V8 heap. Instead of
    /// flattening a non-flat string, its contents are copied into a temporary
    /// off-heap buffer.
    pub unsafe fn CalculateLineEndsVector(
        ret: *mut SmallVector_i32_32,
        src: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        include_ending_line: bool,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        let length = Self::length(src.op_arrow());
        // Rough estimate of line count based on a roughly estimated average
        // length of packed code. Most scripts have < 32 lines.
        let line_count_estimate = (length >> 6).wrapping_add(16) as i32;
        SmallVector_i32_32::ctor::<{ base_kInlineSize_ac348 }>(ret);
        let _line_ends = rt::guard(ret);
        SmallVector_i32_32::base_reserve_usize_1a041(ret, line_count_estimate as usize);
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
            let mut buffer = rt::room!(UniqueArray<u8, *mut u8>);
            UniqueArray::<u8, *mut u8>::base_NewForOverwrite_usize_e4919(&raw mut buffer, length as usize);
            let _buffer = rt::guard(&raw mut buffer);
            Self::WriteToFlat_u8(src, UniqueArray::<u8, *mut u8>::begin(&raw const buffer), 0, length);
            CalculateLineEndsImpl_u8(
                ret,
                base_Vector_d161b::<u8>::new_T_usize(
                    UniqueArray::<u8, *mut u8>::begin(&raw const buffer),
                    length as usize,
                ),
                include_ending_line,
            );
        } else {
            let mut buffer = rt::room!(UniqueArray<u16, *mut u16>);
            UniqueArray::<u16, *mut u16>::base_NewForOverwrite_usize_e4919(&raw mut buffer, length as usize);
            let _buffer_2 = rt::guard(&raw mut buffer);
            Self::WriteToFlat_u16(src, UniqueArray::<u16, *mut u16>::begin(&raw const buffer), 0, length);
            CalculateLineEndsImpl_u16(
                ret,
                base_Vector_d161b::<u16>::new_T_usize(
                    UniqueArray::<u16, *mut u16>::begin(&raw const buffer),
                    length as usize,
                ),
                include_ending_line,
            );
        }
        core::mem::forget(_line_ends);
    }

    pub unsafe fn CalculateLineEnds_Isolate(
        isolate: *mut Isolate,
        src: DirectHandle<Self>,
        include_ending_line: bool,
    ) -> Handle<FixedArray> {
        rt::local!(line_ends, SmallVector_i32_32);
        Self::CalculateLineEndsVector_Isolate(line_ends, isolate, src, include_ending_line);
        let _line_ends = rt::guard(line_ends);
        let line_count = SmallVector_i32_32::size(line_ends) as i32;
        let array = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            line_count as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        );
        let raw_array = array.internal_op_deref_const_a21ff();
        for i in 0..line_count {
            TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                raw_array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Smi::FromInt(*SmallVector_i32_32::op_index(line_ends, i as usize)),
            );
        }
        array
    }

    pub unsafe fn CalculateLineEnds_LocalIsolate(
        isolate: *mut LocalIsolate,
        src: DirectHandle<Self>,
        include_ending_line: bool,
    ) -> Handle<FixedArray> {
        rt::local!(line_ends, SmallVector_i32_32);
        Self::CalculateLineEndsVector_LocalIsolate(line_ends, isolate, src, include_ending_line);
        let _line_ends = rt::guard(line_ends);
        let line_count = SmallVector_i32_32::size(line_ends) as i32;
        let array = FactoryBase::<LocalFactory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_c317a(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            line_count as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        );
        let raw_array = array.internal_op_deref_const_a21ff();
        for i in 0..line_count {
            TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                raw_array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Smi::FromInt(*SmallVector_i32_32::op_index(line_ends, i as usize)),
            );
        }
        array
    }

    pub unsafe fn SlowEquals(this: *const Self, other: internal_Tagged_c3d49<Self, Tagged_HeapObject>) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::SlowEquals_SharedStringAccessGuardIfNeeded_ref(this, other, t_1.live())
    }

    pub unsafe fn SlowEquals_SharedStringAccessGuardIfNeeded_ref(
        this: *const Self,
        mut other: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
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
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
                    &raw mut other,
                    ThinString::actual(
                        internal_Cast_T_SourceLocation_520_d1ea1::<Self, ThinString>(
                            other,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ),
                );
            }
            if Is_ThinString(&raw const (*this).base.base.base) {
                return Self::Equals(
                    ThinString::actual(Cast_569::<Self, ThinString>(this, SourceLocation::CurrentIfDebug()).op_arrow())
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

    pub unsafe fn SlowEqualsNonThinSameLength(
        this: *const Self,
        len: u32,
        other: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
    ) -> bool {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::SlowEqualsNonThinSameLength_SharedStringAccessGuardIfNeeded_ref(this, len, other, t_1.live())
    }

    pub unsafe fn SlowEqualsNonThinSameLength_SharedStringAccessGuardIfNeeded_ref(
        this: *const Self,
        len: u32,
        other: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        // We know the strings are both non-empty. Compare the first chars
        // before we try to flatten the strings.
        if Self::Get_SharedStringAccessGuardIfNeeded_ref(this, 0, access_guard)
            != Self::Get_SharedStringAccessGuardIfNeeded_ref(other.op_arrow(), 0, access_guard)
        {
            return false;
        }
        if Is_SeqOneByteString(&raw const (*this).base.base.base) && Is_SeqOneByteString_String_(other) {
            let str1 = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                Cast_569::<Self, SeqOneByteString>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
                no_gc,
                access_guard,
            ) as *const u8;
            let str2 = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                internal_Cast_T_SourceLocation_520_d1ea1::<Self, SeqOneByteString>(
                    other,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                no_gc,
                access_guard,
            ) as *const u8;
            return CompareCharsEqual_u8_u8(str1, str2, len as usize);
        }
        rt::local!(comparator, StringComparator);
        StringComparator::ctor(comparator);
        StringComparator::Equals(
            comparator,
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            other,
            access_guard,
        )
    }

    pub unsafe fn SlowEquals_Isolate_ptr(
        isolate: *mut Isolate,
        mut one: DirectHandle<Self>,
        mut two: DirectHandle<Self>,
    ) -> bool {
        // Fast check: negative check with lengths.
        let one_length = Self::length(one.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if one_length != Self::length(two.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        if one_length == 0 {
            return true;
        }
        // Fast check: if at least one ThinString is involved, dereference it/them
        // and restart.
        if IsThinString_Tagged_HeapObject(one.internal_op_deref_const_6bcd5().base)
            || IsThinString_Tagged_HeapObject(two.internal_op_deref_const_6bcd5().base)
        {
            if IsThinString_Tagged_HeapObject(one.internal_op_deref_const_6bcd5().base) {
                one = DirectHandle::<Self>::new_T_669::<InternalizedString>(
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                        ThinString::actual(
                            internal_Cast_T_SourceLocation_520_d1ea1::<Self, ThinString>(
                                one.internal_op_deref_const_6bcd5(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        ),
                        isolate,
                    ),
                );
            }
            if IsThinString_Tagged_HeapObject(two.internal_op_deref_const_6bcd5().base) {
                two = DirectHandle::<Self>::new_T_669::<InternalizedString>(
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                        ThinString::actual(
                            internal_Cast_T_SourceLocation_520_d1ea1::<Self, ThinString>(
                                two.internal_op_deref_const_6bcd5(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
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
        if Name::TryGetHash(one.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name, &raw mut one_hash)
            && Name::TryGetHash(
                two.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name,
                &raw mut two_hash,
            )
        {
            if one_hash != two_hash {
                return false;
            }
        }
        one = Self::Flatten_String__DirectHandle(isolate, one, allocation_type::kYoung);
        two = Self::Flatten_String__DirectHandle(isolate, two, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut flat1 = rt::room!(String__FlatContent);
        Self::GetFlatContent(
            &raw mut flat1,
            one.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        let mut flat2 = rt::room!(String__FlatContent);
        Self::GetFlatContent(
            &raw mut flat2,
            two.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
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

    /// String relational comparison, implemented according to ES6 section 7.2.11
    /// Abstract Relational Comparison (step 5): The comparison of Strings uses a
    /// simple lexicographic ordering on sequences of code unit values. There is no
    /// attempt to use the more complex, semantically oriented definitions of
    /// character or string equality and collating order defined in the Unicode
    /// specification. Therefore String values that are canonically equal according
    /// to the Unicode standard could test as unequal. In effect this algorithm
    /// assumes that both Strings are already in normalized form. Also, note that
    /// for strings containing supplementary characters, lexicographic ordering on
    /// sequences of UTF-16 code unit values differs from that on sequences of code
    /// point values.
    pub unsafe fn Compare(
        isolate: *mut Isolate,
        mut x: DirectHandle<Self>,
        mut y: DirectHandle<Self>,
    ) -> ComparisonResult {
        // A few fast case tests before we flatten.
        if x.is_identical_to_711::<Self>(y) {
            return comparison_result::kEqual;
        } else if Self::length(y.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
            return if Self::length(x.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
                comparison_result::kEqual
            } else {
                comparison_result::kGreaterThan
            };
        } else if Self::length(x.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
            return comparison_result::kLessThan;
        }
        let d = (Self::Get(x.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0) as i32).wrapping_sub(Self::Get(
            y.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            0,
        )
            as i32);
        if d < 0 {
            return comparison_result::kLessThan;
        } else if d > 0 {
            return comparison_result::kGreaterThan;
        }
        // Slow case.
        x = Self::Flatten_String__DirectHandle(isolate, x, allocation_type::kYoung);
        y = Self::Flatten_String__DirectHandle(isolate, y, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut result = comparison_result::kEqual;
        let mut prefix_length = Self::length(x.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if Self::length(y.op_arrow().internal_op_arrow_const_e867b().op_arrow()) < prefix_length {
            prefix_length = Self::length(y.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            result = comparison_result::kGreaterThan;
        } else if Self::length(y.op_arrow().internal_op_arrow_const_e867b().op_arrow()) > prefix_length {
            result = comparison_result::kLessThan;
        }
        let mut x_content = rt::room!(String__FlatContent);
        Self::GetFlatContent(
            &raw mut x_content,
            x.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        let mut y_content = rt::room!(String__FlatContent);
        Self::GetFlatContent(
            &raw mut y_content,
            y.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        let r: i32 = if String__FlatContent::IsOneByte(&raw const x_content) {
            let x_chars = String__FlatContent::ToOneByteVector(&raw const x_content);
            if String__FlatContent::IsOneByte(&raw const y_content) {
                let y_chars = String__FlatContent::ToOneByteVector(&raw const y_content);
                CompareChars_u8_u8(x_chars.begin(), y_chars.begin(), prefix_length as usize)
            } else {
                let y_chars = String__FlatContent::ToUC16Vector(&raw const y_content);
                CompareChars_u8_u16(x_chars.begin(), y_chars.begin(), prefix_length as usize)
            }
        } else {
            let x_chars = String__FlatContent::ToUC16Vector(&raw const x_content);
            if String__FlatContent::IsOneByte(&raw const y_content) {
                let y_chars = String__FlatContent::ToOneByteVector(&raw const y_content);
                CompareChars_u16_u8(x_chars.begin(), y_chars.begin(), prefix_length as usize)
            } else {
                let y_chars = String__FlatContent::ToUC16Vector(&raw const y_content);
                CompareChars_u16_u16(x_chars.begin(), y_chars.begin(), prefix_length as usize)
            }
        };
        if r < 0 {
            result = comparison_result::kLessThan;
        } else if r > 0 {
            result = comparison_result::kGreaterThan;
        }
        result
    }
}

pub unsafe fn ToValidIndex(str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>, number: Tagged_Object) -> u32 {
    let index = PositiveNumberToUint32(number);
    let length = String_::length(str_.op_arrow());
    if index > length {
        return length;
    }
    index
}

impl String_ {
    /// Perform ES6 21.1.3.8, including checking arguments.
    pub unsafe fn IndexOf_DirectHandle_Object(
        isolate: *mut Isolate,
        receiver: DirectHandle<Object>,
        search: DirectHandle<Object>,
        mut position: DirectHandle<Object>,
    ) -> Tagged_Object {
        if IsNullOrUndefined(receiver.internal_op_deref_const_1a7e3()) {
            let isolate_2 = isolate;
            return Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<Self>(
                        Isolate::factory(isolate_2),
                        message_template::kCalledOnNullOrUndefined,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"String.prototype.indexOf".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let mut receiver_string = DirectHandle::<Self>::new();
        let isolate_3 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, receiver)
            .internal_To_T_const_289_0bbc7(&raw mut receiver_string)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        let mut search_string = DirectHandle::<Self>::new();
        let isolate_4 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, search).internal_To_T_const_289_0bbc7(&raw mut search_string)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        let isolate_5 = isolate;
        if !Object::ToInteger_Object_DirectHandle(isolate, position)
            .internal_To_T_const_289_76f8d::<Object>(&raw mut position)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
            );
        }
        let index =
            ToValidIndex(receiver_string.internal_op_deref_const_6bcd5(), position.internal_op_deref_const_1a7e3());
        Tagged_Object::new_TaggedImpl_1_usize(
            Smi::FromInt(Self::IndexOf(isolate, receiver_string, search_string, index)).base,
        )
    }
}

pub unsafe fn SearchString_const_u8(
    isolate: *mut Isolate,
    receiver_content: *mut String__FlatContent,
    pat_vector: base_Vector_d161b<u8>,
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
    pat_vector: base_Vector_d161b<u16>,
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
    /// Perform string match of pattern on subject, starting at start index.
    /// Caller must ensure that 0 <= start_index <= sub->length(), as this does not
    /// check any arguments.
    pub unsafe fn IndexOf(
        isolate: *mut Isolate,
        mut receiver: DirectHandle<Self>,
        mut search: DirectHandle<Self>,
        start_index: u32,
    ) -> i32 {
        let search_length = Self::length(search.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if search_length == 0 {
            return start_index as i32;
        }
        let receiver_length = Self::length(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if start_index.wrapping_add(search_length) > receiver_length {
            return -1;
        }
        receiver = Self::Flatten_String__DirectHandle(isolate, receiver, allocation_type::kYoung);
        search = Self::Flatten_String__DirectHandle(isolate, search, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new(); // ensure vectors stay valid
        // Extract flattened substrings of cons strings before getting encoding.
        let mut receiver_content = rt::room!(String__FlatContent);
        Self::GetFlatContent(
            &raw mut receiver_content,
            receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        let mut search_content = rt::room!(String__FlatContent);
        Self::GetFlatContent(
            &raw mut search_content,
            search.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        // dispatch on type of strings
        if String__FlatContent::IsOneByte(&raw const search_content) {
            let pat_vector = String__FlatContent::ToOneByteVector(&raw const search_content);
            return SearchString_const_u8(isolate, &mut { receiver_content }, pat_vector, start_index as i32);
        }
        let pat_vector = String__FlatContent::ToUC16Vector(&raw const search_content);
        SearchString_const_u16(isolate, &mut { receiver_content }, pat_vector, start_index as i32)
    }

    /// https://tc39.es/ecma262/#sec-getsubstitution
    /// GetSubstitution(matched, str, position, captures, replacement)
    /// Expand the $-expressions in the string and return a new string with
    /// the result.
    /// A {start_index} can be passed to specify where to start scanning the
    /// replacement string.
    pub unsafe fn GetSubstitution(
        isolate: *mut Isolate,
        match_: *mut String__Match,
        mut replacement: DirectHandle<Self>,
        start_index: u32,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        let replacement_length = Self::length(replacement.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
        let captures_length: i32 = ((**(match_ as *const *const String__Match_vtable)).CaptureCount)(match_);
        replacement = Self::Flatten_String__DirectHandle(isolate, replacement, allocation_type::kYoung);
        let dollar_string = DirectHandle::<Self>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                factory as *mut FactoryBase<Factory>,
                b'$' as u16,
            ),
        );
        let mut next_dollar_ix = Self::IndexOf(isolate, replacement, dollar_string, start_index);
        if next_dollar_ix < 0 {
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(replacement);
        }
        rt::local!(builder, IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(builder, isolate);
        if next_dollar_ix > 0 {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                Factory::NewSubString_String__DirectHandle(factory, replacement, 0, next_dollar_ix as u32),
            );
        }
        loop {
            let peek_ix = next_dollar_ix.wrapping_add(1);
            if peek_ix >= replacement_length {
                IncrementalStringBuilder::AppendCharacter(builder, b'$');
                return IncrementalStringBuilder::Finish(builder, kThrowOnError);
            }
            let mut continue_from_ix: i32 = -1;
            let peek = Self::Get(replacement.op_arrow().internal_op_arrow_const_e867b().op_arrow(), peek_ix as u32);
            match peek {
                // $$
                36 /* '$' */ => {
                    IncrementalStringBuilder::AppendCharacter(builder, b'$');
                    continue_from_ix = peek_ix.wrapping_add(1);
                }
                // $& - match
                38 /* '&' */ => {
                    IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, ((**(match_ as *const *const String__Match_vtable)).GetMatch)(match_));
                    continue_from_ix = peek_ix.wrapping_add(1);
                }
                // $` - prefix
                96 /* '`' */ => {
                    IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, ((**(match_ as *const *const String__Match_vtable)).GetPrefix)(match_));
                    continue_from_ix = peek_ix.wrapping_add(1);
                }
                // $' - suffix
                39 /* '\'' */ => {
                    IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, ((**(match_ as *const *const String__Match_vtable)).GetSuffix)(match_));
                    continue_from_ix = peek_ix.wrapping_add(1);
                }
                48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ => 'switch: {
                    // Valid indices are $1 .. $9, $01 .. $09 and $10 .. $99
                    let mut scaled_index = (peek as i32).wrapping_sub(b'0' as i32);
                    let mut advance: i32 = 1;
                    if peek_ix.wrapping_add(1) < replacement_length {
                        let next_peek = Self::Get(replacement.op_arrow().internal_op_arrow_const_e867b().op_arrow(), peek_ix.wrapping_add(1) as u32);
                        if next_peek >= b'0' as u16 && next_peek <= b'9' as u16 {
                            let new_scaled_index = scaled_index.wrapping_mul(10).wrapping_add((next_peek as i32).wrapping_sub(b'0' as i32));
                            if new_scaled_index < captures_length {
                                scaled_index = new_scaled_index;
                                advance = 2;
                            }
                        }
                    }
                    if scaled_index == 0 || scaled_index >= captures_length {
                        IncrementalStringBuilder::AppendCharacter(builder, b'$');
                        continue_from_ix = peek_ix;
                        break 'switch;
                    }
                    let mut capture_exists = false;
                    let mut capture = DirectHandle::<Self>::new();
                    if !((**(match_ as *const *const String__Match_vtable)).GetCapture)(match_, scaled_index, &raw mut capture_exists).internal_To_T_const_289_0bbc7(&raw mut capture) {
                        return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
                    }
                    if capture_exists {
                        IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, capture);
                    }
                    continue_from_ix = peek_ix.wrapping_add(advance);
                }
                60 /* '<' */ => 'switch: {
                    // $<name> - named capture
                    if !((**(match_ as *const *const String__Match_vtable)).HasNamedCaptures)(match_) {
                        IncrementalStringBuilder::AppendCharacter(builder, b'$');
                        continue_from_ix = peek_ix;
                        break 'switch;
                    }
                    let bracket_string = DirectHandle::<Self>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(factory as *mut FactoryBase<Factory>, b'>' as u16));
                    let closing_bracket_ix = Self::IndexOf(isolate, replacement, bracket_string, peek_ix.wrapping_add(1) as u32);
                    if closing_bracket_ix == -1 {
                        // No closing bracket was found, treat '$<' as a string literal.
                        IncrementalStringBuilder::AppendCharacter(builder, b'$');
                        continue_from_ix = peek_ix;
                        break 'switch;
                    }
                    let capture_name = Factory::NewSubString_String__DirectHandle(factory, replacement, peek_ix.wrapping_add(1) as u32, closing_bracket_ix as u32);
                    let mut capture = DirectHandle::<Self>::new();
                    let mut capture_state: String__Match_CaptureState = 0;
                    if !((**(match_ as *const *const String__Match_vtable)).GetNamedCapture)(match_, rt::same_bytes(capture_name), &raw mut capture_state).internal_To_T_const_289_0bbc7(&raw mut capture) {
                        return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
                    }
                    if capture_state == String__Match::MATCHED {
                        IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, capture);
                    }
                    continue_from_ix = closing_bracket_ix.wrapping_add(1);
                }
                _ => {
                    IncrementalStringBuilder::AppendCharacter(builder, b'$');
                    continue_from_ix = peek_ix;
                }
            }
            // Go the next $ in the replacement.
            // TODO(jgruber): Single-char lookups could be much more efficient.
            next_dollar_ix = Self::IndexOf(isolate, replacement, dollar_string, continue_from_ix as u32);
            // Return if there are no more $ characters in the replacement. If we
            // haven't reached the end, we need to append the suffix.
            if next_dollar_ix < 0 {
                if continue_from_ix < replacement_length {
                    IncrementalStringBuilder::AppendString_DirectHandle_String_(
                        builder,
                        Factory::NewSubString_String__DirectHandle(
                            factory,
                            replacement,
                            continue_from_ix as u32,
                            replacement_length as u32,
                        ),
                    );
                }
                return IncrementalStringBuilder::Finish(builder, kThrowOnError);
            }
            // Append substring between the previous and the next $ character.
            if next_dollar_ix > continue_from_ix {
                IncrementalStringBuilder::AppendString_DirectHandle_String_(
                    builder,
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

pub unsafe fn StringMatchBackwards_u8_u8(
    subject: base_Vector_d161b<u8>,
    pattern: base_Vector_d161b<u8>,
    idx: i32,
) -> i32 {
    let pattern_length = pattern.length();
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

pub unsafe fn StringMatchBackwards_u8_u16(
    subject: base_Vector_d161b<u8>,
    pattern: base_Vector_d161b<u16>,
    idx: i32,
) -> i32 {
    let pattern_length = pattern.length();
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

pub unsafe fn StringMatchBackwards_u16_u8(
    subject: base_Vector_d161b<u16>,
    pattern: base_Vector_d161b<u8>,
    idx: i32,
) -> i32 {
    let pattern_length = pattern.length();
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

pub unsafe fn StringMatchBackwards_u16_u16(
    subject: base_Vector_d161b<u16>,
    pattern: base_Vector_d161b<u16>,
    idx: i32,
) -> i32 {
    let pattern_length = pattern.length();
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
        receiver: DirectHandle<Object>,
        search: DirectHandle<Object>,
        mut position: DirectHandle<Object>,
    ) -> Tagged_Object {
        if IsNullOrUndefined(receiver.internal_op_deref_const_1a7e3()) {
            let isolate_2 = isolate;
            return Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<Self>(
                        Isolate::factory(isolate_2),
                        message_template::kCalledOnNullOrUndefined,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"String.prototype.lastIndexOf".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let mut receiver_string = DirectHandle::<Self>::new();
        let isolate_3 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, receiver)
            .internal_To_T_const_289_0bbc7(&raw mut receiver_string)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        let mut search_string = DirectHandle::<Self>::new();
        let isolate_4 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, search).internal_To_T_const_289_0bbc7(&raw mut search_string)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        let isolate_5 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, position)
            .internal_To_T_const_289_76f8d::<Object>(&raw mut position)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
            );
        }
        let mut start_index: u32 = if IsNaN(position.internal_op_deref_const_1a7e3()) {
            Self::length(receiver_string.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        } else {
            let isolate_6 = isolate;
            if !Object::ToInteger_Object_DirectHandle(isolate, position)
                .internal_To_T_const_289_76f8d::<Object>(&raw mut position)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
                );
            }
            ToValidIndex(receiver_string.internal_op_deref_const_6bcd5(), position.internal_op_deref_const_1a7e3())
        };
        let pattern_length = Self::length(search_string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let receiver_length = Self::length(receiver_string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if start_index.wrapping_add(pattern_length) > receiver_length {
            start_index = receiver_length.wrapping_sub(pattern_length);
        }
        if pattern_length == 0 {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(start_index as i32).base);
        }
        receiver_string = Self::Flatten_String__DirectHandle(isolate, receiver_string, allocation_type::kYoung);
        search_string = Self::Flatten_String__DirectHandle(isolate, search_string, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new(); // ensure vectors stay valid
        let mut receiver_content = rt::room!(String__FlatContent);
        Self::GetFlatContent(
            &raw mut receiver_content,
            receiver_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        let mut search_content = rt::room!(String__FlatContent);
        Self::GetFlatContent(
            &raw mut search_content,
            search_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        let last_index: i32 = if String__FlatContent::IsOneByte(&raw const search_content) {
            let pat_vector = String__FlatContent::ToOneByteVector(&raw const search_content);
            if String__FlatContent::IsOneByte(&raw const receiver_content) {
                StringMatchBackwards_u8_u8(
                    String__FlatContent::ToOneByteVector(&raw const receiver_content),
                    pat_vector,
                    start_index as i32,
                )
            } else {
                StringMatchBackwards_u16_u8(
                    String__FlatContent::ToUC16Vector(&raw const receiver_content),
                    pat_vector,
                    start_index as i32,
                )
            }
        } else {
            let pat_vector = String__FlatContent::ToUC16Vector(&raw const search_content);
            if String__FlatContent::IsOneByte(&raw const receiver_content) {
                StringMatchBackwards_u8_u16(
                    String__FlatContent::ToOneByteVector(&raw const receiver_content),
                    pat_vector,
                    start_index as i32,
                )
            } else {
                StringMatchBackwards_u16_u16(
                    String__FlatContent::ToUC16Vector(&raw const receiver_content),
                    pat_vector,
                    start_index as i32,
                )
            }
        };
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(last_index).base)
    }

    pub unsafe fn HasOneBytePrefix(this: *mut Self, str_: basic_string_view<i8, char_traits_i8>) -> bool {
        Self::IsEqualTo::<1>(this, str_)
    }
}

pub unsafe fn IsIdentifierVector_const_u8(vec: base_Vector_d161b<u8>) -> bool {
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

pub unsafe fn IsIdentifierVector_const_u16(vec: base_Vector_d161b<u16>) -> bool {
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
    /// Returns true if the |str| is a valid ECMAScript identifier.
    pub unsafe fn IsIdentifier(isolate: *mut Isolate, mut str_: DirectHandle<Self>) -> bool {
        str_ = Self::Flatten_String__DirectHandle(isolate, str_, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut flat = rt::room!(String__FlatContent);
        Self::GetFlatContent(
            &raw mut flat,
            str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        if String__FlatContent::IsOneByte(&raw const flat) {
            IsIdentifierVector_const_u8(String__FlatContent::ToOneByteVector(&raw const flat))
        } else {
            IsIdentifierVector_const_u16(String__FlatContent::ToUC16Vector(&raw const flat))
        }
    }
}

pub unsafe fn HashString_u8(
    string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    start: usize,
    length: u32,
    seed: HashSeed,
    access_guard: *const SharedStringAccessGuardIfNeeded,
    out_one_byte_content: *mut __Cr_optional_15d95<bool>,
) -> u32 {
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    if length > String_::kMaxHashCalcLength {
        return StringHasher::GetTrivialHash(length);
    }
    let mut buffer = unique_ptr_u8_array::__Cr_new_435_2f58f();
    let _buffer = rt::guard(&raw mut buffer);
    let chars: *const u8 = if crate::src::objects::heap_object::IsConsString(string.base) {
        unique_ptr_u8_array::__Cr_reset_T_558_78df3(
            &raw mut buffer,
            rt::operator_new(rt::array_size::<u8>(length as usize, 0)) as *mut u8,
        );
        String_::WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(string, buffer.get(), 0, length, access_guard);
        buffer.get()
    } else {
        String_::GetDirectStringChars_u8(string.op_arrow(), &raw const no_gc, access_guard).add(start)
    };
    StringHasher::HashSequentialString_u8(chars, length, seed, out_one_byte_content)
}

pub unsafe fn HashString_u16(
    string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    start: usize,
    length: u32,
    seed: HashSeed,
    access_guard: *const SharedStringAccessGuardIfNeeded,
    out_one_byte_content: *mut __Cr_optional_15d95<bool>,
) -> u32 {
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    if length > String_::kMaxHashCalcLength {
        return StringHasher::GetTrivialHash(length);
    }
    let mut buffer = unique_ptr_u16_array::__Cr_new_435_2f58f();
    let _buffer = rt::guard(&raw mut buffer);
    let chars: *const u16 = if crate::src::objects::heap_object::IsConsString(string.base) {
        unique_ptr_u16_array::__Cr_reset_T_558_78df3(
            &raw mut buffer,
            rt::operator_new(rt::array_size::<u16>(length as usize, 0)) as *mut u16,
        );
        String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(string, buffer.get(), 0, length, access_guard);
        buffer.get()
    } else {
        String_::GetDirectStringChars_u16(string.op_arrow(), &raw const no_gc, access_guard).add(start)
    };
    StringHasher::HashSequentialString_u16(chars, length, seed, out_one_byte_content)
}

impl String_ {
    pub unsafe fn ComputeAndSetRawHash(this: *mut Self) -> u32 {
        Self::ComputeAndSetRawHash_optional_bool_ptr(
            this,
            /* out_one_byte_content= */ std::ptr::null_mut::<__Cr_optional_15d95<bool>>(),
        )
    }

    pub unsafe fn ComputeAndSetRawHash_optional_bool_ptr(
        this: *mut Self,
        out_one_byte_content: *mut __Cr_optional_15d95<bool>,
    ) -> u32 {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::NotNeeded(t_1.p());
        Self::ComputeAndSetRawHash_SharedStringAccessGuardIfNeeded_ref(this, t_1.live(), out_one_byte_content)
    }
}

impl Name {
    /// Sets the hash field only if it is empty. Otherwise does nothing.
    /// This looks like the kind of function we'd put into header files, but it's
    /// only used right below, so putting it here keeps headers leaner and still
    /// allows the compiler to inline it.
    pub unsafe fn set_raw_hash_field_if_empty(this: *mut Self, hash: u32) {
        let mut field_value = Name_Hash::new(Self::kEmptyHashField as u32);
        __atomic_base_Hash_0::compare_exchange_strong(
            &raw mut (*this).raw_hash_field_.base,
            &raw mut field_value,
            Name_Hash::new(hash),
            memory_order_seq_cst,
        );
        // CAS can only fail if the string is shared or we use the forwarding table
        // for all strings and the hash was already set (by another thread) or it is
        // a forwarding index (that overwrites the previous hash).
        // In all cases we don't want overwrite the old value, so we don't handle the
        // failure case.
    }
}

impl String_ {
    pub unsafe fn ComputeAndSetRawHash_SharedStringAccessGuardIfNeeded_ref(
        this: *mut Self,
        access_guard: *const SharedStringAccessGuardIfNeeded,
        out_one_byte_content: *mut __Cr_optional_15d95<bool>,
    ) -> u32 {
        // Should only be called if hash code has not yet been computed.
        //
        // If in-place internalizable strings are shared, there may be calls to
        // ComputeAndSetRawHash in parallel. Since only flat strings are in-place
        // internalizable and their contents do not change, the result hash is the
        // same. The raw hash field is stored with relaxed ordering.
        // Store the hash code in the object.
        let seed = HashSeed::new_ReadOnlyRoots(
            ReadOnlyHeap::EarlyGetReadOnlyRoots(Tagged_HeapObject::new_HeapObject_ptr(
                &raw const (*this).base.base.base,
            ))
            .base,
        );
        let mut start: usize = 0;
        let mut string = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this);
        let mut shape = StringShape::new_Tagged_String_(string);
        if shape.IsSliced() {
            let sliced = internal_Cast_T_SourceLocation_520_d1ea1::<Self, SlicedString>(
                string,
                SourceLocation::CurrentIfDebug(),
            );
            start = SlicedString::offset(sliced.op_arrow()) as usize;
            string = SlicedString::parent(sliced.op_arrow());
            shape = StringShape::new_Tagged_String_(string);
        }
        if shape.IsCons() && Self::IsFlat(string.op_arrow()) {
            string = ConsString::first(
                internal_Cast_T_SourceLocation_520_d1ea1::<Self, ConsString>(string, SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            );
            shape = StringShape::new_Tagged_String_(string);
        }
        if shape.IsThin() {
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
                &raw mut string,
                ThinString::actual(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Self, ThinString>(
                        string,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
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
        // Check the hash code is there (or a forwarding index if the string was
        // internalized/externalized in parallel).
        // Ensure that the hash value of 0 is never computed.
        raw_hash_field
    }

    pub unsafe fn SlowAsArrayIndex(this: *mut Self, index: *mut u32) -> bool {
        let length = Self::length(this);
        if length <= Name::kMaxCachedArrayIndexLength as u32 {
            let field = Name::EnsureRawHash(this as *mut Name); // Force computation of hash code.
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
        rt::local!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), 0);
        let _stream = rt::guard(stream);
        StringToIndex_StringCharacterStream_u32_0(stream, index)
    }

    pub unsafe fn SlowAsIntegerIndex(this: *mut Self, index: *mut usize) -> bool {
        let length = Self::length(this);
        if length <= Name::kMaxCachedArrayIndexLength as u32 {
            let field = Name::EnsureRawHash(this as *mut Name); // Force computation of hash code.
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
        rt::local!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this), 0);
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
    /// Truncate the string in-place if possible and return the result.
    /// In case of new_length == 0, the empty string is returned without
    /// truncating the original string.
    pub unsafe fn Truncate(isolate: *mut Isolate, string: Handle<Self>, new_length: u32) -> Handle<String_> {
        if new_length == 0 {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let old_length = String_::length(string.internal_op_arrow_const_e867b().op_arrow() as *const String_);
        if old_length <= new_length {
            return Handle::<String_>::new_T_172::<Self>(string);
        }
        let new_size: i32;
        let old_size: i32;
        if IsSeqOneByteString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base) {
            old_size = SeqOneByteString::SizeFor(old_length as i32);
            new_size = SeqOneByteString::SizeFor(new_length as i32);
        } else {
            old_size = SeqTwoByteString::SizeFor(old_length as i32);
            new_size = SeqTwoByteString::SizeFor(new_length as i32);
        }
        let heap = Isolate::heap(isolate);
        if !HeapLayout::InAnyLargeSpace(string.internal_op_deref_const_a21ff().base) {
            // Sizes are pointer size aligned, so that we can use filler objects
            // that are a multiple of pointer size.
            // No slot invalidation needed since sequential strings hold no recorded
            // slots.
            Heap::NotifyObjectSizeChange(
                heap,
                string.internal_op_deref_const_a21ff().base,
                old_size,
                new_size,
                StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false),
            );
        }
        // We are storing the new length using release store after creating a filler
        // for the left-over space to avoid races with the sweeper thread.
        String_::set_length_ReleaseStoreTag(
            string.internal_op_arrow_const_e867b().op_arrow() as *mut String_,
            new_length,
            kReleaseStore,
        );
        Self::ClearPadding(string.internal_op_arrow_const_e867b().op_arrow());
        Handle::<String_>::new_T_172::<Self>(string)
    }

    pub unsafe fn GetDataAndPaddingSizes(this: *const Self) -> SeqString_DataAndPaddingSizes {
        if Is_SeqOneByteString(&raw const (*this).base.base.base.base) {
            return SeqOneByteString::GetDataAndPaddingSizes(
                Cast_569::<Self, SeqOneByteString>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            );
        }
        SeqTwoByteString::GetDataAndPaddingSizes(
            Cast_569::<Self, SeqTwoByteString>(this, SourceLocation::CurrentIfDebug()).op_arrow(),
        )
    }
}

impl SeqOneByteString {
    pub unsafe fn GetDataAndPaddingSizes(this: *const Self) -> SeqString_DataAndPaddingSizes {
        let len = String_::length(&raw const (*this).base.base);
        let data_size = Self::DataSizeFor(len as i32);
        let padding_size = Self::SizeFor(len as i32).wrapping_sub(data_size);
        SeqString_DataAndPaddingSizes { data_size, padding_size }
    }
}

impl SeqTwoByteString {
    pub unsafe fn GetDataAndPaddingSizes(this: *const Self) -> SeqString_DataAndPaddingSizes {
        let len = String_::length(&raw const (*this).base.base);
        let data_size = Self::DataSizeFor(len as i32);
        let padding_size = Self::SizeFor(len as i32).wrapping_sub(data_size);
        SeqString_DataAndPaddingSizes { data_size, padding_size }
    }
}

impl SeqString {
    /// Zero out only the padding bytes of this string.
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
        let mut string = Cast_569::<Self, String_>(this, SourceLocation::CurrentIfDebug());
        loop {
            if StringShape::new_Tagged_String_(string).IsCons() {
                let cons_string =
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, Self>(string, SourceLocation::CurrentIfDebug());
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

    /// Prints the entire cons tree.
    pub unsafe fn PrintTree(this: *mut Self) {
        let mut s: stack_pair_Tagged_String__i32 = {
            let mut t_2 = rt::room!([pair_Tagged_String__i32; 1]);
            rt::temp!(t_1, __Cr_deque_04573<pair_Tagged_String__i32>);
            __Cr_deque_04573::<pair_Tagged_String__i32>::ctor(
                t_1.p(),
                initializer_list::<pair_Tagged_String__i32> {
                    __begin_: {
                        t_2 = [pair_Tagged_String__i32::new_ConsString_ptr_i32_0(this, 0)];
                        &raw const t_2
                    } as *const pair_Tagged_String__i32,
                    __size_: 1,
                },
            );
            stack_pair_Tagged_String__i32::new_deque_pair_Tagged_String__i32_ref(t_1.live())
        };
        let _s = rt::guard(&raw mut s);
        while !stack_pair_Tagged_String__i32::__Cr_empty_const_a3607(&raw const s) {
            let elem = *stack_pair_Tagged_String__i32::__Cr_top_f4e57::<32>(&raw mut s);
            stack_pair_Tagged_String__i32::__Cr_pop_60571::<32>(&raw mut s);
            let depth = elem.second;
            if crate::src::objects::heap_object::IsConsString(elem.first.base) {
                let cons = internal_Cast_T_SourceLocation_520_d1ea1::<String_, Self>(
                    elem.first,
                    SourceLocation::CurrentIfDebug(),
                );
                rt::printf(c"%d %p\n".as_ptr(), rt::va!(depth, cons.base.base.ptr() as *mut rt::c_void));
                stack_pair_Tagged_String__i32::__Cr_push_T_13e19::<32>(
                    &raw mut s,
                    &mut pair_Tagged_String__i32::__Cr_new_T_T_155_a811d(
                        Self::second(cons.op_arrow()),
                        depth.wrapping_add(1),
                    ),
                );
                stack_pair_Tagged_String__i32::__Cr_push_T_13e19::<32>(
                    &raw mut s,
                    &mut pair_Tagged_String__i32::__Cr_new_T_T_155_a811d(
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
    /// Allocates a wrapper that doesn't own a resource yet.
    pub unsafe fn New(isolate: *mut Isolate) -> *mut Self {
        // The inline API fast paths rely on this layout.
        MakeGarbageCollected_ExternalStringResourceWrapper(CppHeap::GetAllocationHandle(Heap::cpp_heap(Isolate::heap(
            isolate,
        ))))
    }

    /// Disposes the resource, if the wrapper still owns one.
    pub unsafe fn dtor(this: *mut Self) { Self::DisposeResource(this); }

    /// Unaccounts the resource from the isolate and disposes it, if the wrapper
    /// still owns one.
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
    /// Size in bytes of the external payload.
    pub unsafe fn ExternalPayloadSize(this: *const Self) -> i32 {
        let length_multiplier: i32 =
            if String_::IsTwoByteRepresentation(&raw const (*this).base.base) { kShortSize } else { kCharSize };
        (String_::length(&raw const (*this).base.base) as i32).wrapping_mul(length_multiplier)
    }
}

impl FlatStringReader {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, str_: DirectHandle<String_>) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const FlatStringReader_VTABLE.0.0.slots as *const rt::Table;
        (*this).str_ = str_;
        (*this).length_ = String_::length(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        Self::PostGarbageCollection(this);
    }

    pub unsafe fn PostGarbageCollection(this: *mut Self) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        // This does not actually prevent the vector from being relocated later.
        let mut content = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut content,
            (*this).str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        (*this).is_one_byte_ = String__FlatContent::IsOneByte(&raw const content);
        if (*this).is_one_byte_ {
            (*this).start_ = String__FlatContent::ToOneByteVector(&raw const content).begin() as *const rt::c_void;
        } else {
            (*this).start_ = String__FlatContent::ToUC16Vector(&raw const content).begin() as *const rt::c_void;
        }
    }
}

impl ConsStringIterator {
    pub unsafe fn Initialize(
        this: *mut Self,
        cons_string: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
        offset: u32,
    ) {
        (*this).root_ = cons_string;
        (*this).consumed_ = offset;
        // Force stack blown condition to trigger restart.
        (*this).depth_ = 1;
        (*this).maximum_depth_ = Self::kStackSize.wrapping_add((*this).depth_);
    }

    pub unsafe fn Continue(this: *mut Self, offset_out: *mut u32) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        let mut blew_stack = Self::StackBlown(this);
        let mut string = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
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
            Self::Reset(this, internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new(), 0);
        }
        string
    }

    pub unsafe fn Search(this: *mut Self, offset_out: *mut u32) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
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
            let type_: i32;
            if consumed < offset.wrapping_add(length) {
                // Target offset is in the left branch.
                // Keep going if we're still in a ConString.
                type_ = Map::instance_type(HeapObject::map(string.op_arrow() as *const HeapObject).op_arrow()) as i32;
                if (type_ as u32 & kStringRepresentationMask) == kConsStringTag {
                    cons_string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
                        string,
                        SourceLocation::CurrentIfDebug(),
                    );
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
                type_ = Map::instance_type(HeapObject::map(string.op_arrow() as *const HeapObject).op_arrow()) as i32;
                if (type_ as u32 & kStringRepresentationMask) == kConsStringTag {
                    cons_string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
                        string,
                        SourceLocation::CurrentIfDebug(),
                    );
                    Self::PushRight(this, cons_string);
                    continue;
                }
                // Need this to be updated for the current string.
                length = String_::length(string.op_arrow());
                // Account for the possibility of an empty right leaf.
                // This happens only if we have asked for an offset outside the string.
                if length == 0 {
                    // Reset so future operations will return null immediately.
                    Self::Reset(this, internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new(), 0);
                    return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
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

    pub unsafe fn NextLeaf(
        this: *mut Self,
        blew_stack: *mut bool,
    ) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        loop {
            // Tree traversal complete.
            if (*this).depth_ == 0 {
                *blew_stack = false;
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
            }
            // We've lost track of higher nodes.
            if Self::StackBlown(this) {
                *blew_stack = true;
                return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
            }
            // Go right.
            let mut cons_string = *(&raw mut (*this).frames_
                as *mut internal_Tagged_c3d49<ConsString, Tagged_HeapObject>)
                .offset(Self::OffsetForDepth((*this).depth_.wrapping_sub(1)) as isize);
            let mut string = ConsString::second(cons_string.op_arrow());
            let mut type_ =
                Map::instance_type(HeapObject::map(string.op_arrow() as *const HeapObject).op_arrow()) as i32;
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
            cons_string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
                string,
                SourceLocation::CurrentIfDebug(),
            );
            Self::PushRight(this, cons_string);
            // Need to traverse all the way left.
            loop {
                // Continue left.
                string = ConsString::first(cons_string.op_arrow());
                type_ = Map::instance_type(HeapObject::map(string.op_arrow() as *const HeapObject).op_arrow()) as i32;
                if (type_ as u32 & kStringRepresentationMask) != kConsStringTag {
                    Self::AdjustMaximumDepth(this);
                    let length = String_::length(string.op_arrow());
                    if length == 0 {
                        // Skip empty left-hand sides of ConsStrings.
                        break;
                    }
                    (*this).consumed_ = (*this).consumed_.wrapping_add(length);
                    return string;
                }
                cons_string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
                    string,
                    SourceLocation::CurrentIfDebug(),
                );
                Self::PushLeft(this, cons_string);
            }
        }
    }
}

impl String_ {
    /// Returns the address of the character at an offset into this string.
    /// Requires: this->IsFlat()
    pub unsafe fn AddressOfCharacterAt(
        this: *mut Self,
        mut start_index: u32,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> *const u8 {
        let mut subject = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this);
        let mut shape = StringShape::new_Tagged_String_(subject);
        if shape.IsCons() {
            subject = ConsString::first(
                internal_Cast_T_SourceLocation_520_d1ea1::<Self, ConsString>(subject, SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            );
            shape = StringShape::new_Tagged_String_(subject);
        } else if shape.IsSliced() {
            start_index = start_index.wrapping_add(SlicedString::offset(
                internal_Cast_T_SourceLocation_520_d1ea1::<Self, SlicedString>(
                    subject,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) as u32);
            subject = SlicedString::parent(
                internal_Cast_T_SourceLocation_520_d1ea1::<Self, SlicedString>(
                    subject,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
            shape = StringShape::new_Tagged_String_(subject);
        }
        if shape.IsThin() {
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
                &raw mut subject,
                ThinString::actual(
                    internal_Cast_T_SourceLocation_520_d1ea1::<Self, ThinString>(
                        subject,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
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
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub start_index: *mut u32,
}

impl String__AddressOfCharacterAt_Lambda_2453 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: internal_Tagged_c3d49<SeqOneByteString, Tagged_HeapObject>) -> *const u8 {
        SeqOneByteString::GetChars(s.op_arrow(), *(*this).no_gc).offset(*(*this).start_index as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__AddressOfCharacterAt_Lambda_2457 {
    pub no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub start_index: *mut u32,
}

impl String__AddressOfCharacterAt_Lambda_2457 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: internal_Tagged_c3d49<SeqTwoByteString, Tagged_HeapObject>) -> *const u8 {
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
    pub unsafe fn call(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalOneByteString, Tagged_HeapObject>,
    ) -> *const u8 {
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
    pub unsafe fn call(
        this: *const Self,
        s: internal_Tagged_c3d49<ExternalTwoByteString, Tagged_HeapObject>,
    ) -> *const u8 {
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
    pub unsafe fn call(this: *const Self, s: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> *const u8 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// The characteristics of a string are stored in its map.  Retrieving these
/// few bits of information is moderately expensive, involving two memory
/// loads where the second is dependent on the first.  To improve efficiency
/// the shape of the string is given its own class so that it can be retrieved
/// once and used for several string operations.  A StringShape is small enough
/// to be passed by value and is immutable, but be aware that flattening a
/// string can potentially alter its shape.  Also be aware that a GC caused by
/// something else can alter the shape of a string due to ConsString
/// shortcutting.  Keeping these restrictions in mind has proven to be error-
/// prone and so we no longer put StringShapes in variables unless there is a
/// concrete performance benefit at that particular point in the code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringShape {
    pub map_: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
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
    pub no_gc_: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}

impl String__FlatContent {
    #[inline(always)]
    pub unsafe fn twobyte_start(&self) -> *mut *const u16 { &raw const *self as *mut *const u16 }
}

impl String__FlatContent {
    /// Returns true if the structure contains one-byte content.
    #[inline]
    pub unsafe fn IsOneByte(this: *const Self) -> bool { (*this).state_ == Self::ONE_BYTE }

    /// Returns true if the structure contains two-byte content.
    #[inline]
    pub unsafe fn IsTwoByte(this: *const Self) -> bool { (*this).state_ == Self::TWO_BYTE }

    /// Return the one byte content of the string. Only use if IsOneByte()
    /// returns true.
    #[inline]
    pub unsafe fn ToOneByteVector(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize((*this).onebyte_start, (*this).length_ as usize)
    }

    /// Return the two-byte content of the string. Only use if IsTwoByte()
    /// returns true.
    #[inline]
    pub unsafe fn ToUC16Vector(this: *const Self) -> base_Vector_d161b<u16> {
        base_Vector_d161b::<u16>::new_T_usize(*(*this).twobyte_start(), (*this).length_ as usize)
    }

    #[inline]
    pub unsafe fn Get(this: *const Self, i: u32) -> u16 {
        if (*this).state_ == Self::ONE_BYTE {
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
    pub unsafe fn new(no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>) -> Self {
        Self { onebyte_start: std::ptr::null::<u8>(), length_: 0, state_: Self::NON_FLAT, no_gc_: no_gc }
    }
}

/// Encapsulates logic related to a match and its capture groups as required
/// by GetSubstitution.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct String__Match_vtable {
    pub GetMatch: unsafe fn(*mut String__Match) -> DirectHandle<String_>,
    pub GetPrefix: unsafe fn(*mut String__Match) -> DirectHandle<String_>,
    pub GetSuffix: unsafe fn(*mut String__Match) -> DirectHandle<String_>,
    pub CaptureCount: unsafe fn(*mut String__Match) -> i32,
    pub HasNamedCaptures: unsafe fn(*mut String__Match) -> bool,
    pub GetCapture: unsafe fn(*mut String__Match, i32, *mut bool) -> MaybeDirectHandle<String_>,
    pub GetNamedCapture:
        unsafe fn(*mut String__Match, usize, *mut String__Match_CaptureState) -> MaybeDirectHandle<String_>,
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

/// A named capture can be unmatched (either not specified in the pattern,
/// or specified but unmatched in the current string), or matched.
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

/// Trimming.
pub type String__TrimMode = u32;
impl String_ {
    pub const kTrim: String__TrimMode = 0;
    pub const kTrimStart: String__TrimMode = 1;
    pub const kTrimEnd: String__TrimMode = 2;

    /// Max char codes.
    pub const kMaxOneByteCharCode: i32 = Latin1::kMaxChar as i32;

    pub const kMaxOneByteCharCodeU: u32 = Latin1::kMaxChar as u32;

    pub const kMaxUtf16CodeUnit: i32 = 0xffff;

    pub const kMaxUtf16CodeUnitU: u32 = Self::kMaxUtf16CodeUnit as u32;

    pub const kMaxCodePoint: u32 = 0x10ffff;

    /// Maximal string length.
    /// The max length is different on 32 and 64 bit platforms. Max length for
    /// 32-bit platforms is ~268.4M chars. On 64-bit platforms, max length is
    /// ~536.8M chars.
    /// See include/v8.h for the definition.
    pub const kMaxLength: u32 = crate::include::v8_primitive::String_::kMaxLength as u32;

    /// Max length for computing hash. For strings longer than this limit the
    /// string length is used as the hash value.
    pub const kMaxHashCalcLength: u32 = 16383;

    /// Limit for truncation in short printing.
    pub const kMaxShortPrintLength: u32 = 1024;
}

/// Encodes the given string as Utf8 into the provided buffer.
///
/// This operation will write at most {capacity} bytes into the output buffer
/// but may write fewer bytes. The number of bytes written is returned. If the
/// result should be null terminated, a null terminator will always be
/// written, even if not the entire string could be encoded. As such, when
/// null termination is requested, the capacity must be larger than zero.
///
/// Note: if the given string is not already flat, it will be flattened by
/// this operation to improve the performance of utf8 encoding.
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
        let limit = chars.offset(length as isize);
        if length as usize >= kUIntptrSize as usize {
            // Check unaligned chars.
            while !IsAligned_usize_i32(chars as usize, kUIntptrSize) {
                if *chars > Latin1::kMaxChar {
                    return rt::ptr_diff(chars, start) as u32;
                }
                chars = chars.add(1);
            }
            // Check aligned words.
            let non_one_byte_mask = kUintptrAllBitsSet / 0xFFFF * 0xFF00;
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

// clang-format on

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubStringRange {
    pub string_: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    pub first_: i32,
    pub length_: i32,
    pub no_gc_: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}

/// The SeqString abstract class captures sequential string values.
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
    /// Minimum length for a cons string.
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
    /// Minimum length for a sliced string.
    pub const kMinLength: u32 = 13;
}

/// Owns the resource of an ExternalString. Being a cppgc object referenced from
/// the string, it disposes the resource when the string dies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringResourceWrapper {
    /// The owned resource; null until attached and once detached or disposed.
    pub resource_: *mut String__ExternalStringResourceBase,
}

impl ExternalStringResourceWrapper {
    #[inline]
    pub unsafe fn new() -> Self { Self { resource_: std::ptr::null_mut::<String__ExternalStringResourceBase>() } }

    #[inline]
    pub unsafe fn resource(this: *const Self) -> *mut String__ExternalStringResourceBase { (*this).resource_ }

    /// Takes over the ownership of `resource`.
    #[inline]
    pub unsafe fn SetResource(this: *mut Self, resource: *mut String__ExternalStringResourceBase) {
        (*this).resource_ = resource;
    }

    /// Gives up the ownership of the resource without disposing it.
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
    pub resource_data_: internal_ExternalPointerMember_b9afb,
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

/// A flat string reader provides random access to the contents of a
/// string independent of the character width of the string. The handle
/// must be valid as long as the reader is being used.
/// Not safe to use from concurrent background threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatStringReader {
    pub base: Relocatable,
    pub str_: DirectHandle<String_>,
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

/// This maintains an off-stack representation of the stack frames required
/// to traverse a ConsString, allowing an entirely iterative and restartable
/// traversal of the entire string
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsStringIterator {
    /// Stack must always contain only frames for which right traversal
    /// has not yet been performed.
    pub frames_: [internal_Tagged_c3d49<ConsString, Tagged_HeapObject>; ConsStringIterator::kStackSize as usize],
    pub root_: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    pub depth_: i32,
    pub maximum_depth_: i32,
    pub consumed_: u32,
}

impl ConsStringIterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).frames_ as *mut internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
            rt::len(&raw const (*this).frames_),
            |e_1| *e_1 = internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new(),
        );
        (*this).root_ = internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new();
    }

    #[inline]
    pub unsafe fn ctor_Tagged_ConsString(
        this: *mut Self,
        cons_string: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
        offset: u32,
    ) {
        rt::construct_array(
            &raw mut (*this).frames_ as *mut internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
            rt::len(&raw const (*this).frames_),
            |e_1| *e_1 = internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new(),
        );
        (*this).root_ = internal_Tagged_c3d49::<ConsString, Tagged_HeapObject>::new();
        Self::Reset(this, cons_string, offset);
    }

    #[inline]
    pub unsafe fn Reset(
        this: *mut Self,
        cons_string: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
        offset: u32,
    ) {
        (*this).depth_ = 0;
        // Next will always return nullptr.
        if cons_string.base.is_null() {
            return;
        }
        Self::Initialize(this, cons_string, offset);
    }

    /// Returns nullptr when complete. The offset_out parameter will be set to the
    /// offset within the returned segment that the user should start looking at,
    /// to match the offset passed into the constructor or Reset -- this will only
    /// be non-zero immediately after construction or Reset, and only if those had
    /// a non-zero offset.
    #[inline]
    pub unsafe fn Next(this: *mut Self, offset_out: *mut u32) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        *offset_out = 0;
        if (*this).depth_ == 0 {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
        }
        Self::Continue(this, offset_out)
    }

    pub const kStackSize: i32 = 32;

    /// Use a mask instead of doing modulo operations for stack wrapping.
    pub const kDepthMask: i32 = Self::kStackSize - 1;

    #[inline]
    pub unsafe fn StackBlown(this: *mut Self) -> bool {
        (*this).maximum_depth_.wrapping_sub((*this).depth_) == Self::kStackSize
    }
}
