// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.cc, src/objects/managed.h

use crate::include::cppgc::allocation::make_garbage_collected_fn;
use crate::include::cppgc::internal::finalizer_trait::DynDestroy;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_internal::{
    CppHeapPointerTagRange, ICU_BREAK_ITERATOR_TAG, ICU_COLLATOR_TAG, ICU_DATE_INTERVAL_FORMAT_TAG,
    ICU_LIST_FORMATTER_TAG, ICU_LOCALE_TAG, ICU_LOCALIZED_NUMBER_FORMATTER_TAG, ICU_RELATIVE_DATE_TIME_FORMATTER_TAG,
    ICU_SIMPLE_DATE_FORMAT_TAG, ManagedTypeId, WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_maybe::{AssignMove, Destroy, New, NewWithZone};
use crate::include::v8_wasm::WasmStreaming;
use crate::include::v8_weak_callback_info::WeakCallbackType;
use crate::lib::memory::{eq_x, shared_ptr};
use crate::lib::third_party::icu::source::common::unicode::brkiter::BreakIterator;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::lib::third_party::icu::source::i18n::unicode::dtitvfmt::DateIntervalFormat;
use crate::lib::third_party::icu::source::i18n::unicode::listformatter::ListFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::RelativeDateTimeFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::SimpleDateFormat;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::src::base::logging::v8_fatal;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, is_shared_allocation_type};
use crate::src::copies::base::logging::cmp_eq_impl_managed_type_id;
use crate::src::execution::isolate;
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_display_names::DisplayNamesInternal;
use crate::src::objects::js_plural_rules_internal::PluralRulesInternal;
use crate::src::objects::js_temporal_objects::{
    Create, VALUE_2_STATIC, VALUE_3_STATIC, VALUE_4_STATIC, VALUE_5_STATIC, VALUE_6_STATIC, VALUE_7_STATIC,
    VALUE_8_STATIC, VALUE_STATIC,
};
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::UnionCppGCManagedBase;
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::cppheap_pointer_tag::CPP_GC_MANAGED_TAG;
use crate::src::sandbox::external_pointer_table::ManagedResource;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_weak_callback_info::WeakCallbackInfo;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::Eq;

// Mechanism for associating an ExternalPointerTag with a C++ type that is
// referenced via a Managed. Every such C++ type must have a unique
// ExternalPointerTag to ensure type-safe access to the external object.
//
// This mechanism supports two ways of associating tags with types:
//
// 1. By adding a 'static constexpr ExternalPointerTag kManagedTag` field to
//    the C++ class (preferred for C++ types defined in V8 code):
//
//      class MyCppClass {
//       public:
//        static constexpr ExternalPointerTag kManagedTag = kMyCppClassTag;
//        ...;
//
// 2. Through the ASSIGN_EXTERNAL_POINTER_TAG_FOR_MANAGED macro, which uses
//    template specialization (necessary for C++ types defined outside of V8):
//
//      ASSIGN_EXTERNAL_POINTER_TAG_FOR_MANAGED(MyCppClass, kMyCppClassTag)
//
//    Note that the struct created by this macro must be visible when the
//    Managed<CppType> is used. In particular, there may be issues if the
//    CppType is only forward declared and the respective header isn't included.
//    Note also that this macro must be used inside the v8::internal namespace.

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManagedWrapper {
    pub type_id: ManagedTypeId,
    pub estimated_size: usize,
    pub shared_ptr_ptr: *mut rt::c_void,
    pub destructor: Option<unsafe fn(*mut rt::c_void)>,
    pub isolate: *mut Isolate,
    pub isolate_alive_token: shared_ptr<bool>,
}

impl CppGCManagedWrapper {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        type_id: ManagedTypeId,
        estimated_size: usize,
        shared_ptr_ptr: *mut rt::c_void,
        destructor: Option<unsafe fn(*mut rt::c_void)>,
        isolate: *mut Isolate,
        mut isolate_alive_token: shared_ptr<bool>,
    ) {
        let _isolate_alive_token = rt::guard(&raw mut isolate_alive_token);
        (*this).type_id = type_id;
        (*this).estimated_size = estimated_size;
        (*this).shared_ptr_ptr = shared_ptr_ptr;
        (*this).destructor = destructor;
        (*this).isolate = isolate;
        (*this).isolate_alive_token = <shared_ptr<bool>>::new_move(&raw mut isolate_alive_token);
        if (*this).estimated_size > 0 && !(*this).isolate.is_null() {
            ExternalMemoryAccounter::increase(
                &raw mut (*this).type_id as *mut ExternalMemoryAccounter,
                (*this).isolate,
                (*this).estimated_size,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).estimated_size > 0 && *(*this).isolate_alive_token.deref() {
            ExternalMemoryAccounter::decrease(
                &raw mut (*this).type_id as *mut ExternalMemoryAccounter,
                (*this).isolate,
                (*this).estimated_size,
            );
        }
        if (*this).destructor.is_some() {
            rt::known((*this).destructor)((*this).shared_ptr_ptr);
        }
        ExternalMemoryAccounter::destroy(&raw mut (*this).type_id as *mut ExternalMemoryAccounter);
        <shared_ptr<bool>>::destroy(&raw mut (*this).isolate_alive_token);
    }

    #[inline]
    pub unsafe fn type_id(this: *const Self) -> ManagedTypeId { (*this).type_id }

    #[inline]
    pub unsafe fn estimated_size(this: *const Self) -> usize { (*this).estimated_size }

    #[inline]
    pub unsafe fn shared_ptr_ptr(this: *const Self) -> *mut rt::c_void { (*this).shared_ptr_ptr }
}

