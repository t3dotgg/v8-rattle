// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.cc, src/objects/managed.h

use crate::include::cppgc::allocation::make_garbage_collected_shared_ptr;
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_internal::{
    CppHeapPointerTagRange, ICU_BREAK_ITERATOR_TAG, ICU_COLLATOR_TAG, ICU_DATE_INTERVAL_FORMAT_TAG,
    ICU_LIST_FORMATTER_TAG, ICU_LOCALE_TAG, ICU_LOCALIZED_NUMBER_FORMATTER_TAG, ICU_RELATIVE_DATE_TIME_FORMATTER_TAG,
    ICU_SIMPLE_DATE_FORMAT_TAG, ManagedTypeId, WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_maybe::{New, NewWithZone};
use crate::include::v8_wasm::WasmStreaming;
use crate::include::v8_weak_callback_info::WeakCallbackType;
use crate::lib::memory::{eq_value_ptrrtcvoid, shared_ptr};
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
use crate::src::execution::isolate;
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_display_names::DisplayNamesInternal;
use crate::src::objects::js_plural_rules_internal::PluralRulesInternal;
use crate::src::objects::js_temporal_objects::{
    VALUE_2_STATIC, VALUE_3_STATIC, VALUE_4_STATIC, VALUE_5_STATIC, VALUE_6_STATIC, VALUE_7_STATIC, VALUE_8_STATIC,
    VALUE_STATIC,
};
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard};
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::cppheap_pointer_tag::CPP_GC_MANAGED_TAG;
use crate::src::sandbox::external_pointer_table::ManagedResource;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_weak_callback_info::WeakCallbackInfo;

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
    pub shared_ptr_ptr: Ptr<rt::c_void>,
    pub destructor: Option<unsafe fn(*mut rt::c_void)>,
    pub isolate: Ptr<Isolate>,
    pub isolate_alive_token: shared_ptr<bool>,
}

impl CppGCManagedWrapper {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct(
        &self,
        type_id: ManagedTypeId,
        estimated_size: usize,
        shared_ptr_ptr: Ptr<rt::c_void>,
        destructor: Option<unsafe fn(*mut rt::c_void)>,
        isolate: Ptr<Isolate>,
        mut isolate_alive_token: shared_ptr<bool>,
    ) {
        let _isolate_alive_token = rt::guard(isolate_alive_token.p());
        self.m().type_id = type_id;
        self.m().estimated_size = estimated_size;
        self.m().shared_ptr_ptr = shared_ptr_ptr;
        self.m().destructor = destructor;
        self.m().isolate = isolate;
        self.m().isolate_alive_token = shared_ptr::new_move(isolate_alive_token.p());
        if self.estimated_size > 0 && !self.isolate.is_null() {
            self.type_id.p().cast::<ExternalMemoryAccounter>().increase(self.isolate, self.estimated_size);
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.estimated_size > 0 && *self.isolate_alive_token.deref() {
            self.type_id.p().cast::<ExternalMemoryAccounter>().decrease(self.isolate, self.estimated_size);
        }
        if self.destructor.is_some() {
            rt::known(self.destructor)(self.shared_ptr_ptr.raw());
        }
        self.type_id.p().cast::<ExternalMemoryAccounter>().destroy();
        self.isolate_alive_token.destroy();
    }

    #[inline]
    pub unsafe fn type_id(&self) -> ManagedTypeId { self.type_id }

    #[inline]
    pub unsafe fn estimated_size(&self) -> usize { self.estimated_size }

    #[inline]
    pub unsafe fn shared_ptr_ptr(&self) -> Ptr<rt::c_void> { self.shared_ptr_ptr }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManagedBase {
    pub base: HeapObject,
    pub cpp_gc_wrapper: CppHeapPointerMember,
}

rt::derives!(CppGCManagedBase, base: HeapObject);

impl CppGCManagedBase {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const SIZE: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged<CppType> {
    pub base: CppGCManagedBase,
    pub _of: PhantomData<CppType>,
}

rt::derives!([CppType: Copy] CppGCManaged<CppType>, base: CppGCManagedBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManagedPtr<CppType> {
    pub ptr: shared_ptr<CppType>,
    pub _of: PhantomData<CppType>,
}

impl<CppType: Copy> CppGCManagedPtr<CppType> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr: shared_ptr::new(), _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { ptr: shared_ptr::new_move(other.ptr.p()), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.ptr.assign_move(other.ptr.p());
        self.p()
    }

    #[inline(always)]
    pub unsafe fn arrow_mut(&self) -> Ptr<CppType> { self.ptr.get() }

    #[inline(always)]
    pub unsafe fn arrow(self) -> Ptr<CppType> { self.ptr.get() }

    #[inline(always)]
    pub unsafe fn deref(&self) -> Ptr<CppType> { self.ptr.deref() }

    #[inline(always)]
    pub unsafe fn raw(&self) -> Ptr<CppType> { self.ptr.get() }

    #[inline(always)]
    pub unsafe fn as_shared_ptr(&self) -> shared_ptr<CppType> { shared_ptr::new_copy(self.ptr) }

    #[inline(always)]
    pub unsafe fn as_shared_ptr_move(&self) -> shared_ptr<CppType> { shared_ptr::new_move(self.ptr.p()) }

    #[inline(always)]
    pub unsafe fn to_bool(&self) -> bool { !eq_value_ptrrtcvoid(self.ptr, Ptr::null()) }

    #[inline(always)]
    pub unsafe fn with_ptr(mut ptr: shared_ptr<CppType>) -> Self {
        let _ptr = rt::guard(ptr.p());
        Self { ptr: shared_ptr::new_move(ptr.p()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.ptr.destroy(); }
}

impl<CppType: Copy> rt::Destroy for CppGCManagedPtr<CppType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManagedPtr<CppType>) { CppGCManagedPtr::<CppType>::destroy(&*this) }
}

rt::leads!([CppType: Copy] CppGCManagedPtr<CppType> => CppType, |this| this.arrow());

impl CppGCManaged<BackingStore> {
    #[inline]
    pub unsafe fn update_estimated_size(&self, new_estimated_size: usize, isolate: Ptr<isolate::Isolate>) {
        self.get_wrapper().update_estimated_size(new_estimated_size, isolate);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<BackingStore>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<BackingStore>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<BackingStore>>()).cast::<shared_ptr<BackingStore>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_BACKING_STORE_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_backing_store),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<BackingStore>, CppGCManagedBase, _, Tagged<CppGCManaged<BackingStore>>>(raw),
            isolate,
        )
    }
}

