// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/allocation.cc, src/utils/allocation.h

use std::ptr;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_maybe::New;
use crate::include::v8_platform::{
    PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission, VirtualAddressSpace,
};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::{page_allocator, virtual_address_space};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, PageFreeingMode, PageInitializationMode};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::base::macros::{aligned_address, is_aligned, round_down_usize, round_up_usize};
use crate::src::base::platform::memory;
use crate::src::base::platform::memory::{AllocationResult, aligned_alloc, calloc, free, malloc_plain};
use crate::src::codegen::machine_type::MachineType;
use crate::src::copies::base::platform::memory::allocate_at_least;
use crate::src::copies::lib::memory::make_unique_bounded_page_allocator;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::utils::memcopy::mem_copy;
use rt::{Place as _, Ptr, Text as _};

// This file defines memory allocation functions. If a first attempt at an
// allocation fails, these functions call back into the embedder, then attempt
// the allocation a second time. The embedder callback must not reenter V8.

/// Superclass for classes managed with new & delete.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Malloced {
    pub _empty: u8,
}

pub unsafe fn new_array<T: Copy>(size: usize) -> Ptr<T> {
    let mut result = rt::operator_new_array_nothrow(rt::array_size::<T>(size, 0)).cast::<T>();
    if result.is_null() {
        on_critical_memory_pressure();
        result = rt::operator_new_array_nothrow(rt::array_size::<T>(size, 0)).cast();
        if result.is_null() {
            V8::fatal_process_out_of_memory(Ptr::null(), c"NewArray".p(), NO_OOM_DETAILS.p());
        }
    }
    result
}

pub unsafe fn new_array_machine_type(size: usize) -> Ptr<MachineType> {
    let p = rt::operator_new_array_nothrow(rt::array_size::<MachineType>(size, 0)).cast::<MachineType>();
    if !p.is_null() {
        rt::construct_array(p, size, |e_2| *e_2.m() = MachineType::new());
    }
    let mut result = p;
    if result.is_null() {
        on_critical_memory_pressure();
        let p_2 = rt::operator_new_array_nothrow(rt::array_size::<MachineType>(size, 0)).cast::<MachineType>();
        if !p_2.is_null() {
            rt::construct_array(p_2, size, |e_4| *e_4.m() = MachineType::new());
        }
        result = p_2;
        if result.is_null() {
            V8::fatal_process_out_of_memory(Ptr::null(), c"NewArray".p(), NO_OOM_DETAILS.p());
        }
    }
    result
}

pub unsafe fn new_array_with_default_val(size: usize, default_val: MachineType) -> Ptr<MachineType> {
    let result = new_array::<u8>(size_of::<MachineType>().wrapping_mul(size)).cast::<MachineType>();
    for i in 0..size {
        *result.add(i).m() = default_val;
    }
    result
}

pub unsafe fn delete_array<T: Copy>(array: Ptr<T>) {
    if !array.is_null() {
        rt::operator_delete_array(array.cast::<rt::c_void>());
    }
}

/// Allocation policy for allocating in the C free store using malloc
/// and free. Used as the default policy for lists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeStoreAllocationPolicy {
    pub _empty: u8,
}

impl FreeStoreAllocationPolicy {
    #[inline(always)]
    pub unsafe fn allocate_array(&self, length: usize) -> Ptr<usize> {
        Malloced::operator_new(length.wrapping_mul(size_of::<usize>())).cast()
    }

    #[inline(always)]
    pub unsafe fn delete_array(&self, p: Ptr<usize>, length: usize) { Malloced::operator_delete(p.cast()); }
}

/// Returns the appropriate page allocator to use for ArrayBuffer backing
/// stores. If the sandbox is enabled, these must be allocated inside the
/// sandbox and so this will be the SandboxPageAllocator. Otherwise it will be
/// the PlatformPageAllocator.
#[inline]
pub unsafe fn get_array_buffer_page_allocator() -> Ptr<PageAllocator> { get_sandbox_page_allocator() }

#[inline]
pub unsafe fn set_permissions(
    page_allocator: Ptr<PageAllocator>,
    address: usize,
    size: usize,
    access: PageAllocatorPermission,
) -> bool {
    set_permissions_void(page_allocator, Ptr::new(address as *mut rt::c_void), size, access)
}

/// Defines whether the address space reservation is going to be used for
/// allocating executable pages.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JitPermission {
    NoJit,
    MapAsJittable,
}