rt::forward!(CppGCManagedWrapper as DynDestroy: dyn_destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManagedBase {
    pub base: HeapObject,
    pub cpp_gc_wrapper: CppHeapPointerMember,
}

impl CppGCManagedBase {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged<CppType> {
    pub base: CppGCManagedBase,
    pub _of: std::marker::PhantomData<CppType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManagedPtr<CppType> {
    pub ptr: shared_ptr<CppType>,
    pub _of: std::marker::PhantomData<CppType>,
}

impl<CppType: Copy> CppGCManagedPtr<CppType> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr: <shared_ptr<CppType>>::new(), _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { ptr: <shared_ptr<CppType>>::new_move(&raw mut (*other).ptr), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <shared_ptr<CppType>>::assign_move(&raw mut (*this).ptr, &raw mut (*other).ptr);
        this
    }

    #[inline(always)]
    pub unsafe fn arrow_mut(this: *mut Self) -> *mut CppType { (*this).ptr.get() }

    #[inline(always)]
    pub unsafe fn arrow(self) -> *const CppType { self.ptr.get() }

    #[inline(always)]
    pub unsafe fn deref(this: *mut Self) -> *mut CppType { (*this).ptr.deref() }

    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut CppType { (*this).ptr.get() }

    #[inline(always)]
    pub unsafe fn as_shared_ptr(this: *mut Self) -> shared_ptr<CppType> { <shared_ptr<CppType>>::new_copy((*this).ptr) }

    #[inline(always)]
    pub unsafe fn as_shared_ptr_move(this: *mut Self) -> shared_ptr<CppType> {
        <shared_ptr<CppType>>::new_move(&raw mut (*this).ptr)
    }

    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        !eq_x::<CppType>((*this).ptr, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline(always)]
    pub unsafe fn with_ptr(mut ptr: shared_ptr<CppType>) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr: <shared_ptr<CppType>>::new_move(&raw mut ptr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<CppType>>::destroy(&raw mut (*this).ptr); }
}

impl<CppType: Copy> rt::Destroy for CppGCManagedPtr<CppType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManagedPtr<CppType>) { CppGCManagedPtr::<CppType>::destroy(this) }
}

impl CppGCManaged<BackingStore> {
    #[inline]
    pub unsafe fn update_estimated_size(this: *mut Self, new_estimated_size: usize, isolate: *mut isolate::Isolate) {
        CppGCManagedWrapper::update_estimated_size(
            CppGCManagedBase::get_wrapper(this as *const CppGCManagedBase),
            new_estimated_size,
            isolate,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<BackingStore>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<BackingStore>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<BackingStore>>()) as *mut shared_ptr<BackingStore>,
            <shared_ptr<BackingStore>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<BackingStore>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_BACKING_STORE_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_backing_store),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<BackingStore>>, CppGCManaged<BackingStore>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<BackingStore>>,
                CppGCManaged<BackingStore>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

impl<CppType: Copy> Destroy<(), (), (), 0, 0, 0> for CppGCManagedPtr<CppType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CppGCManagedPtr::<CppType>::destroy(this) }
}

impl<CppType: Copy> New for CppGCManagedPtr<CppType> {
    #[inline(always)]
    unsafe fn new() -> Self { CppGCManagedPtr::<CppType>::new() }
}

impl<CppType: Copy> NewWithZone<*mut CppGCManagedPtr<CppType>, (), false, (), (), false> for CppGCManagedPtr<CppType> {
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { CppGCManagedPtr::<CppType>::new_move(other) }
}

impl<CppType: Copy> AssignMove<*mut CppGCManagedPtr<CppType>, (), (), ()> for CppGCManagedPtr<CppType> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        CppGCManagedPtr::<CppType>::assign_move(this, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CppGCManagedPtr<NativeModule> as Eq<CppGCManagedPtr<NativeModule>>: eq(this: *const Self, other: Self) -> bool = CppGCManagedPtr::<NativeModule>::eq_cpp_gc_managed_ptr);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged<CppType> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<CppType>,
}

impl TypeIdForManaged<WasmStreaming> {
    pub const VALUE: ManagedTypeId = WasmStreaming::TYPE_ID;
}

pub static VALUE_WASM_STREAMING_STATIC: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<WasmStreaming>::VALUE);

impl TypeIdForManaged<CodeCacheForTesting> {
    pub const VALUE: ManagedTypeId = CodeCacheForTesting::TYPE_ID;
}

pub static VALUE_CODE_CACHE_FOR_TESTING_STATIC: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<CodeCacheForTesting>::VALUE);

impl TypeIdForManaged<BackingStore> {
    pub const VALUE: ManagedTypeId = BackingStore::TYPE_ID;
}

pub static VALUE_BACKING_STORE_STATIC: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<BackingStore>::VALUE);

impl TypeIdForManaged<DisplayNamesInternal> {
    pub const VALUE: ManagedTypeId = DisplayNamesInternal::TYPE_ID;
}

pub static VALUE_DISPLAY_NAMES_INTERNAL_STATIC: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<DisplayNamesInternal>::VALUE);

impl TypeIdForManaged<IcuBreakIteratorWithText> {
    pub const VALUE: ManagedTypeId = IcuBreakIteratorWithText::TYPE_ID;
}

pub static VALUE_ICU_BREAK_ITERATOR_WITH_TEXT_STATIC: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE);

impl TypeIdForManaged<PluralRulesInternal> {
    pub const VALUE: ManagedTypeId = PluralRulesInternal::TYPE_ID;
}

pub static VALUE_PLURAL_RULES_INTERNAL_STATIC: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<PluralRulesInternal>::VALUE);

impl TypeIdForManaged<NativeModule> {
    pub const VALUE: ManagedTypeId = NativeModule::TYPE_ID;
}

pub static VALUE_NATIVE_MODULE_STATIC: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<NativeModule>::VALUE);