impl<CppType: Copy> New for CppGCManagedPtr<CppType> {
    #[inline(always)]
    unsafe fn new() -> Self { CppGCManagedPtr::<CppType>::new() }
}

impl<CppType: Copy> NewWithZone<Ptr<CppGCManagedPtr<CppType>>, false, (), (), (), false> for CppGCManagedPtr<CppType> {
    #[inline(always)]
    unsafe fn new(other: Ptr<CppGCManagedPtr<CppType>>) -> Self { CppGCManagedPtr::<CppType>::new_move(other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged<CppType> {
    pub _empty: u8,
    pub _of: PhantomData<CppType>,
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
    pub prev: Ptr<ManagedPtrDestructor>,
    pub next: Ptr<ManagedPtrDestructor>,
    pub shared_ptr_ptr: Ptr<rt::c_void>,
    pub destructor: Option<unsafe fn(*mut rt::c_void)>,
    pub shared: SharedFlag,
    pub global_handle_location: Ptr<usize>,
}

rt::derives!(ManagedPtrDestructor, base: ManagedResource);

impl ManagedPtrDestructor {
    #[inline]
    pub unsafe fn destroy(&self) { self.base.p().cast::<ExternalMemoryAccounter>().destroy(); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(
        estimated_size: usize,
        shared_ptr_ptr: Ptr<rt::c_void>,
        destructor: Option<unsafe fn(*mut rt::c_void)>,
        shared: SharedFlag,
    ) -> Self {
        Self {
            base: ManagedResource::new(),
            estimated_size,
            prev: Ptr::null(),
            next: Ptr::null(),
            shared_ptr_ptr,
            destructor,
            shared,
            global_handle_location: Ptr::null(),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn managed_object_finalizer_plain(p0: *const WeakCallbackInfo<(), rt::c_void>) {
    managed_object_finalizer(Ptr::new(p0))
}

/// The use of {Managed<T>} is deprecated. Use {CppGCManaged<T>} instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed<CppType> {
    pub base: Foreign,
    pub _of: PhantomData<CppType>,
}

rt::derives!([CppType: Copy] Managed<CppType>, base: Foreign);

/// Exposes the underlying C++ object and keeps the ref counter incremented.
///
/// Usage examples:
///
///   managed1.ptr()->DoStuff();  // `Ptr` lives till end of full-expression
///
///   read_from(*managed2.ptr());  // ditto
///
///   Managed<T>::Ptr ptr = managed3.ptr();  // kept for multiple statements
///   read_from(*ptr);
///   write_to(ptr.raw());
///
/// Note: it's generally unsafe to dereference the raw pointer after the `Ptr`
/// went out of scope and GC happened.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedPtr<CppType> {
    pub ptr: shared_ptr<CppType>,
    pub _of: PhantomData<CppType>,
}

impl<CppType: Copy> ManagedPtr<CppType> {
    #[inline(always)]
    pub unsafe fn arrow(&self) -> Ptr<CppType> { self.ptr.get() }

    #[inline(always)]
    pub unsafe fn deref(&self) -> Ptr<CppType> { self.ptr.deref() }

    #[inline(always)]
    pub unsafe fn raw(&self) -> Ptr<CppType> { self.ptr.get() }

    /// Only use these when necessary, since unlike `std::shared_ptr` the `Ptr`
    /// class uses "lifetimebound" annotations for static analysis.
    #[inline(always)]
    pub unsafe fn as_shared_ptr(&self) -> shared_ptr<CppType> { shared_ptr::new_copy(self.ptr) }

    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr<CppType>) -> Self {
        let _ptr = rt::guard(ptr.p());
        Self { ptr: shared_ptr::new_move(ptr.p()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.ptr.destroy(); }
}

impl ManagedPtr<Collator> {
    #[inline(always)]
    pub unsafe fn eq(&self, p1: Ptr<rt::c_void>) -> bool { eq_value_ptrrtcvoid(self.ptr, Ptr::null()) }
}

impl<CppType: Copy> rt::Destroy for ManagedPtr<CppType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ManagedPtr<CppType>) { ManagedPtr::<CppType>::destroy(&*this) }
}

impl<CppType: Copy> Managed<CppType> {
    /// Get a raw pointer to the C++ object. The returned pointer is only valid as
    /// long as no GC happens; prefer `ptr()` unless on performance-critical code
    /// paths.
    #[inline(always)]
    pub unsafe fn raw<const N: u16>(&self, no_gc: DisallowGarbageCollection) -> Ptr<CppType> {
        Self::get_shared_ptr_ptr(self.get_destructor::<N>()).get()
    }

    /// Get the wrapper that exposes access to the C++ object.
    ///
    /// The wrapper keeps the ref counter incremented, guaranteeing that the C++
    /// object stays alive even if our Foreign gets corrupted by an in-sandbox
    /// corruption and collected by GC.
    #[inline(always)]
    pub unsafe fn ptr(&self) -> ManagedPtr<CppType> {
        ManagedPtr::new(shared_ptr::new_copy(*Self::get_shared_ptr_ptr(
            self.get_destructor::<{ WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG }>(),
        )))
    }

    /// Internally this {Foreign} object stores a pointer to a
    /// ManagedPtrDestructor, which again stores the std::shared_ptr.
    #[inline]
    pub unsafe fn get_destructor<const N: u16>(&self) -> Ptr<ManagedPtrDestructor> {
        Ptr::new(self.foreign_address::<N>() as *mut ManagedPtrDestructor)
    }

    #[inline]
    pub unsafe fn get_shared_ptr_ptr(destructor: Ptr<ManagedPtrDestructor>) -> Ptr<shared_ptr<CppType>> {
        destructor.shared_ptr_ptr.cast()
    }
}

impl Managed<BreakIterator> {
    #[inline(always)]
    pub unsafe fn ptr_break_iterator(&self) -> ManagedPtr<BreakIterator> {
        ManagedPtr::new(shared_ptr::new_copy(*Self::get_shared_ptr_ptr(
            self.get_destructor::<{ ICU_BREAK_ITERATOR_TAG }>(),
        )))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Create a {Managed>} from an existing {std::shared_ptr} or {std::unique_ptr}
    /// (which will automatically convert to a {std::shared_ptr}).
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<BreakIterator>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<BreakIterator>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<BreakIterator>>()).cast::<shared_ptr<BreakIterator>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_break_iterator),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<BreakIterator>>>::from_handle(cast::<
            Managed<BreakIterator>,
            Foreign,
            _,
            Handle_2<Managed<BreakIterator>>,
        >(isolate.factory().new_foreign::<{
            ICU_BREAK_ITERATOR_TAG
        }>(
            destructor.raw() as usize,
            allocation_type,
        )));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl Managed<Collator> {
    #[inline(always)]
    pub unsafe fn ptr_collator(&self) -> ManagedPtr<Collator> {
        ManagedPtr::new(shared_ptr::new_copy(*Self::get_shared_ptr_ptr(self.get_destructor::<{ ICU_COLLATOR_TAG }>())))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<Collator>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<Collator>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<Collator>>()).cast::<shared_ptr<Collator>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_collator),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<Collator>>>::from_handle(cast::<
            Managed<Collator>,
            Foreign,
            _,
            Handle_2<Managed<Collator>>,
        >(
            isolate.factory().new_foreign::<{ ICU_COLLATOR_TAG }>(destructor.raw() as usize, allocation_type),
        ));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl Managed<ListFormatter> {
    #[inline(always)]
    pub unsafe fn ptr_list_formatter(&self) -> ManagedPtr<ListFormatter> {
        ManagedPtr::new(shared_ptr::new_copy(*Self::get_shared_ptr_ptr(
            self.get_destructor::<{ ICU_LIST_FORMATTER_TAG }>(),
        )))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<ListFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<ListFormatter>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<ListFormatter>>()).cast::<shared_ptr<ListFormatter>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_list_formatter),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<ListFormatter>>>::from_handle(cast::<
            Managed<ListFormatter>,
            Foreign,
            _,
            Handle_2<Managed<ListFormatter>>,
        >(isolate.factory().new_foreign::<{
            ICU_LIST_FORMATTER_TAG
        }>(
            destructor.raw() as usize,
            allocation_type,
        )));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl Managed<Locale> {
    #[inline(always)]
    pub unsafe fn ptr_locale(&self) -> ManagedPtr<Locale> {
        ManagedPtr::new(shared_ptr::new_copy(*Self::get_shared_ptr_ptr(self.get_destructor::<{ ICU_LOCALE_TAG }>())))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<Locale>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<Locale>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<Locale>>()).cast::<shared_ptr<Locale>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_locale),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle =
            <DirectHandle<Managed<Locale>>>::from_handle(
                cast::<Managed<Locale>, Foreign, _, Handle_2<Managed<Locale>>>(
                    isolate.factory().new_foreign::<{ ICU_LOCALE_TAG }>(destructor.raw() as usize, allocation_type),
                ),
            );
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl Managed<RelativeDateTimeFormatter> {
    #[inline(always)]
    pub unsafe fn ptr_relative_date_time_formatter(&self) -> ManagedPtr<RelativeDateTimeFormatter> {
        ManagedPtr::new(shared_ptr::new_copy(*Self::get_shared_ptr_ptr(
            self.get_destructor::<{ ICU_RELATIVE_DATE_TIME_FORMATTER_TAG }>(),
        )))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<RelativeDateTimeFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<RelativeDateTimeFormatter>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<RelativeDateTimeFormatter>>())
                        .cast::<shared_ptr<RelativeDateTimeFormatter>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_relative_date_time_formatter),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<RelativeDateTimeFormatter>>>::from_handle(cast::<
            Managed<RelativeDateTimeFormatter>,
            Foreign,
            _,
            Handle_2<Managed<RelativeDateTimeFormatter>>,
        >(
            isolate
                .factory()
                .new_foreign::<{ ICU_RELATIVE_DATE_TIME_FORMATTER_TAG }>(destructor.raw() as usize, allocation_type),
        ));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl Managed<SimpleDateFormat> {
    #[inline(always)]
    pub unsafe fn ptr_simple_date_format(&self) -> ManagedPtr<SimpleDateFormat> {
        ManagedPtr::new(shared_ptr::new_copy(*Self::get_shared_ptr_ptr(
            self.get_destructor::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(),
        )))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<SimpleDateFormat>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<SimpleDateFormat>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<SimpleDateFormat>>()).cast::<shared_ptr<SimpleDateFormat>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_simple_date_format),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<SimpleDateFormat>>>::from_handle(cast::<
            Managed<SimpleDateFormat>,
            Foreign,
            _,
            Handle_2<Managed<SimpleDateFormat>>,
        >(
            isolate.factory().new_foreign::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(destructor.raw() as usize, allocation_type),
        ));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl Managed<LocalizedNumberFormatter> {
    #[inline(always)]
    pub unsafe fn ptr_localized_number_formatter(&self) -> ManagedPtr<LocalizedNumberFormatter> {
        ManagedPtr::new(shared_ptr::new_copy(*Self::get_shared_ptr_ptr(
            self.get_destructor::<{ ICU_LOCALIZED_NUMBER_FORMATTER_TAG }>(),
        )))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<LocalizedNumberFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<LocalizedNumberFormatter>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<LocalizedNumberFormatter>>())
                        .cast::<shared_ptr<LocalizedNumberFormatter>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_localized_number_formatter),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<LocalizedNumberFormatter>>>::from_handle(cast::<
            Managed<LocalizedNumberFormatter>,
            Foreign,
            _,
            Handle_2<Managed<LocalizedNumberFormatter>>,
        >(
            isolate
                .factory()
                .new_foreign::<{ ICU_LOCALIZED_NUMBER_FORMATTER_TAG }>(destructor.raw() as usize, allocation_type),
        ));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

/// {TrustedManaged<T>} is semantically equivalent to {Managed<T>}, but lives in
/// the trusted space. It is thus based on {TrustedForeign} instead of {Foreign}
/// and does not need any tagging.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedManaged<CppType> {
    pub base: TrustedForeign,
    pub _of: PhantomData<CppType>,
}

rt::derives!([CppType: Copy] TrustedManaged<CppType>, base: TrustedForeign);

impl<CppType: Copy> TrustedManaged<CppType> {
    /// Get a raw pointer to the C++ object. The returned pointer is only valid as
    /// long as no GC happens.
    #[inline(always)]
    pub unsafe fn raw(&self, no_gc: DisallowGarbageCollection) -> Ptr<CppType> { self.get_shared_ptr_ptr().get() }

    /// Get a raw pointer to the C++ object without a DisallowGarbageCollection
    /// scope. The caller must ensure that the TrustedManaged object stays alive
    /// while the returned pointer is in use.
    #[inline(always)]
    pub unsafe fn unsafe_raw(&self) -> Ptr<CppType> { self.get_shared_ptr_ptr().get() }

    /// Internally the {TrustedForeign} stores a pointer to the
    /// {std::shared_ptr<CppType>}.
    #[inline]
    pub unsafe fn get_shared_ptr_ptr(&self) -> Ptr<shared_ptr<CppType>> {
        let destructor = Ptr::new(self.foreign_address() as *mut ManagedPtrDestructor);
        destructor.shared_ptr_ptr.cast()
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_break_iterator(p0: *mut rt::c_void) { destructor::<BreakIterator>(Ptr::new(p0)) }

// Include the non-inl header before the rest of the headers.

/// Called by either isolate shutdown or the {managed_object_finalizer} in order
/// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn destructor<CppType: Copy>(ptr: Ptr<rt::c_void>) {
    let shared_ptr_ptr = ptr.cast::<shared_ptr<CppType>>();
    if !shared_ptr_ptr.is_null() {
        shared_ptr_ptr.destroy();
        rt::operator_delete(shared_ptr_ptr.cast::<rt::c_void>());
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_collator(p0: *mut rt::c_void) { destructor::<Collator>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_date_interval_format(p0: *mut rt::c_void) {
    destructor::<DateIntervalFormat>(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_list_formatter(p0: *mut rt::c_void) { destructor::<ListFormatter>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_locale(p0: *mut rt::c_void) { destructor::<Locale>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_relative_date_time_formatter(p0: *mut rt::c_void) {
    destructor::<RelativeDateTimeFormatter>(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_simple_date_format(p0: *mut rt::c_void) { destructor::<SimpleDateFormat>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_localized_number_formatter(p0: *mut rt::c_void) {
    destructor::<LocalizedNumberFormatter>(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_duration(p0: *mut rt::c_void) { destructor::<Duration>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_instant(p0: *mut rt::c_void) { destructor::<Instant>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_plain_date(p0: *mut rt::c_void) { destructor::<PlainDate>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_plain_date_time(p0: *mut rt::c_void) { destructor::<PlainDateTime>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_plain_month_day(p0: *mut rt::c_void) { destructor::<PlainMonthDay>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_plain_time(p0: *mut rt::c_void) { destructor::<PlainTime>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_plain_year_month(p0: *mut rt::c_void) { destructor::<PlainYearMonth>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_zoned_date_time(p0: *mut rt::c_void) { destructor::<ZonedDateTime>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_wasm_streaming(p0: *mut rt::c_void) { destructor::<WasmStreaming>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_code_cache_for_testing(p0: *mut rt::c_void) {
    destructor::<CodeCacheForTesting>(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_backing_store(p0: *mut rt::c_void) { destructor::<BackingStore>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_display_names_internal(p0: *mut rt::c_void) {
    destructor::<DisplayNamesInternal>(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_futex_managed_object_wait_list(p0: *mut rt::c_void) {
    destructor::<FutexManagedObjectWaitList>(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_icu_break_iterator_with_text(p0: *mut rt::c_void) {
    destructor::<IcuBreakIteratorWithText>(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_plural_rules_internal(p0: *mut rt::c_void) {
    destructor::<PluralRulesInternal>(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_wasm_dispatch_table_data(p0: *mut rt::c_void) {
    destructor::<WasmDispatchTableData>(Ptr::new(p0))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn destructor_plain_native_module(p0: *mut rt::c_void) { destructor::<NativeModule>(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
impl Managed<DateIntervalFormat> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<DateIntervalFormat>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<DateIntervalFormat>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<DateIntervalFormat>>())
                        .cast::<shared_ptr<DateIntervalFormat>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_date_interval_format),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<DateIntervalFormat>>>::from_handle(cast::<
            Managed<DateIntervalFormat>,
            Foreign,
            _,
            Handle_2<Managed<DateIntervalFormat>>,
        >(
            isolate
                .factory()
                .new_foreign::<{ ICU_DATE_INTERVAL_FORMAT_TAG }>(destructor.raw() as usize, allocation_type),
        ));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Managed<FutexManagedObjectWaitList> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<FutexManagedObjectWaitList>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<FutexManagedObjectWaitList>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<FutexManagedObjectWaitList>>())
                        .cast::<shared_ptr<FutexManagedObjectWaitList>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_futex_managed_object_wait_list),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<FutexManagedObjectWaitList>>>::from_handle(cast::<
            Managed<FutexManagedObjectWaitList>,
            Foreign,
            _,
            Handle_2<Managed<FutexManagedObjectWaitList>>,
        >(
            isolate
                .factory()
                .new_foreign::<{ WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG }>(destructor.raw() as usize, allocation_type),
        ));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TrustedManaged<BackingStore> {
    /// Create a {Managed<CppType>} from an existing {std::shared_ptr} or
    /// {std::unique_ptr} (which will implicitly convert to {std::shared_ptr}).
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<BackingStore>,
    ) -> DirectHandle<TrustedManaged<BackingStore>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<BackingStore>>()).cast::<shared_ptr<BackingStore>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_backing_store),
                SharedFlag::new(false),
            ),
        );
        destructor.base.p().cast::<ExternalMemoryAccounter>().increase(isolate.cast(), estimated_size);
        let handle = <DirectHandle<TrustedManaged<BackingStore>>>::from_handle(trusted_cast::<
            TrustedManaged<BackingStore>,
            TrustedForeign,
            _,
            Handle_2<TrustedManaged<BackingStore>>,
        >(
            isolate.factory().new_trusted_foreign(destructor.raw() as usize),
        ));
        let global_handle =
            isolate.global_handles().create_object(cast::<Object, TrustedManaged<BackingStore>, _, _>(handle.deref()));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TrustedManaged<WasmDispatchTableData> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<WasmDispatchTableData>,
    ) -> DirectHandle<TrustedManaged<WasmDispatchTableData>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<WasmDispatchTableData>>())
                        .cast::<shared_ptr<WasmDispatchTableData>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_wasm_dispatch_table_data),
                SharedFlag::new(false),
            ),
        );
        destructor.base.p().cast::<ExternalMemoryAccounter>().increase(isolate.cast(), estimated_size);
        let handle = <DirectHandle<TrustedManaged<WasmDispatchTableData>>>::from_handle(trusted_cast::<
            TrustedManaged<WasmDispatchTableData>,
            TrustedForeign,
            _,
            Handle_2<TrustedManaged<WasmDispatchTableData>>,
        >(
            isolate.factory().new_trusted_foreign(destructor.raw() as usize),
        ));
        let global_handle =
            isolate
                .global_handles()
                .create_object(cast::<Object, TrustedManaged<WasmDispatchTableData>, _, _>(handle.deref()));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TrustedManaged<NativeModule> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<NativeModule>,
    ) -> DirectHandle<TrustedManaged<NativeModule>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<NativeModule>>()).cast::<shared_ptr<NativeModule>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_native_module),
                SharedFlag::new(false),
            ),
        );
        destructor.base.p().cast::<ExternalMemoryAccounter>().increase(isolate.cast(), estimated_size);
        let handle = <DirectHandle<TrustedManaged<NativeModule>>>::from_handle(trusted_cast::<
            TrustedManaged<NativeModule>,
            TrustedForeign,
            _,
            Handle_2<TrustedManaged<NativeModule>>,
        >(
            isolate.factory().new_trusted_foreign(destructor.raw() as usize),
        ));
        let global_handle =
            isolate.global_handles().create_object(cast::<Object, TrustedManaged<NativeModule>, _, _>(handle.deref()));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl CppGCManagedBase {
    #[inline]
    pub unsafe fn get_wrapper(&self) -> Ptr<CppGCManagedWrapper> {
        Ptr::new(self.read_cpp_heap_pointer_field_with_tag_range(
            offset_of!(Self, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate::Isolate::Current()),
            CppHeapPointerTagRange::new(CPP_GC_MANAGED_TAG),
        ) as *mut CppGCManagedWrapper)
    }

    #[inline]
    pub unsafe fn estimated_size(&self) -> usize { self.get_wrapper().estimated_size() }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<Duration> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<Duration>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<Duration>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<Duration>>()).cast::<shared_ptr<Duration>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_2_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_duration),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(cast::<CppGCManaged<Duration>, CppGCManagedBase, _, Tagged<CppGCManaged<Duration>>>(raw), isolate)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<Instant> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<Instant>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<Instant>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<Instant>>()).cast::<shared_ptr<Instant>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_instant),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(cast::<CppGCManaged<Instant>, CppGCManagedBase, _, Tagged<CppGCManaged<Instant>>>(raw), isolate)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<PlainDate> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainDate>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<PlainDate>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainDate>>()).cast::<shared_ptr<PlainDate>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_3_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_plain_date),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(cast::<CppGCManaged<PlainDate>, CppGCManagedBase, _, Tagged<CppGCManaged<PlainDate>>>(raw), isolate)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<PlainDateTime> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainDateTime>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<PlainDateTime>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainDateTime>>()).cast::<shared_ptr<PlainDateTime>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_4_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_plain_date_time),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<PlainDateTime>, CppGCManagedBase, _, Tagged<CppGCManaged<PlainDateTime>>>(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<PlainMonthDay> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainMonthDay>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<PlainMonthDay>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainMonthDay>>()).cast::<shared_ptr<PlainMonthDay>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_5_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_plain_month_day),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<PlainMonthDay>, CppGCManagedBase, _, Tagged<CppGCManaged<PlainMonthDay>>>(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<PlainTime> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainTime>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<PlainTime>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainTime>>()).cast::<shared_ptr<PlainTime>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_6_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_plain_time),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(cast::<CppGCManaged<PlainTime>, CppGCManagedBase, _, Tagged<CppGCManaged<PlainTime>>>(raw), isolate)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<PlainYearMonth> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainYearMonth>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<PlainYearMonth>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainYearMonth>>()).cast::<shared_ptr<PlainYearMonth>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_7_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_plain_year_month),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<PlainYearMonth>, CppGCManagedBase, _, Tagged<CppGCManaged<PlainYearMonth>>>(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<ZonedDateTime> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<ZonedDateTime>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<ZonedDateTime>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<ZonedDateTime>>()).cast::<shared_ptr<ZonedDateTime>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_8_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_zoned_date_time),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<ZonedDateTime>, CppGCManagedBase, _, Tagged<CppGCManaged<ZonedDateTime>>>(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<WasmStreaming> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<WasmStreaming>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<WasmStreaming>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<WasmStreaming>>()).cast::<shared_ptr<WasmStreaming>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_WASM_STREAMING_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_wasm_streaming),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<WasmStreaming>, CppGCManagedBase, _, Tagged<CppGCManaged<WasmStreaming>>>(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<CodeCacheForTesting> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<CodeCacheForTesting>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<CodeCacheForTesting>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<CodeCacheForTesting>>()).cast::<shared_ptr<CodeCacheForTesting>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_CODE_CACHE_FOR_TESTING_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_code_cache_for_testing),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<CodeCacheForTesting>, CppGCManagedBase, _, Tagged<CppGCManaged<CodeCacheForTesting>>>(
                raw,
            ),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<DisplayNamesInternal> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<DisplayNamesInternal>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<DisplayNamesInternal>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<DisplayNamesInternal>>()).cast::<shared_ptr<DisplayNamesInternal>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_DISPLAY_NAMES_INTERNAL_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_display_names_internal),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<DisplayNamesInternal>, CppGCManagedBase, _, Tagged<CppGCManaged<DisplayNamesInternal>>>(
                raw,
            ),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<IcuBreakIteratorWithText> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<IcuBreakIteratorWithText>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<IcuBreakIteratorWithText>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<IcuBreakIteratorWithText>>())
                .cast::<shared_ptr<IcuBreakIteratorWithText>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_ICU_BREAK_ITERATOR_WITH_TEXT_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_icu_break_iterator_with_text),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<
                CppGCManaged<IcuBreakIteratorWithText>,
                CppGCManagedBase,
                _,
                Tagged<CppGCManaged<IcuBreakIteratorWithText>>,
            >(raw),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<PluralRulesInternal> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PluralRulesInternal>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<PluralRulesInternal>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PluralRulesInternal>>()).cast::<shared_ptr<PluralRulesInternal>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_PLURAL_RULES_INTERNAL_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_plural_rules_internal),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<PluralRulesInternal>, CppGCManagedBase, _, Tagged<CppGCManaged<PluralRulesInternal>>>(
                raw,
            ),
            isolate,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CppGCManaged<NativeModule> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<NativeModule>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<NativeModule>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<NativeModule>>()).cast::<shared_ptr<NativeModule>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_NATIVE_MODULE_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_native_module),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<NativeModule>, CppGCManagedBase, _, Tagged<CppGCManaged<NativeModule>>>(raw),
            isolate,
        )
    }
}