/// Represents and controls an area of reserved memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualMemory {
    /// Page allocator that controls the virtual memory.
    pub page_allocator: Ptr<PageAllocator>,
    pub region: AddressRegion,
}

impl VirtualMemory {
    /// Construct a virtual memory by assigning it some already mapped address
    /// and size.
    #[inline]
    // DCHECK_NOT_NULL(page_allocator);
    // DCHECK(is_aligned(address, page_allocator->allocate_page_size()));
    // DCHECK(is_aligned(size, page_allocator->commit_page_size()));
    pub unsafe fn new(page_allocator: Ptr<PageAllocator>, address: usize, size: usize) -> Self {
        Self { page_allocator, region: AddressRegion::with_address(address, size) }
    }

    /// Move constructor.
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().page_allocator = Ptr::null();
        self.m().region = AddressRegion::new();
        self.assign_move(other);
    }

    /// Move assignment operator.
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        rt::dcheck!(!self.is_reserved());
        self.m().page_allocator = other.page_allocator;
        self.m().region = other.region;
        other.reset();
        self.p()
    }

    /// Returns whether the memory has been reserved.
    #[inline]
    pub unsafe fn is_reserved(&self) -> bool { self.region.begin() != NULL_ADDRESS }

    #[inline]
    pub unsafe fn region(&self) -> Ptr<AddressRegion> { self.region.p() }

    /// Returns the start address of the reserved memory.
    /// If the memory was reserved with an alignment, this address is not
    /// necessarily aligned. The user might need to round it up to a multiple of
    /// the alignment to get the start of the aligned block.
    #[inline]
    // DCHECK(is_reserved());
    pub unsafe fn address(&self) -> usize { self.region.begin() }

    #[inline]
    // DCHECK(is_reserved());
    pub unsafe fn end(&self) -> usize { self.region.end() }

    /// Returns the size of the reserved memory. The returned value is only
    /// meaningful when is_reserved() returns true.
    /// If the memory was reserved with an alignment, this size may be larger
    /// than the requested size.
    #[inline]
    pub unsafe fn size(&self) -> usize { self.region.size() }

    #[inline]
    pub unsafe fn in_vm(&self, address: usize, size: usize) -> bool { self.region.contains_with_size(address, size) }
}

impl rt::Destroy for VirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut VirtualMemory) { VirtualMemory::destroy(&*this) }
}

/// Represents a VirtualMemory reservation along with a BoundedPageAllocator that
/// can be used to allocate within the reservation.
///
/// Virtual memory cages are used for the pointer compression cage, the code
/// ranges (on platforms that require code ranges), and trusted ranges (when the
/// sandbox is enabled). They are configurable via ReservationParams.
///
/// +-----------+------------ ~~~ --+- ~~~ -+
/// |    ...    |   ...             |  ...  |
/// +-----------+------------ ~~~ --+- ~~~ -+
/// ^           ^
/// cage base   allocatable base
///
///             <------------------->
///               allocatable size
/// <------------------------------->
///              cage size
/// <--------------------------------------->
///            reservation size
///
/// - The reservation is made using ReservationParams::page_allocator.
/// - cage base is the start of the virtual memory reservation and the base
///   address of the cage.
/// - allocatable base is the cage base rounded up to the nearest
///   ReservationParams::page_size, and is the start of the allocatable area for
///   the BoundedPageAllocator.
/// - cage size is the size of the area from cage base to the end of the
///   allocatable area.
///
/// - The reservation size is configured by ReservationParams::reservation_size
///   but it might be actually bigger if we end up over-reserving the virtual
///   address space.
///
/// Additionally,
/// - The alignment of the cage base is configured by
///   ReservationParams::base_alignment.
/// - The page size of the BoundedPageAllocator is configured by
///   ReservationParams::page_size.
/// - A hint for the value of start can be passed by
///   ReservationParams::requested_start_hint and it must be aligned to
///   ReservationParams::base_alignment.
///
/// The configuration is subject to the following alignment requirements.
/// Below, allocate_page_size is short for
/// ReservationParams::page_allocator->allocate_page_size().
///
/// - The reservation size must be AllocatePageSize-aligned.
/// - If the base alignment is not ANY_BASE_ALIGNMENT then the base alignment
///   must be AllocatePageSize-aligned.
/// - The base alignment may be ANY_BASE_ALIGNMENT to denote any alignment is
///   acceptable. In this case the base bias size does not need to be aligned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualMemoryCage {
    pub vptr: Ptr<rt::Table>,
    pub base: usize,
    pub size: usize,
    pub page_allocator: unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>>,
    pub reservation: VirtualMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReservationParams {
    /// The allocator to use to reserve the virtual memory.
    pub page_allocator: Ptr<PageAllocator>,
    /// See diagram above.
    pub reservation_size: usize,
    pub base_alignment: usize,
    pub page_size: usize,
    pub requested_start_hint: usize,
    pub permissions: PageAllocatorPermission,
    pub page_initialization_mode: PageInitializationMode,
    pub page_freeing_mode: PageFreeingMode,
}