#[cfg(not(feature = "libv8.so"))]
/// Implements a doubly-linked lists of destructors for the isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedPtrDestructor {
    pub base: ManagedResource,
    /// Estimated size of external memory associated with the managed object.
    /// This is used to adjust the garbage collector's heuristics upon
    /// allocation and deallocation of a managed object.
    pub estimated_size: usize,
    pub prev: *mut ManagedPtrDestructor,
    pub next: *mut ManagedPtrDestructor,
    pub shared_ptr_ptr: *mut rt::c_void,
    pub destructor: Option<unsafe fn(*mut rt::c_void)>,
    pub shared: SharedFlag,
    pub global_handle_location: *mut usize,
}

impl ManagedPtrDestructor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExternalMemoryAccounter::destroy(&raw mut (*this).base as *mut ExternalMemoryAccounter);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(
        estimated_size: usize,
        shared_ptr_ptr: *mut rt::c_void,
        destructor: Option<unsafe fn(*mut rt::c_void)>,
        shared: SharedFlag,
    ) -> Self {
        Self {
            base: ManagedResource::new(),
            estimated_size,
            prev: std::ptr::null_mut::<Self>(),
            next: std::ptr::null_mut::<Self>(),
            shared_ptr_ptr,
            destructor,
            shared,
            global_handle_location: std::ptr::null_mut::<usize>(),
        }
    }
}

/// The use of {Managed<T>} is deprecated. Use {CppGCManaged<T>} instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed<CppType> {
    pub base: Foreign,
    pub _of: std::marker::PhantomData<CppType>,
}

/// Exposes the underlying C++ object and keeps the ref counter incremented.
///
/// Usage examples:
///
///   managed1.ptr()->DoStuff();  // `Ptr` lives till end of full-expression
///
///   ReadFrom(*managed2.ptr());  // ditto
///
///   Managed<T>::Ptr ptr = managed3.ptr();  // kept for multiple statements
///   ReadFrom(*ptr);
///   write_to(ptr.raw());
///
/// Note: it's generally unsafe to dereference the raw pointer after the `Ptr`
/// went out of scope and GC happened.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedPtr<CppType> {
    pub ptr: shared_ptr<CppType>,
    pub _of: std::marker::PhantomData<CppType>,
}

impl<CppType: Copy> ManagedPtr<CppType> {
    #[inline(always)]
    pub unsafe fn arrow(this: *mut Self) -> *mut CppType { (*this).ptr.get() }

    #[inline(always)]
    pub unsafe fn deref(this: *mut Self) -> *mut CppType { (*this).ptr.deref() }

    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut CppType { (*this).ptr.get() }

    /// Only use these when necessary, since unlike `std::shared_ptr` the `Ptr`
    /// class uses "lifetimebound" annotations for static analysis.
    #[inline(always)]
    pub unsafe fn as_shared_ptr(this: *mut Self) -> shared_ptr<CppType> { <shared_ptr<CppType>>::new_copy((*this).ptr) }

    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr<CppType>) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr: <shared_ptr<CppType>>::new_move(&raw mut ptr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<CppType>>::destroy(&raw mut (*this).ptr); }
}

impl ManagedPtr<Collator> {
    #[inline(always)]
    pub unsafe fn eq(this: *const Self, p1: *mut rt::c_void) -> bool {
        eq_x::<Collator>((*this).ptr, std::ptr::null_mut::<rt::c_void>())
    }
}

impl<CppType: Copy> rt::Destroy for ManagedPtr<CppType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ManagedPtr<CppType>) { ManagedPtr::<CppType>::destroy(this) }
}

impl<CppType: Copy> Managed<CppType> {
    /// Get a raw pointer to the C++ object. The returned pointer is only valid as
    /// long as no GC happens; prefer `ptr()` unless on performance-critical code
    /// paths.
    #[inline(always)]
    pub unsafe fn raw<const N: u16>(this: *mut Self, no_gc: DisallowGarbageCollection) -> *mut CppType {
        (*Self::get_shared_ptr_ptr(Self::get_destructor::<N>(this))).get()
    }

    /// Get the wrapper that exposes access to the C++ object.
    ///
    /// The wrapper keeps the ref counter incremented, guaranteeing that the C++
    /// object stays alive even if our Foreign gets corrupted by an in-sandbox
    /// corruption and collected by GC.
    #[inline(always)]
    pub unsafe fn ptr<const N: u16>(this: *mut Self) -> ManagedPtr<CppType> {
        ManagedPtr::<CppType>::new(<shared_ptr<CppType>>::new_copy(*Self::get_shared_ptr_ptr(
            Self::get_destructor::<N>(this),
        )))
    }

    /// Internally this {Foreign} object stores a pointer to a
    /// ManagedPtrDestructor, which again stores the std::shared_ptr.
    #[inline]
    pub unsafe fn get_destructor<const N: u16>(this: *const Self) -> *mut ManagedPtrDestructor {
        Foreign::foreign_address::<N>(this as *const Foreign) as *mut ManagedPtrDestructor
    }

    #[inline]
    pub unsafe fn get_shared_ptr_ptr(destructor: *mut ManagedPtrDestructor) -> *mut shared_ptr<CppType> {
        (*destructor).shared_ptr_ptr as *mut shared_ptr<CppType>
    }
}

/// {TrustedManaged<T>} is semantically equivalent to {Managed<T>}, but lives in
/// the trusted space. It is thus based on {TrustedForeign} instead of {Foreign}
/// and does not need any tagging.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedManaged<CppType> {
    pub base: TrustedForeign,
    pub _of: std::marker::PhantomData<CppType>,
}

impl<CppType: Copy> TrustedManaged<CppType> {
    /// Get a raw pointer to the C++ object. The returned pointer is only valid as
    /// long as no GC happens.
    #[inline(always)]
    pub unsafe fn raw(this: *const Self, no_gc: DisallowGarbageCollection) -> *mut CppType {
        (*Self::get_shared_ptr_ptr(this)).get()
    }

    /// Get a raw pointer to the C++ object without a DisallowGarbageCollection
    /// scope. The caller must ensure that the TrustedManaged object stays alive
    /// while the returned pointer is in use.
    #[inline(always)]
    pub unsafe fn unsafe_raw(this: *const Self) -> *mut CppType { (*Self::get_shared_ptr_ptr(this)).get() }