impl<CppType: Copy> CppGCManaged<CppType> {
    #[inline]
    pub unsafe fn ptr<const N: u32>(&self) -> CppGCManagedPtr<CppType> { CppGCManagedPtr::with_ptr(self.get::<N>()) }

    #[inline]
    pub unsafe fn raw<const N: u32>(&self, no_gc: DisallowGarbageCollection) -> Ptr<CppType> {
        self.get_shared_ptr::<N>().get()
    }

    #[inline]
    pub unsafe fn get<const N: u32>(&self) -> shared_ptr<CppType> { shared_ptr::new_copy(*self.get_shared_ptr::<N>()) }

    #[inline]
    pub unsafe fn get_shared_ptr<const N: u32>(&self) -> Ptr<shared_ptr<CppType>> {
        let wrapper = self.get_wrapper();
        let _cmp = wrapper.type_id() == ManagedTypeId::from_raw(N);
        rt::check!(_cmp, v8_fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        wrapper.shared_ptr_ptr().cast()
    }

    pub unsafe fn set_managed_object<const N: u32>(
        &self,
        mut new_managed: shared_ptr<CppType>,
        isolate: Ptr<isolate::Isolate>,
        new_estimated_size: usize,
    ) {
        let _new_managed = rt::guard(new_managed.p());
        let wrapper = self.get_wrapper();
        let new_managed_2 = new_managed.p();
        self.get_shared_ptr::<N>().assign_move(new_managed_2);
        wrapper.update_estimated_size(new_estimated_size, isolate);
    }
}

#[cfg(not(feature = "libv8.so"))]
/// Called by the GC in its second pass when a Managed<CppType> is
/// garbage collected.
pub unsafe fn managed_object_finalizer_second_pass(data: Ptr<WeakCallbackInfo<(), rt::c_void>>) {
    let destructor = data.get_parameter().cast::<ManagedPtrDestructor>();
    let isolate = data.get_isolate().cast::<isolate::Isolate>();
    isolate.unregister_managed_ptr_destructor(destructor);
    rt::known(destructor.destructor)(destructor.shared_ptr_ptr.raw());
    let accounter_isolate: Ptr<isolate::Isolate> =
        if *destructor.shared.to_ref() { isolate.shared_space_isolate() } else { isolate };
    destructor.base.p().cast::<ExternalMemoryAccounter>().decrease(accounter_isolate.cast(), destructor.estimated_size);
    destructor.zap_external_pointer_table_entry();
    if !destructor.is_null() {
        destructor.destroy();
        Malloced::operator_delete(destructor.cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn managed_object_finalizer_second_pass_plain(p0: *const WeakCallbackInfo<(), rt::c_void>) {
    managed_object_finalizer_second_pass(Ptr::new(p0))
}

impl ManagedPtrDestructor {
    pub unsafe fn update_estimated_size(&self, new_estimated_size: usize, isolate: Ptr<isolate::Isolate>) {
        if self.estimated_size == new_estimated_size {
            return;
        }
        let v8_isolate = isolate.cast::<Isolate>();
        if self.estimated_size < new_estimated_size {
            self.base
                .p()
                .cast::<ExternalMemoryAccounter>()
                .increase(v8_isolate, new_estimated_size.wrapping_sub(self.estimated_size));
        } else {
            self.base
                .p()
                .cast::<ExternalMemoryAccounter>()
                .decrease(v8_isolate, self.estimated_size.wrapping_sub(new_estimated_size));
        }
        self.m().estimated_size = new_estimated_size;
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn managed_object_finalizer(data: Ptr<WeakCallbackInfo<(), rt::c_void>>) {
    let destructor = data.get_parameter().cast::<ManagedPtrDestructor>();
    GlobalHandles::destroy_with_location(destructor.global_handle_location);
    // We need to do the main work as a second pass callback because
    // it can trigger garbage collection. The first pass callbacks
    // are not allowed to invoke V8 API.
    data.set_second_pass_callback(Some(managed_object_finalizer_second_pass_plain));
}

impl CppGCManagedWrapper {
    pub unsafe fn update_estimated_size(&self, new_estimated_size: usize, isolate: Ptr<isolate::Isolate>) {
        if self.estimated_size == new_estimated_size {
            return;
        }
        let v8_isolate = isolate.cast::<Isolate>();
        if self.estimated_size < new_estimated_size {
            self.type_id
                .p()
                .cast::<ExternalMemoryAccounter>()
                .increase(v8_isolate, new_estimated_size.wrapping_sub(self.estimated_size));
        } else {
            self.type_id
                .p()
                .cast::<ExternalMemoryAccounter>()
                .decrease(v8_isolate, self.estimated_size.wrapping_sub(new_estimated_size));
        }
        self.m().estimated_size = new_estimated_size;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/managed.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