impl ReservationParams {
    pub const ANY_BASE_ALIGNMENT: usize = 1;
}

impl VirtualMemoryCage {
    #[inline]
    pub unsafe fn base(&self) -> usize { self.base }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size }

    #[inline]
    pub unsafe fn region(&self) -> AddressRegion { AddressRegion::with_address(self.base, self.size) }

    #[inline]
    pub unsafe fn page_allocator(&self) -> Ptr<BoundedPageAllocator> { self.page_allocator.get() }

    #[inline]
    pub unsafe fn reservation(&self) -> Ptr<VirtualMemory> { self.reservation.p() }

    #[inline]
    // DCHECK_EQ(base != NULL_ADDRESS, reservation.is_reserved());
    // DCHECK_EQ(base != NULL_ADDRESS, size != 0);
    pub unsafe fn is_reserved(&self) -> bool { self.reservation.is_reserved() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualMemoryCageVtable {
    pub destroy: unsafe fn(*mut VirtualMemoryCage),
    pub delete: unsafe fn(*mut VirtualMemoryCage),
}

impl rt::Destroy for VirtualMemoryCage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VirtualMemoryCage) { VirtualMemoryCage::destroy(&*this) }
}

pub static VIRTUAL_MEMORY_CAGE_VTABLE: rt::Const<(rt::VTable<VirtualMemoryCageVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: VirtualMemoryCageVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorInitializer {
    pub page_allocator: Ptr<PageAllocator>,
}

#[cfg(not(feature = "libv8.so"))]
impl PageAllocatorInitializer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { page_allocator: V8::get_current_platform().dyn_get_page_allocator() };
        if this.page_allocator.is_null() {
            if DEFAULT_PAGE_ALLOCATOR_GUARD.begin() {
                DEFAULT_PAGE_ALLOCATOR.p().construct_page_allocator();
                DEFAULT_PAGE_ALLOCATOR_GUARD.end();
            }
            this.page_allocator = DEFAULT_PAGE_ALLOCATOR.p().get().cast();
        }
        this
    }
}

pub static DEFAULT_PAGE_ALLOCATOR: rt::Global<LeakyObject<page_allocator::PageAllocator>> = rt::Global::zeroed();

pub static DEFAULT_PAGE_ALLOCATOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PageAllocatorInitializer {
    #[inline]
    pub unsafe fn page_allocator(self) -> Ptr<PageAllocator> { self.page_allocator }

    #[inline]
    pub unsafe fn set_page_allocator_for_testing(&self, allocator: Ptr<PageAllocator>) {
        self.m().page_allocator = allocator;
    }
}

rt::forward!(PageAllocatorInitializer as New: new() -> Self = Self::new);

pub unsafe fn get_page_allocator_initializer() -> Ptr<PageAllocatorInitializer> {
    if GET_PAGE_ALLOCATOR_INITIALIZER_OBJECT_GUARD.begin() {
        GET_PAGE_ALLOCATOR_INITIALIZER_OBJECT.p().construct();
        GET_PAGE_ALLOCATOR_INITIALIZER_OBJECT_GUARD.end();
    }
    GET_PAGE_ALLOCATOR_INITIALIZER_OBJECT.p().get()
}

pub static GET_PAGE_ALLOCATOR_INITIALIZER_OBJECT: rt::Global<LeakyObject<PageAllocatorInitializer>> =
    rt::Global::zeroed();

pub static GET_PAGE_ALLOCATOR_INITIALIZER_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// We will attempt allocation this many times. After each failure, we call
/// on_critical_memory_pressure to try to free some memory.
pub const ALLOCATION_TRIES: i32 = 2;