    /// Internally the {TrustedForeign} stores a pointer to the
    /// {std::shared_ptr<CppType>}.
    #[inline]
    pub unsafe fn get_shared_ptr_ptr(this: *const Self) -> *mut shared_ptr<CppType> {
        let destructor = TrustedForeign::foreign_address(this as *const TrustedForeign) as *mut ManagedPtrDestructor;
        (*destructor).shared_ptr_ptr as *mut shared_ptr<CppType>
    }
}

// Include the non-inl header before the rest of the headers.

#[cfg(not(feature = "libv8.so"))]
/// Called by either isolate shutdown or the {managed_object_finalizer} in order
/// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn destructor_break_iterator(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<BreakIterator>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<BreakIterator>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_collator(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<Collator>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<Collator>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_date_interval_format(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<DateIntervalFormat>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<DateIntervalFormat>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_list_formatter(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<ListFormatter>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<ListFormatter>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_locale(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<Locale>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<Locale>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_relative_date_time_formatter(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<RelativeDateTimeFormatter>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<RelativeDateTimeFormatter>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_simple_date_format(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<SimpleDateFormat>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<SimpleDateFormat>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_localized_number_formatter(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<LocalizedNumberFormatter>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<LocalizedNumberFormatter>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_duration(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<Duration>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<Duration>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_instant(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<Instant>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<Instant>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_date(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<PlainDate>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<PlainDate>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_date_time(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<PlainDateTime>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<PlainDateTime>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_month_day(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<PlainMonthDay>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<PlainMonthDay>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_time(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<PlainTime>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<PlainTime>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_year_month(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<PlainYearMonth>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<PlainYearMonth>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_zoned_date_time(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<ZonedDateTime>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<ZonedDateTime>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_wasm_streaming(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<WasmStreaming>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<WasmStreaming>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_code_cache_for_testing(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<CodeCacheForTesting>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<CodeCacheForTesting>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_backing_store(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<BackingStore>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<BackingStore>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_display_names_internal(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<DisplayNamesInternal>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<DisplayNamesInternal>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_futex_managed_object_wait_list(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<FutexManagedObjectWaitList>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<FutexManagedObjectWaitList>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_icu_break_iterator_with_text(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<IcuBreakIteratorWithText>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<IcuBreakIteratorWithText>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plural_rules_internal(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<PluralRulesInternal>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<PluralRulesInternal>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_wasm_dispatch_table_data(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<WasmDispatchTableData>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<WasmDispatchTableData>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_native_module(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<NativeModule>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<NativeModule>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Managed<BreakIterator> {
    /// Create a {Managed>} from an existing {std::shared_ptr} or {std::unique_ptr}
    /// (which will automatically convert to a {std::shared_ptr}).
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<BreakIterator>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<BreakIterator>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<BreakIterator>>()) as *mut shared_ptr<BreakIterator>,
                    <shared_ptr<BreakIterator>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_break_iterator),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<BreakIterator>>::from_handle(cast::<
            Handle<Foreign>,
            Handle<Managed<BreakIterator>>,
            Managed<BreakIterator>,
            Foreign,
        >(Factory::new_foreign::<
            { ICU_BREAK_ITERATOR_TAG },
        >(
            isolate::Isolate::factory(isolate),
            destructor as usize,
            allocation_type,
        )));
        let global_handle =
            Handle::<Object>::from_handle::<Managed<BreakIterator>>(GlobalHandles::create::<Managed<BreakIterator>>(
                isolate::Isolate::global_handles(isolate),
                handle.deref(),
            ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Managed<Collator> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<Collator>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<Collator>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<Collator>>()) as *mut shared_ptr<Collator>,
                    <shared_ptr<Collator>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_collator),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle =
            DirectHandle::<Managed<Collator>>::from_handle(cast::<
                Handle<Foreign>,
                Handle<Managed<Collator>>,
                Managed<Collator>,
                Foreign,
            >(Factory::new_foreign::<{ ICU_COLLATOR_TAG }>(
                isolate::Isolate::factory(isolate),
                destructor as usize,
                allocation_type,
            )));
        let global_handle =
            Handle::<Object>::from_handle::<Managed<Collator>>(GlobalHandles::create::<Managed<Collator>>(
                isolate::Isolate::global_handles(isolate),
                handle.deref(),
            ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Managed<DateIntervalFormat> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<DateIntervalFormat>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<DateIntervalFormat>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<DateIntervalFormat>>())
                        as *mut shared_ptr<DateIntervalFormat>,
                    <shared_ptr<DateIntervalFormat>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_date_interval_format),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<DateIntervalFormat>>::from_handle(cast::<
            Handle<Foreign>,
            Handle<Managed<DateIntervalFormat>>,
            Managed<DateIntervalFormat>,
            Foreign,
        >(Factory::new_foreign::<
            { ICU_DATE_INTERVAL_FORMAT_TAG },
        >(
            isolate::Isolate::factory(isolate),
            destructor as usize,
            allocation_type,
        )));
        let global_handle = Handle::<Object>::from_handle::<Managed<DateIntervalFormat>>(GlobalHandles::create::<
            Managed<DateIntervalFormat>,
        >(
            isolate::Isolate::global_handles(isolate),
            handle.deref(),
        ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Managed<ListFormatter> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<ListFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<ListFormatter>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<ListFormatter>>()) as *mut shared_ptr<ListFormatter>,
                    <shared_ptr<ListFormatter>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_list_formatter),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<ListFormatter>>::from_handle(cast::<
            Handle<Foreign>,
            Handle<Managed<ListFormatter>>,
            Managed<ListFormatter>,
            Foreign,
        >(Factory::new_foreign::<
            { ICU_LIST_FORMATTER_TAG },
        >(
            isolate::Isolate::factory(isolate),
            destructor as usize,
            allocation_type,
        )));
        let global_handle =
            Handle::<Object>::from_handle::<Managed<ListFormatter>>(GlobalHandles::create::<Managed<ListFormatter>>(
                isolate::Isolate::global_handles(isolate),
                handle.deref(),
            ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Managed<Locale> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<Locale>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<Locale>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<Locale>>()) as *mut shared_ptr<Locale>,
                    <shared_ptr<Locale>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_locale),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle =
            DirectHandle::<Managed<Locale>>::from_handle(cast::<
                Handle<Foreign>,
                Handle<Managed<Locale>>,
                Managed<Locale>,
                Foreign,
            >(Factory::new_foreign::<{ ICU_LOCALE_TAG }>(
                isolate::Isolate::factory(isolate),
                destructor as usize,
                allocation_type,
            )));
        let global_handle = Handle::<Object>::from_handle::<Managed<Locale>>(GlobalHandles::create::<Managed<Locale>>(
            isolate::Isolate::global_handles(isolate),
            handle.deref(),
        ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Managed<RelativeDateTimeFormatter> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<RelativeDateTimeFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<RelativeDateTimeFormatter>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<RelativeDateTimeFormatter>>())
                        as *mut shared_ptr<RelativeDateTimeFormatter>,
                    <shared_ptr<RelativeDateTimeFormatter>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_relative_date_time_formatter),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<RelativeDateTimeFormatter>>::from_handle(cast::<
            Handle<Foreign>,
            Handle<Managed<RelativeDateTimeFormatter>>,
            Managed<RelativeDateTimeFormatter>,
            Foreign,
        >(Factory::new_foreign::<
            { ICU_RELATIVE_DATE_TIME_FORMATTER_TAG },
        >(
            isolate::Isolate::factory(isolate),
            destructor as usize,
            allocation_type,
        )));
        let global_handle =
            Handle::<Object>::from_handle::<Managed<RelativeDateTimeFormatter>>(GlobalHandles::create::<
                Managed<RelativeDateTimeFormatter>,
            >(
                isolate::Isolate::global_handles(isolate),
                handle.deref(),
            ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Managed<SimpleDateFormat> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<SimpleDateFormat>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<SimpleDateFormat>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<SimpleDateFormat>>()) as *mut shared_ptr<SimpleDateFormat>,
                    <shared_ptr<SimpleDateFormat>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_simple_date_format),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<SimpleDateFormat>>::from_handle(cast::<
            Handle<Foreign>,
            Handle<Managed<SimpleDateFormat>>,
            Managed<SimpleDateFormat>,
            Foreign,
        >(Factory::new_foreign::<
            { ICU_SIMPLE_DATE_FORMAT_TAG },
        >(
            isolate::Isolate::factory(isolate),
            destructor as usize,
            allocation_type,
        )));
        let global_handle = Handle::<Object>::from_handle::<Managed<SimpleDateFormat>>(GlobalHandles::create::<
            Managed<SimpleDateFormat>,
        >(
            isolate::Isolate::global_handles(isolate),
            handle.deref(),
        ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Managed<LocalizedNumberFormatter> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<LocalizedNumberFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<LocalizedNumberFormatter>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<LocalizedNumberFormatter>>())
                        as *mut shared_ptr<LocalizedNumberFormatter>,
                    <shared_ptr<LocalizedNumberFormatter>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_localized_number_formatter),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<LocalizedNumberFormatter>>::from_handle(cast::<
            Handle<Foreign>,
            Handle<Managed<LocalizedNumberFormatter>>,
            Managed<LocalizedNumberFormatter>,
            Foreign,
        >(Factory::new_foreign::<
            { ICU_LOCALIZED_NUMBER_FORMATTER_TAG },
        >(
            isolate::Isolate::factory(isolate),
            destructor as usize,
            allocation_type,
        )));
        let global_handle =
            Handle::<Object>::from_handle::<Managed<LocalizedNumberFormatter>>(GlobalHandles::create::<
                Managed<LocalizedNumberFormatter>,
            >(
                isolate::Isolate::global_handles(isolate),
                handle.deref(),
            ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Managed<FutexManagedObjectWaitList> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<FutexManagedObjectWaitList>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<FutexManagedObjectWaitList>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<FutexManagedObjectWaitList>>())
                        as *mut shared_ptr<FutexManagedObjectWaitList>,
                    <shared_ptr<FutexManagedObjectWaitList>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_futex_managed_object_wait_list),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle =
            DirectHandle::<Managed<FutexManagedObjectWaitList>>::from_handle(cast::<
                Handle<Foreign>,
                Handle<Managed<FutexManagedObjectWaitList>>,
                Managed<FutexManagedObjectWaitList>,
                Foreign,
            >(Factory::new_foreign::<
                { WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG },
            >(
                isolate::Isolate::factory(isolate),
                destructor as usize,
                allocation_type,
            )));
        let global_handle =
            Handle::<Object>::from_handle::<Managed<FutexManagedObjectWaitList>>(GlobalHandles::create::<
                Managed<FutexManagedObjectWaitList>,
            >(
                isolate::Isolate::global_handles(isolate),
                handle.deref(),
            ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TrustedManaged<BackingStore> {
    /// Create a {Managed<CppType>} from an existing {std::shared_ptr} or
    /// {std::unique_ptr} (which will implicitly convert to {std::shared_ptr}).
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<BackingStore>,
    ) -> DirectHandle<TrustedManaged<BackingStore>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<BackingStore>>()) as *mut shared_ptr<BackingStore>,
                    <shared_ptr<BackingStore>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_backing_store),
                SharedFlag::new(false),
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            isolate as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<TrustedManaged<BackingStore>>::from_handle(trusted_cast::<
            Handle<TrustedForeign>,
            Handle<TrustedManaged<BackingStore>>,
            TrustedManaged<BackingStore>,
            TrustedForeign,
        >(Factory::new_trusted_foreign(
            isolate::Isolate::factory(isolate),
            destructor as usize,
        )));
        let global_handle = GlobalHandles::create_object(
            isolate::Isolate::global_handles(isolate),
            cast::<Tagged<TrustedManaged<BackingStore>>, TaggedObject, Object, TrustedManaged<BackingStore>>(
                handle.deref(),
            ),
        );
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TrustedManaged<WasmDispatchTableData> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<WasmDispatchTableData>,
    ) -> DirectHandle<TrustedManaged<WasmDispatchTableData>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<WasmDispatchTableData>>())
                        as *mut shared_ptr<WasmDispatchTableData>,
                    <shared_ptr<WasmDispatchTableData>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_wasm_dispatch_table_data),
                SharedFlag::new(false),
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            isolate as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<TrustedManaged<WasmDispatchTableData>>::from_handle(trusted_cast::<
            Handle<TrustedForeign>,
            Handle<TrustedManaged<WasmDispatchTableData>>,
            TrustedManaged<WasmDispatchTableData>,
            TrustedForeign,
        >(
            Factory::new_trusted_foreign(isolate::Isolate::factory(isolate), destructor as usize),
        ));
        let global_handle = GlobalHandles::create_object(
            isolate::Isolate::global_handles(isolate),
            cast::<
                Tagged<TrustedManaged<WasmDispatchTableData>>,
                TaggedObject,
                Object,
                TrustedManaged<WasmDispatchTableData>,
            >(handle.deref()),
        );
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TrustedManaged<NativeModule> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<NativeModule>,
    ) -> DirectHandle<TrustedManaged<NativeModule>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<NativeModule>>()) as *mut shared_ptr<NativeModule>,
                    <shared_ptr<NativeModule>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_native_module),
                SharedFlag::new(false),
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            isolate as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<TrustedManaged<NativeModule>>::from_handle(trusted_cast::<
            Handle<TrustedForeign>,
            Handle<TrustedManaged<NativeModule>>,
            TrustedManaged<NativeModule>,
            TrustedForeign,
        >(Factory::new_trusted_foreign(
            isolate::Isolate::factory(isolate),
            destructor as usize,
        )));
        let global_handle = GlobalHandles::create_object(
            isolate::Isolate::global_handles(isolate),
            cast::<Tagged<TrustedManaged<NativeModule>>, TaggedObject, Object, TrustedManaged<NativeModule>>(
                handle.deref(),
            ),
        );
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl CppGCManagedBase {
    #[inline]
    pub unsafe fn get_wrapper(this: *const Self) -> *mut CppGCManagedWrapper {
        HeapObject::read_cpp_heap_pointer_field_with_tag_range(
            this as *const HeapObject,
            offset_of!(Self, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate::Isolate::Current()),
            CppHeapPointerTagRange::new(CPP_GC_MANAGED_TAG),
        ) as *mut CppGCManagedWrapper
    }

    #[inline]
    pub unsafe fn estimated_size(this: *const Self) -> usize {
        CppGCManagedWrapper::estimated_size(Self::get_wrapper(this))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<Duration> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<Duration>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<Duration>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<Duration>>()) as *mut shared_ptr<Duration>,
            <shared_ptr<Duration>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<Duration>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_2_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_duration),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<Duration>>, CppGCManaged<Duration>>(
            cast::<Tagged<CppGCManagedBase>, Tagged<CppGCManaged<Duration>>, CppGCManaged<Duration>, CppGCManagedBase>(
                raw,
            ),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<Instant> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<Instant>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<Instant>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<Instant>>()) as *mut shared_ptr<Instant>,
            <shared_ptr<Instant>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<Instant>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_instant),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<Instant>>, CppGCManaged<Instant>>(
            cast::<Tagged<CppGCManagedBase>, Tagged<CppGCManaged<Instant>>, CppGCManaged<Instant>, CppGCManagedBase>(
                raw,
            ),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<PlainDate> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainDate>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainDate>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainDate>>()) as *mut shared_ptr<PlainDate>,
            <shared_ptr<PlainDate>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<PlainDate>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_3_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_plain_date),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<PlainDate>>, CppGCManaged<PlainDate>>(
            cast::<Tagged<CppGCManagedBase>, Tagged<CppGCManaged<PlainDate>>, CppGCManaged<PlainDate>, CppGCManagedBase>(
                raw,
            ),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<PlainDateTime> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainDateTime>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainDateTime>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainDateTime>>()) as *mut shared_ptr<PlainDateTime>,
            <shared_ptr<PlainDateTime>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<PlainDateTime>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_4_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_plain_date_time),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<PlainDateTime>>, CppGCManaged<PlainDateTime>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<PlainDateTime>>,
                CppGCManaged<PlainDateTime>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<PlainMonthDay> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainMonthDay>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainMonthDay>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainMonthDay>>()) as *mut shared_ptr<PlainMonthDay>,
            <shared_ptr<PlainMonthDay>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<PlainMonthDay>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_5_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_plain_month_day),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<PlainMonthDay>>, CppGCManaged<PlainMonthDay>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<PlainMonthDay>>,
                CppGCManaged<PlainMonthDay>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<PlainTime> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainTime>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainTime>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainTime>>()) as *mut shared_ptr<PlainTime>,
            <shared_ptr<PlainTime>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<PlainTime>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_6_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_plain_time),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<PlainTime>>, CppGCManaged<PlainTime>>(
            cast::<Tagged<CppGCManagedBase>, Tagged<CppGCManaged<PlainTime>>, CppGCManaged<PlainTime>, CppGCManagedBase>(
                raw,
            ),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<PlainYearMonth> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainYearMonth>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainYearMonth>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainYearMonth>>()) as *mut shared_ptr<PlainYearMonth>,
            <shared_ptr<PlainYearMonth>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<PlainYearMonth>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_7_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_plain_year_month),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<PlainYearMonth>>, CppGCManaged<PlainYearMonth>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<PlainYearMonth>>,
                CppGCManaged<PlainYearMonth>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<ZonedDateTime> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<ZonedDateTime>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<ZonedDateTime>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<ZonedDateTime>>()) as *mut shared_ptr<ZonedDateTime>,
            <shared_ptr<ZonedDateTime>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<ZonedDateTime>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_8_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_zoned_date_time),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<ZonedDateTime>>, CppGCManaged<ZonedDateTime>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<ZonedDateTime>>,
                CppGCManaged<ZonedDateTime>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<WasmStreaming> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<WasmStreaming>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<WasmStreaming>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<WasmStreaming>>()) as *mut shared_ptr<WasmStreaming>,
            <shared_ptr<WasmStreaming>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<WasmStreaming>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_WASM_STREAMING_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_wasm_streaming),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<WasmStreaming>>, CppGCManaged<WasmStreaming>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<WasmStreaming>>,
                CppGCManaged<WasmStreaming>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<CodeCacheForTesting> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<CodeCacheForTesting>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<CodeCacheForTesting>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<CodeCacheForTesting>>()) as *mut shared_ptr<CodeCacheForTesting>,
            <shared_ptr<CodeCacheForTesting>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<CodeCacheForTesting>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_CODE_CACHE_FOR_TESTING_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_code_cache_for_testing),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<CodeCacheForTesting>>, CppGCManaged<CodeCacheForTesting>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<CodeCacheForTesting>>,
                CppGCManaged<CodeCacheForTesting>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<DisplayNamesInternal> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<DisplayNamesInternal>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<DisplayNamesInternal>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<DisplayNamesInternal>>()) as *mut shared_ptr<DisplayNamesInternal>,
            <shared_ptr<DisplayNamesInternal>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<DisplayNamesInternal>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_DISPLAY_NAMES_INTERNAL_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_display_names_internal),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<DisplayNamesInternal>>, CppGCManaged<DisplayNamesInternal>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<DisplayNamesInternal>>,
                CppGCManaged<DisplayNamesInternal>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<IcuBreakIteratorWithText> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<IcuBreakIteratorWithText>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<IcuBreakIteratorWithText>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<IcuBreakIteratorWithText>>())
                as *mut shared_ptr<IcuBreakIteratorWithText>,
            <shared_ptr<IcuBreakIteratorWithText>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<IcuBreakIteratorWithText>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_ICU_BREAK_ITERATOR_WITH_TEXT_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_icu_break_iterator_with_text),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<IcuBreakIteratorWithText>>, CppGCManaged<IcuBreakIteratorWithText>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<IcuBreakIteratorWithText>>,
                CppGCManaged<IcuBreakIteratorWithText>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<PluralRulesInternal> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PluralRulesInternal>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PluralRulesInternal>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PluralRulesInternal>>()) as *mut shared_ptr<PluralRulesInternal>,
            <shared_ptr<PluralRulesInternal>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<PluralRulesInternal>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_PLURAL_RULES_INTERNAL_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_plural_rules_internal),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<PluralRulesInternal>>, CppGCManaged<PluralRulesInternal>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<PluralRulesInternal>>,
                CppGCManaged<PluralRulesInternal>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<NativeModule> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<NativeModule>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<NativeModule>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<NativeModule>>()) as *mut shared_ptr<NativeModule>,
            <shared_ptr<NativeModule>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<NativeModule>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_NATIVE_MODULE_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_native_module),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<NativeModule>>, CppGCManaged<NativeModule>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<NativeModule>>,
                CppGCManaged<NativeModule>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