// DCHECK_NOT_NULL(get_page_allocator_initializer()->page_allocator());
pub unsafe fn get_platform_page_allocator() -> Ptr<PageAllocator> { get_page_allocator_initializer().page_allocator() }

pub unsafe fn get_platform_virtual_address_space() -> Ptr<VirtualAddressSpace> {
    if GET_PLATFORM_VIRTUAL_ADDRESS_SPACE_VAS_GUARD.begin() {
        GET_PLATFORM_VIRTUAL_ADDRESS_SPACE_VAS.p().construct_virtual_address_space();
        GET_PLATFORM_VIRTUAL_ADDRESS_SPACE_VAS_GUARD.end();
    }
    GET_PLATFORM_VIRTUAL_ADDRESS_SPACE_VAS.p().get().cast()
}

pub static GET_PLATFORM_VIRTUAL_ADDRESS_SPACE_VAS: rt::Global<LeakyObject<virtual_address_space::VirtualAddressSpace>> =
    rt::Global::zeroed();

pub static GET_PLATFORM_VIRTUAL_ADDRESS_SPACE_VAS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn get_sandbox_page_allocator() -> Ptr<PageAllocator> {
    check!(Sandbox::current().is_initialized(), c"Sandbox::current()->is_initialized()");
    Sandbox::current().page_allocator()
}

pub unsafe fn set_platform_page_allocator_for_testing(new_page_allocator: Ptr<PageAllocator>) -> Ptr<PageAllocator> {
    let old_page_allocator = get_platform_page_allocator();
    get_page_allocator_initializer().set_page_allocator_for_testing(new_page_allocator);
    old_page_allocator
}

impl Malloced {
    pub unsafe fn operator_new(size: usize) -> Ptr<rt::c_void> {
        let result = alloc_with_retry(size, Some(malloc_plain));
        if result.is_null() {
            V8::fatal_process_out_of_memory(Ptr::null(), c"Malloced operator new".p(), NO_OOM_DETAILS.p());
        }
        result
    }

    pub unsafe fn operator_delete(p: Ptr<rt::c_void>) { free(p); }
}