rt::forward!(CppGCManaged<Duration> as Create<Duration>: create(isolate: *mut isolate::Isolate, estimated_size: usize, shared_ptr: shared_ptr<Duration>, allocation_type: AllocationType) -> Handle<CppGCManaged<Duration>> = CppGCManaged::<Duration>::create);
rt::forward!(CppGCManaged<Instant> as Create<Instant>: create(isolate: *mut isolate::Isolate, estimated_size: usize, shared_ptr: shared_ptr<Instant>, allocation_type: AllocationType) -> Handle<CppGCManaged<Instant>> = CppGCManaged::<Instant>::create);
rt::forward!(CppGCManaged<PlainDate> as Create<PlainDate>: create(isolate: *mut isolate::Isolate, estimated_size: usize, shared_ptr: shared_ptr<PlainDate>, allocation_type: AllocationType) -> Handle<CppGCManaged<PlainDate>> = CppGCManaged::<PlainDate>::create);
rt::forward!(CppGCManaged<PlainDateTime> as Create<PlainDateTime>: create(isolate: *mut isolate::Isolate, estimated_size: usize, shared_ptr: shared_ptr<PlainDateTime>, allocation_type: AllocationType) -> Handle<CppGCManaged<PlainDateTime>> = CppGCManaged::<PlainDateTime>::create);
rt::forward!(CppGCManaged<PlainMonthDay> as Create<PlainMonthDay>: create(isolate: *mut isolate::Isolate, estimated_size: usize, shared_ptr: shared_ptr<PlainMonthDay>, allocation_type: AllocationType) -> Handle<CppGCManaged<PlainMonthDay>> = CppGCManaged::<PlainMonthDay>::create);
rt::forward!(CppGCManaged<PlainTime> as Create<PlainTime>: create(isolate: *mut isolate::Isolate, estimated_size: usize, shared_ptr: shared_ptr<PlainTime>, allocation_type: AllocationType) -> Handle<CppGCManaged<PlainTime>> = CppGCManaged::<PlainTime>::create);
rt::forward!(CppGCManaged<PlainYearMonth> as Create<PlainYearMonth>: create(isolate: *mut isolate::Isolate, estimated_size: usize, shared_ptr: shared_ptr<PlainYearMonth>, allocation_type: AllocationType) -> Handle<CppGCManaged<PlainYearMonth>> = CppGCManaged::<PlainYearMonth>::create);
rt::forward!(CppGCManaged<ZonedDateTime> as Create<ZonedDateTime>: create(isolate: *mut isolate::Isolate, estimated_size: usize, shared_ptr: shared_ptr<ZonedDateTime>, allocation_type: AllocationType) -> Handle<CppGCManaged<ZonedDateTime>> = CppGCManaged::<ZonedDateTime>::create);

impl<CppType: Copy> CppGCManaged<CppType> {
    #[inline]
    pub unsafe fn ptr<const N: u32>(this: *const Self) -> CppGCManagedPtr<CppType> {
        CppGCManagedPtr::<CppType>::with_ptr(Self::get::<N>(this))
    }

    #[inline]
    pub unsafe fn raw<const N: u32>(this: *const Self, no_gc: DisallowGarbageCollection) -> *mut CppType {
        (*Self::get_shared_ptr::<N>(this)).get()
    }

    #[inline]
    pub unsafe fn get<const N: u32>(this: *const Self) -> shared_ptr<CppType> {
        <shared_ptr<CppType>>::new_copy(*Self::get_shared_ptr::<N>(this))
    }

    #[inline]
    pub unsafe fn get_shared_ptr<const N: u32>(this: *const Self) -> *mut shared_ptr<CppType> {
        let wrapper = CppGCManagedBase::get_wrapper(this as *const CppGCManagedBase);
        let _cmp = cmp_eq_impl_managed_type_id(CppGCManagedWrapper::type_id(wrapper), ManagedTypeId::from_raw(N));
        rt::check!(_cmp, v8_fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr<CppType>
    }

    pub unsafe fn set_managed_object<const N: u32>(
        this: *mut Self,
        mut new_managed: shared_ptr<CppType>,
        isolate: *mut isolate::Isolate,
        new_estimated_size: usize,
    ) {
        let _new_managed = rt::guard(&raw mut new_managed);
        let wrapper = CppGCManagedBase::get_wrapper(this as *const CppGCManagedBase);
        <shared_ptr<CppType>>::assign_move(Self::get_shared_ptr::<N>(this), &raw mut new_managed);
        CppGCManagedWrapper::update_estimated_size(wrapper, new_estimated_size, isolate);
    }
}

#[cfg(not(feature = "libv8.so"))]
/// Called by the GC in its second pass when a Managed<CppType> is
/// garbage collected.
pub unsafe fn managed_object_finalizer_second_pass(data: *const WeakCallbackInfo<(), rt::c_void>) {
    let destructor = WeakCallbackInfo::<(), rt::c_void>::get_parameter(data) as *mut ManagedPtrDestructor;
    let isolate = WeakCallbackInfo::<(), rt::c_void>::get_isolate(data) as *mut isolate::Isolate;
    isolate::Isolate::unregister_managed_ptr_destructor(isolate, destructor);
    rt::known((*destructor).destructor)((*destructor).shared_ptr_ptr);
    let accounter_isolate: *mut isolate::Isolate = if *SharedFlag::to_bool(&raw const (*destructor).shared) {
        isolate::Isolate::shared_space_isolate(isolate)
    } else {
        isolate
    };
    ExternalMemoryAccounter::decrease(
        &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
        accounter_isolate as *mut Isolate,
        (*destructor).estimated_size,
    );
    ManagedResource::zap_external_pointer_table_entry(destructor as *mut ManagedResource);
    if !destructor.is_null() {
        ManagedPtrDestructor::destroy(destructor);
        Malloced::operator_delete(destructor as *mut rt::c_void);
    }
}

impl ManagedPtrDestructor {
    pub unsafe fn update_estimated_size(this: *mut Self, new_estimated_size: usize, isolate: *mut isolate::Isolate) {
        if (*this).estimated_size == new_estimated_size {
            return;
        }
        let v8_isolate = isolate as *mut Isolate;
        if (*this).estimated_size < new_estimated_size {
            ExternalMemoryAccounter::increase(
                &raw mut (*this).base as *mut ExternalMemoryAccounter,
                v8_isolate,
                new_estimated_size.wrapping_sub((*this).estimated_size),
            );
        } else {
            ExternalMemoryAccounter::decrease(
                &raw mut (*this).base as *mut ExternalMemoryAccounter,
                v8_isolate,
                (*this).estimated_size.wrapping_sub(new_estimated_size),
            );
        }
        (*this).estimated_size = new_estimated_size;
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn managed_object_finalizer(data: *const WeakCallbackInfo<(), rt::c_void>) {
    let destructor = WeakCallbackInfo::<(), rt::c_void>::get_parameter(data) as *mut ManagedPtrDestructor;
    GlobalHandles::destroy_with_location((*destructor).global_handle_location);
    // We need to do the main work as a second pass callback because
    // it can trigger garbage collection. The first pass callbacks
    // are not allowed to invoke V8 API.
    WeakCallbackInfo::<(), rt::c_void>::set_second_pass_callback(data, Some(managed_object_finalizer_second_pass));
}

impl CppGCManagedWrapper {
    pub unsafe fn update_estimated_size(this: *mut Self, new_estimated_size: usize, isolate: *mut isolate::Isolate) {
        if (*this).estimated_size == new_estimated_size {
            return;
        }
        let v8_isolate = isolate as *mut Isolate;
        if (*this).estimated_size < new_estimated_size {
            ExternalMemoryAccounter::increase(
                &raw mut (*this).type_id as *mut ExternalMemoryAccounter,
                v8_isolate,
                new_estimated_size.wrapping_sub((*this).estimated_size),
            );
        } else {
            ExternalMemoryAccounter::decrease(
                &raw mut (*this).type_id as *mut ExternalMemoryAccounter,
                v8_isolate,
                (*this).estimated_size.wrapping_sub(new_estimated_size),
            );
        }
        (*this).estimated_size = new_estimated_size;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/managed.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