pub unsafe fn alloc_zero_filled(size: usize) -> Ptr<rt::c_void> {
    let result = alloc_with_retry(size, AllocZeroFilledClosure { _empty: 0 }.to_fn());
    if result.is_null() {
        V8::fatal_process_out_of_memory(Ptr::null(), c"AllocZeroFilled".p(), NO_OOM_DETAILS.p());
    }
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocZeroFilledClosure {
    pub _empty: u8,
}

impl AllocZeroFilledClosure {
    #[inline]
    pub unsafe fn __invoke(size: usize) -> Ptr<rt::c_void> { rt::zeroed!(Self).call(size) }

    pub unsafe fn __invoke_plain(p0: usize) -> *mut rt::c_void { Self::__invoke(p0).raw() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(usize) -> *mut rt::c_void> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, size: usize) -> Ptr<rt::c_void> { calloc(1, size) }
}

pub unsafe fn str_dup(str_: Ptr<i8>) -> Ptr<i8> {
    let length: usize = rt::strlen(str_);
    let result = new_array::<i8>(length.wrapping_add(1));
    mem_copy(result.cast(), str_.cast(), length);
    *result.add(length).m() = 0;
    result
}

pub unsafe fn str_n_dup(str_: Ptr<i8>, n: usize) -> Ptr<i8> {
    let mut length: usize = rt::strlen(str_);
    if n < length {
        length = n;
    }
    let result = new_array::<i8>(length.wrapping_add(1));
    mem_copy(result.cast(), str_.cast(), length);
    *result.add(length).m() = 0;
    result
}

/// Performs a malloc, with retry logic on failure. Returns nullptr on failure.
/// Call free to release memory allocated with this function.
pub unsafe fn alloc_with_retry(size: usize, malloc_fn: Option<unsafe fn(usize) -> *mut rt::c_void>) -> Ptr<rt::c_void> {
    let mut result: Ptr<rt::c_void> = Ptr::null();
    for _ in 0..ALLOCATION_TRIES {
        result = Ptr::new(rt::known(malloc_fn)(size));
        if !result.is_null() {
            break;
        }
        on_critical_memory_pressure();
    }
    result
}

/// Performs a malloc, with retry logic on failure. Returns nullptr on failure.
/// Call free to release memory allocated with this function.
pub unsafe fn alloc_at_least_with_retry(size: usize) -> AllocationResult<Ptr<rt::c_void>> {
    let mut result = AllocationResult::<Ptr<i8>> { ptr: Ptr::null(), count: 0 };
    for _ in 0..ALLOCATION_TRIES {
        result = allocate_at_least(size);
        if !result.ptr.is_null() {
            break;
        }
        on_critical_memory_pressure();
    }
    AllocationResult::<Ptr<rt::c_void>> { ptr: result.ptr.cast(), count: result.count }
}

pub unsafe fn aligned_alloc_with_retry(size: usize, alignment: usize) -> Ptr<rt::c_void> {
    let mut result: Ptr<rt::c_void> = Ptr::null();
    for _ in 0..ALLOCATION_TRIES {
        result = aligned_alloc(size, alignment);
        if !result.is_null() {
            return result;
        }
        on_critical_memory_pressure();
    }
    V8::fatal_process_out_of_memory(Ptr::null(), c"AlignedAlloc".p(), NO_OOM_DETAILS.p())
}

pub unsafe fn aligned_free(ptr: Ptr<rt::c_void>) { memory::aligned_free(ptr); }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn allocate_page_size() -> usize { get_platform_page_allocator().allocate_page_size() }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn commit_page_size() -> usize { get_platform_page_allocator().commit_page_size() }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn get_random_mmap_addr() -> Ptr<rt::c_void> { get_platform_page_allocator().get_random_mmap_addr() }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn allocate_pages(
    page_allocator: Ptr<PageAllocator>,
    size: usize,
    alignment: usize,
    access: PageAllocatorPermission,
    mut hint: PageAllocatorAllocationHint,
) -> Ptr<rt::c_void> {
    rt::dcheck!(!page_allocator.is_null());
    rt::dcheck!(is_aligned(hint.address().raw() as usize, alignment));
    rt::dcheck!(is_aligned(size, page_allocator.allocate_page_size()));
    if hint.address().is_null() && V8_FLAGS.randomize_all_allocations.to_value() {
        hint = hint.with_address(aligned_address(page_allocator.get_random_mmap_addr(), alignment));
    }
    let mut result: Ptr<rt::c_void> = Ptr::null();
    for _ in 0..ALLOCATION_TRIES {
        result = page_allocator.dyn_allocate_pages(size, alignment, access, hint);
        if !result.is_null() {
            break;
        }
        on_critical_memory_pressure();
    }
    result
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn free_pages(page_allocator: Ptr<PageAllocator>, address: Ptr<rt::c_void>, size: usize) {
    rt::dcheck!(!page_allocator.is_null());
    rt::dcheck!(is_aligned(size, page_allocator.allocate_page_size()));
    if !page_allocator.free_pages(address, size) {
        V8::fatal_process_out_of_memory(Ptr::null(), c"FreePages".p(), NO_OOM_DETAILS.p());
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn release_pages(
    page_allocator: Ptr<PageAllocator>,
    address: Ptr<rt::c_void>,
    size: usize,
    new_size: usize,
) {
    rt::dcheck!(!page_allocator.is_null());
    rt::dcheck!(new_size < size);
    rt::dcheck!(is_aligned(new_size, page_allocator.commit_page_size()));
    check!(
        page_allocator.release_pages(address, size, new_size),
        c"page_allocator->ReleasePages(address, size, new_size)"
    );
}

// DCHECK_NOT_NULL(page_allocator);
#[cfg(not(feature = "libv8.so"))]
pub unsafe fn set_permissions_void(
    page_allocator: Ptr<PageAllocator>,
    address: Ptr<rt::c_void>,
    size: usize,
    access: PageAllocatorPermission,
) -> bool {
    page_allocator.set_permissions(address, size, access)
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn on_critical_memory_pressure() {
    if V8_FLAGS.memory_pool_release_on_malloc_failures.to_value() {
        IsolateGroup::current().memory_pool().release_all_immediately();
    }
    V8::get_current_platform().dyn_on_critical_memory_pressure();
}

impl VirtualMemory {
    pub unsafe fn construct(&self) {
        self.m().page_allocator = Ptr::null();
        self.m().region = AddressRegion::new();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct_with_page_allocator(
        &self,
        page_allocator: Ptr<PageAllocator>,
        size: usize,
        hint: PageAllocatorAllocationHint,
        mut alignment: usize,
        permissions: PageAllocatorPermission,
    ) {
        self.m().page_allocator = page_allocator;
        self.m().region = AddressRegion::new();
        rt::dcheck!(!page_allocator.is_null());
        rt::dcheck!(is_aligned(size, self.page_allocator.commit_page_size()));
        let page_size = self.page_allocator.allocate_page_size();
        alignment = round_up_usize(alignment, page_size as isize);
        let address =
            allocate_pages(self.page_allocator, round_up_usize(size, page_size as isize), alignment, permissions, hint)
                .raw() as usize;
        if address != NULL_ADDRESS {
            rt::dcheck!(is_aligned(address, alignment));
            self.m().region = AddressRegion::with_address(address, size);
        }
    }

    pub unsafe fn destroy(&self) {
        if self.is_reserved() {
            self.free();
        }
    }

    pub unsafe fn reset(&self) {
        self.m().page_allocator = Ptr::null();
        self.m().region = AddressRegion::new();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_permissions(&self, address: usize, size: usize, access: PageAllocatorPermission) -> bool {
        check!(self.in_vm(address, size), c"InVM(address, size)");
        let result = self.page_allocator.set_permissions(Ptr::new(address as *mut rt::c_void), size, access);
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn recommit_pages(&self, address: usize, size: usize, access: PageAllocatorPermission) -> bool {
        check!(self.in_vm(address, size), c"InVM(address, size)");
        let result = self.page_allocator.dyn_recommit_pages(Ptr::new(address as *mut rt::c_void), size, access);
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn resize(&self, address: usize, new_size: usize, access: PageAllocatorPermission) -> bool {
        rt::dcheck!(is_aligned(new_size, self.page_allocator.commit_page_size()));
        rt::dcheck!(self.region.size() <= new_size);
        if !self.page_allocator.dyn_resize_allocation_at(
            Ptr::new(address as *mut rt::c_void),
            self.region.size(),
            new_size,
            access,
        ) {
            return false;
        }
        self.region.set_size(new_size);
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn discard_system_pages(&self, address: usize, size: usize) -> bool {
        check!(self.in_vm(address, size), c"InVM(address, size)");
        let result = self.page_allocator.dyn_discard_system_pages(Ptr::new(address as *mut rt::c_void), size);
        rt::dcheck!(result);
        result
    }

    pub unsafe fn release(&self, free_start: usize) -> usize {
        rt::dcheck!(self.is_reserved());
        // DCHECK(is_aligned(free_start, page_allocator->commit_page_size()));
        // Notice: Order is important here. The VirtualMemory object might live
        // inside the allocated region.

        let old_size = self.region.size();
        let free_size = old_size.wrapping_sub(free_start.wrapping_sub(self.region.begin()));
        check!(self.in_vm(free_start, free_size), c"InVM(free_start, free_size)");
        self.region.set_size(old_size.wrapping_sub(free_size));
        release_pages(
            self.page_allocator,
            Ptr::new(self.region.begin() as *mut rt::c_void),
            old_size,
            self.region.size(),
        );
        free_size
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn free(&self) {
        rt::dcheck!(self.is_reserved());
        // Notice: Order is important here. The VirtualMemory object might live
        // inside the allocated region.
        let page_allocator = self.page_allocator;
        let region = self.region;
        self.reset();
        // free_pages expects size to be aligned to allocation granularity however
        // release_pages may leave size at only commit granularity. Align it here.
        free_pages(
            page_allocator,
            Ptr::new(region.begin() as *mut rt::c_void),
            round_up_usize(region.size(), page_allocator.allocate_page_size() as isize),
        );
    }
}

impl VirtualMemoryCage {
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(VIRTUAL_MEMORY_CAGE_VTABLE));
        self.m().base = NULL_ADDRESS;
        self.m().size = 0;
        self.m().page_allocator = unique_ptr::<BoundedPageAllocator, default_delete<BoundedPageAllocator>>::new();
        self.reservation.construct();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VIRTUAL_MEMORY_CAGE_VTABLE));
        self.free();
        self.reservation.destroy();
        self.page_allocator.destroy::<(), (), (), ()>();
    }

    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().vptr = Ptr::new(rt::table!(VIRTUAL_MEMORY_CAGE_VTABLE));
        self.m().base = NULL_ADDRESS;
        self.m().size = 0;
        self.m().page_allocator = unique_ptr::<BoundedPageAllocator, default_delete<BoundedPageAllocator>>::new();
        self.reservation.construct();
        self.assign_move(other);
    }

    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().base = other.base;
        self.m().size = other.size;
        self.page_allocator.assign_move::<(), (), ()>(other.page_allocator.p());
        self.reservation.assign_move(other.reservation.p());
        other.m().base = NULL_ADDRESS;
        other.m().size = 0;
        self.p()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// A number of attempts is made to try to reserve a region that satisfies the
    /// constraints in params, but this may fail. The base address may be different
    /// than the one requested.
    /// If an existing reservation is provided, it will be used for this cage
    /// instead. The caller retains ownership of the reservation and is responsible
    /// for keeping the memory reserved during the lifetime of this object.
    pub unsafe fn init_reservation(&self, params: Ptr<ReservationParams>, existing_reservation: AddressRegion) -> bool {
        rt::dcheck!(!self.reservation.is_reserved());
        let allocate_page_size = params.page_allocator.allocate_page_size();
        check!(
            is_aligned(params.reservation_size, allocate_page_size),
            c"IsAligned(params.reservation_size, allocate_page_size)"
        );
        check!(params.base_alignment == ReservationParams::ANY_BASE_ALIGNMENT || is_aligned(params.base_alignment, allocate_page_size), c"params.base_alignment == ReservationParams::kAnyBaseAlignment || IsAligned(params.base_alignment, allocate_page_size)");
        if !existing_reservation.is_empty() {
            check_eq!(
                existing_reservation.size(),
                params.reservation_size,
                c"existing_reservation.size() == params.reservation_size"
            );
            check!(params.base_alignment == ReservationParams::ANY_BASE_ALIGNMENT || is_aligned(existing_reservation.begin(), params.base_alignment), c"params.base_alignment == ReservationParams::kAnyBaseAlignment || IsAligned(existing_reservation.begin(), params.base_alignment)");
            self.reservation.assign_move(Ptr::to(
                &mut rt::scoped(VirtualMemory::new(
                    params.page_allocator,
                    existing_reservation.begin(),
                    existing_reservation.size(),
                ))
                .0,
            ));
            self.m().base = self.reservation.address();
        } else {
            let hint = params.requested_start_hint;
            // Require the hint to be properly aligned because here it's not clear
            // anymore whether it should be rounded up or down.
            check!(is_aligned(hint, params.base_alignment), c"IsAligned(hint, params.base_alignment)");
            rt::object!(
                reservation = VirtualMemory::construct_with_page_allocator(
                    params.page_allocator,
                    params.reservation_size,
                    PageAllocatorAllocationHint::new().with_address(Ptr::new(hint as *mut rt::c_void)),
                    params.base_alignment,
                    params.permissions
                )
            );
            // The virtual memory reservation fails only due to OOM.
            if !reservation.is_reserved() {
                return false;
            }
            self.reservation.assign_move(reservation);
            self.m().base = self.reservation.address();
            check_eq!(
                self.reservation.size(),
                params.reservation_size,
                c"reservation_.size() == params.reservation_size"
            );
        }
        let _cmp = self.base != NULL_ADDRESS;
        rt::check!(_cmp, v8_fatal, c"base_ != kNullAddress");
        check!(is_aligned(self.base, params.base_alignment), c"IsAligned(base_, params.base_alignment)");
        let allocatable_base = round_up_usize(self.base, params.page_size as isize);
        let allocatable_size = round_down_usize(
            params.reservation_size.wrapping_sub(allocatable_base.wrapping_sub(self.base)),
            params.page_size as isize,
        );
        self.m().size = allocatable_base.wrapping_add(allocatable_size).wrapping_sub(self.base);
        self.page_allocator.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_bounded_page_allocator(
                params.page_allocator,
                allocatable_base,
                allocatable_size,
                params.page_size,
                params.page_initialization_mode,
                params.page_freeing_mode,
            ))
            .0,
        ));
        true
    }

    pub unsafe fn free(&self) {
        if self.is_reserved() {
            self.m().base = NULL_ADDRESS;
            self.m().size = 0;
            self.page_allocator.reset::<(), (), (), ()>(Ptr::null());
            self.reservation.free();
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/utils/allocation.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
