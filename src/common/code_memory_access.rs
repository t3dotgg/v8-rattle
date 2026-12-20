// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/code-memory-access-inl.h, src/common/code-memory-access.cc, src/common/code-memory-access.h

use crate::include::v8_maybe::{Dtor, NewWithZone};
use crate::include::v8_platform::{PageAllocatorPermission, PagePermissions, ThreadIsolatedAllocator};
use crate::lib::map;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::functional::less;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{
    MapConstIteratorJitAllocation, MapConstIteratorJitPage, MapIteratorJitAllocation, MapIteratorJitPage,
    MapJitAllocation, MapJitPage, __map_const_iterator, eq_tree_const_iterator, ne,
};
use crate::lib::memory::{allocator, unique_ptr_2};
use crate::lib::optional::{
    OptionalJitPageReference, OptionalMoveBaseJitPageReference, OptionalMutexGuard, OptionalRwxMemoryWriteScope,
    __optional_destruct_base, __optional_storage_base, optional, optional_2,
};
use crate::lib::tree::{TreeNodeJitAllocation, TreeNodeJitPage, __tree_const_iterator, __tree_node, __tree_node_destructor};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::opaque::__value_type;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::growing_circular_queue::{Allocate, Deallocate};
use crate::src::base::logging::{
    check, check_eq_3, check_ge_2, check_gt_3, check_le, check_not_null, cmp_eq_impl_15, cmp_eq_impl_i32_lhs,
    cmp_ge_impl_i32, unreachable, v8_fatal,
};
use crate::src::base::memory::{memory, write_unaligned_value};
use crate::src::base::platform::memory_protection_key::{MemoryProtectionKey, MemoryProtectionKeyPermission};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::common::globals::{CLEARED_FREE_MEMORY_VALUE, RelaxedStoreTag, ReleaseStoreTag, WasmCodePointer};
use crate::src::common::ptr_compr::{TrustedSpaceCompressionScheme, write_maybe_unaligned_value};
use crate::src::copies::base::logging::{cmp_eq_impl_jit_allocation_type, cmp_ne_impl_usize};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::sandbox::segmented_table;
use crate::src::utils::allocation::get_platform_page_allocator;
use crate::src::utils::memcopy::copy_bytes;
use crate::src::wasm::wasm_code_pointer_table::{WasmCodePointerTable, get_process_wide_wasm_code_pointer_table};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::New;
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::PageAllocator;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::lazy_instance::Construct;
#[cfg(not(feature = "libv8.so"))]
use crate::src::libplatform::default_thread_isolated_allocator::DefaultThreadIsolatedAllocator;

/// This scope is a wrapper for APRR/MAP_JIT machinery on MacOS on ARM64
/// ("Apple M1"/Apple Silicon) or Intel PKU (aka. memory protection keys)
/// with respective low-level semantics.
///
/// The semantics on MacOS on ARM64 is the following:
/// The scope switches permissions between writable and executable for all the
/// pages allocated with RWX permissions. Only current thread is affected.
/// This achieves "real" W^X and it's fast (see pthread_jit_write_protect_np()
/// for details).
/// By default it is assumed that the state is executable.
/// It's also assumed that the process has the "com.apple.security.cs.allow-jit"
/// entitlement.
///
/// The semantics on Intel with PKU support is the following:
/// When Intel PKU is available, the scope switches the protection key's
/// permission between writable and not writable. The executable permission
/// cannot be retracted with PKU. That is, this "only" achieves write
/// protection, but is similarly thread-local and fast.
///
/// On other platforms the scope is a no-op and thus it's allowed to be used.
///
/// The scope is reentrant and thread safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RwxMemoryWriteScope {
    pub _empty: u8,
}

impl rt::Destroy for RwxMemoryWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RwxMemoryWriteScope) { RwxMemoryWriteScope::destroy(this) }
}

/// The ThreadIsolation API is used to protect executable memory using per-thread
/// memory permissions and perform validation for any writes into it.
///
/// It keeps metadata about all JIT regions in write-protected memory and will
/// use it to validate that the writes are safe from a CFI perspective.
/// Its tasks are:
/// * track JIT pages and allocations and check for validity
/// * check for dangling pointers on the shadow stack (not implemented)
/// * validate code writes like code creation, relocation, etc. (not implemented)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation {
    pub _empty: u8,
}
const _: () = assert!(size_of::<TrustedData>() == 0x1000);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JitAllocationType {
    InstructionStream,
    WasmCode,
    WasmJumpTable,
    WasmFarJumpTable,
    WasmLazyCompileTable,
}

/// A std::allocator implementation that wraps the ThreadIsolated allocator.
/// This is needed to create STL containers backed by ThreadIsolated memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlAllocator<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl StlAllocator<pair<usize, JitAllocation>> {
    #[inline]
    pub unsafe fn new(p1: StlAllocator<TreeNodeJitAllocation>) -> Self { Self { _empty: 0, _of: PhantomData } }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>> {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut __tree_node<__value_type<usize, T>, pair<usize, T>> {
        if ThreadIsolation::enabled() {
            DefaultThreadIsolatedAllocator::allocate(
                ThreadIsolation::allocator() as *mut DefaultThreadIsolatedAllocator,
                n.wrapping_mul(size_of::<__tree_node<__value_type<usize, T>, pair<usize, T>>>()),
            ) as *mut __tree_node<__value_type<usize, T>, pair<usize, T>>
        } else {
            rt::operator_new(n.wrapping_mul(size_of::<__tree_node<__value_type<usize, T>, pair<usize, T>>>()))
                as *mut __tree_node<__value_type<usize, T>, pair<usize, T>>
        }
    }

    #[inline]
    pub unsafe fn deallocate(this: *mut Self, ptr: *mut __tree_node<__value_type<usize, T>, pair<usize, T>>, n: usize) {
        if ThreadIsolation::enabled() {
            DefaultThreadIsolatedAllocator::free(
                ThreadIsolation::allocator() as *mut DefaultThreadIsolatedAllocator,
                ptr as *mut rt::c_void,
            );
        } else {
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitAllocation {
    pub size: usize,
    pub type_: JitAllocationType,
}

impl JitAllocation {
    #[inline]
    pub unsafe fn new(size: usize, type_: JitAllocationType) -> Self { Self { size, type_ } }

    #[inline]
    pub unsafe fn size(self) -> usize { self.size }

    #[inline]
    pub unsafe fn type_(self) -> JitAllocationType { self.type_ }
}

/// All accesses to the JitPage go through the JitPageReference class, which
/// will guard it against concurrent access.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitPageReference {
    pub page_lock: MutexGuard,
    pub jit_page: *mut JitPage,
    /// We get the address from the key of the map when we do a JitPage lookup.
    /// We can save some memory by storing it as part of the reference instead.
    pub address: usize,
}

impl JitPageReference {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            page_lock: MutexGuard::new_move(&raw mut (*other).page_lock),
            jit_page: (*other).jit_page,
            address: (*other).address,
        }
    }

    #[inline]
    pub unsafe fn address(this: *const Self) -> usize { (*this).address }

    #[inline]
    pub unsafe fn end(this: *const Self) -> usize { Self::address(this).wrapping_add(Self::size(this)) }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        MapJitAllocation::empty(&raw const (*(*this).jit_page).allocations)
    }

    #[inline]
    pub unsafe fn jit_page(this: *mut Self) -> *mut JitPage { (*this).jit_page }
}

impl rt::Destroy for JitPageReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut JitPageReference) { JitPageReference::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitPage {
    pub mutex: Mutex,
    pub allocations: MapJitAllocation,
    pub size: usize,
}

impl JitPage {
    #[inline]
    pub unsafe fn construct(this: *mut Self, size: usize) {
        Mutex::construct(&raw mut (*this).mutex);
        MapJitAllocation::construct(&raw mut (*this).allocations);
        (*this).size = size;
    }
}

/// The TrustedData needs to be page aligned so that we can protect it using
/// per-thread memory permissions (e.g. pkeys on x64).
#[repr(C, align(4096))]
#[derive(Clone, Copy)]
pub struct TrustedData {
    pub allocator: *mut ThreadIsolatedAllocator,
    pub pkey: i32,
    pub jit_pages_mutex: *mut Mutex,
    pub jit_pages: *mut MapJitPage,
    pub initialized: bool,
}

impl ThreadIsolation {
    #[inline]
    pub unsafe fn pkey() -> i32 { TRUSTED_DATA.pkey }

    #[inline]
    pub unsafe fn pkey_is_available() -> bool { TRUSTED_DATA.pkey != -1 }

    #[inline]
    pub unsafe fn initialized() -> bool { TRUSTED_DATA.initialized }
}

impl JitPageReference {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MutexGuard::destroy(&raw mut (*this).page_lock); }
}

impl ThreadIsolation {
    #[inline]
    pub unsafe fn allocator() -> *mut ThreadIsolatedAllocator { TRUSTED_DATA.allocator }
}

impl TrustedData {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).allocator = ptr::null_mut();
        (*this).pkey = -1;
        (*this).initialized = false;
    }
}

rt::forward!(StlAllocator<pair<usize, JitAllocation>> as New<StlAllocator<TreeNodeJitAllocation>, TreeNodeJitAllocation>: new(p1: StlAllocator<TreeNodeJitAllocation>) -> Self = Self::new);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> Allocate<__tree_node<__value_type<usize, T>, pair<usize, T>>>
    for StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>
{
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, n: usize) -> *mut __tree_node<__value_type<usize, T>, pair<usize, T>> {
        StlAllocator::<__tree_node<__value_type<usize, T>, pair<usize, T>>>::allocate(this, n)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> Deallocate<__tree_node<__value_type<usize, T>, pair<usize, T>>>
    for StlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>
{
    #[inline(always)]
    unsafe fn deallocate(this: *mut Self, ptr: *mut __tree_node<__value_type<usize, T>, pair<usize, T>>, n: usize) {
        StlAllocator::<__tree_node<__value_type<usize, T>, pair<usize, T>>>::deallocate(this, ptr, n)
    }
}

rt::forward!(JitPageReference as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);
rt::forward!(JitPageReference as NewWithZone<*mut JitPageReference, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);

/// A scope class that temporarily makes the JitAllocation writable. All writes
/// to executable memory should go through this object since it adds validation
/// that the writes are safe for CFI.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableJitAllocation {
    pub address: usize,
    /// TODO(sroettger): we can move the memory write scopes into the Write*
    /// functions in debug builds. This would allow us to ensure that all writes
    /// go through this object.
    /// The scope and page reference are optional in case we're creating a
    /// WritableJitAllocation for off-heap memory. See for_non_executable_memory
    /// above.
    pub write_scope: OptionalRwxMemoryWriteScope,
    pub page_ref: OptionalJitPageReference,
    pub allocation: JitAllocation,
    pub enforce_write_api: bool,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JitAllocationSource {
    Register,
    Lookup,
}

impl WritableJitAllocation {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).allocation.size() }
}

impl rt::Destroy for WritableJitAllocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableJitAllocation) { WritableJitAllocation::destroy(this) }
}

/// Similar to the WritableJitAllocation, all writes to free space should go
/// through this object since it adds validation that the writes are safe for
/// CFI.
/// For convenience, it can also be used for writes to non-executable memory for
/// which it will skip the CFI checks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableFreeSpace {
    pub address: usize,
    pub size: i32,
    pub executable: bool,
}

impl WritableFreeSpace {
    #[inline]
    pub unsafe fn address(this: *const Self) -> usize { (*this).address }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).size }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableJitPage {
    pub write_scope: RwxMemoryWriteScope,
    pub page_ref: JitPageReference,
}

impl WritableJitPage {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { JitPageReference::empty(&raw const (*this).page_ref) }
}

impl rt::Destroy for WritableJitPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableJitPage) { WritableJitPage::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableJumpTablePair {
    /// The WritableJitAllocation objects need to come before the write scope since
    /// we rely on the destructors to reset the write permissions in the right
    /// order when enforcing the write API in debug mode.
    pub writable_jump_table: WritableJitAllocation,
    pub writable_far_jump_table: WritableJitAllocation,
    pub write_scope: RwxMemoryWriteScope,
    pub jump_table_pages: optional_2<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference>,
}

/// This constructor is only used for testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForTestingTag {
    pub _empty: u8,
}

impl WritableJumpTablePair {
    #[inline]
    pub unsafe fn jump_table(this: *mut Self) -> *mut WritableJitAllocation { &raw mut (*this).writable_jump_table }

    #[inline]
    pub unsafe fn far_jump_table(this: *mut Self) -> *mut WritableJitAllocation {
        &raw mut (*this).writable_far_jump_table
    }
}

impl rt::Destroy for WritableJumpTablePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableJumpTablePair) { WritableJumpTablePair::destroy(this) }
}

pub unsafe fn eq(p1: StlAllocator<pair<usize, JitAllocation>>, p2: StlAllocator<pair<usize, JitAllocation>>) -> bool {
    true
}

/// This class is a no-op version of the RwxMemoryWriteScope class above.
/// It's used as a target type for other scope type definitions when a no-op
/// semantics is required.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NopRwxMemoryWriteScope {
    pub _empty: u8,
}

impl NopRwxMemoryWriteScope {
    #[inline(always)]
    pub unsafe fn new(comment: *const i8) -> Self { Self { _empty: 0 } }
}

rt::forward!(NopRwxMemoryWriteScope as segmented_table::New: new(comment: *const i8) -> Self = Self::new);

/// Same as the RwxMemoryWriteScope but without inlining the code.
/// This is a workaround for component build issue (crbug/1316800), when
/// a thread_local value can't be properly exported.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RwxMemoryWriteScopeForTesting {
    pub _empty: u8,
}

impl rt::Destroy for RwxMemoryWriteScopeForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut RwxMemoryWriteScopeForTesting) { RwxMemoryWriteScopeForTesting::destroy(this) }
}

impl RwxMemoryWriteScope {
    // Include the non-inl header before the rest of the headers.

    /// The comment argument is used only for ensuring that explanation about why
    /// the scope is needed is given at particular use case.
    #[inline(always)]
    pub unsafe fn new(comment: *const i8) -> Self {
        let this = Self { _empty: 0 };
        if !V8_FLAGS.jitless.to_value() || V8_FLAGS.force_memory_protection_keys.to_value() {
            Self::set_writable();
        }
        this
    }
}

rt::forward!(RwxMemoryWriteScope as segmented_table::New: new(comment: *const i8) -> Self = Self::new);

impl RwxMemoryWriteScope {
    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        if !V8_FLAGS.jitless.to_value() || V8_FLAGS.force_memory_protection_keys.to_value() {
            Self::set_executable();
        }
    }
}

rt::forward!(RwxMemoryWriteScope as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl WritableJitAllocation {
    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalJitPageReference::destroy(&raw mut (*this).page_ref);
        OptionalRwxMemoryWriteScope::destroy(&raw mut (*this).write_scope);
    }

    #[inline(always)]
    pub unsafe fn construct(
        this: *mut Self,
        addr: usize,
        size: usize,
        type_: JitAllocationType,
        source: JitAllocationSource,
        enforce_write_api: bool,
    ) {
        (*this).address = addr;
        (*this).write_scope = OptionalRwxMemoryWriteScope::with_value(rt::literal(b"WritableJitAllocation\0"));
        (*this).page_ref = {
            rt::temp!(t, JitPageReference);
            ThreadIsolation::lookup_jit_page(t.p(), addr, size);
            OptionalJitPageReference::from_value(t.live())
        };
        (*this).allocation = *if matches!(source, JitAllocationSource::Register) {
            JitPageReference::register_allocation(
                OptionalJitPageReference::arrow_mut_2(&raw mut (*this).page_ref),
                addr,
                size,
                type_,
            )
        } else {
            JitPageReference::lookup_allocation(
                OptionalJitPageReference::arrow_mut_2(&raw mut (*this).page_ref),
                addr,
                size,
                type_,
            )
        };
        (*this).enforce_write_api = enforce_write_api;
        // Suppress -Wunused-private-field warning.
    }

    /// Used for non-executable memory.
    #[inline(always)]
    pub unsafe fn with_type(addr: usize, size: usize, type_: JitAllocationType, enforce_write_api: bool) -> Self {
        Self {
            address: addr,
            write_scope: OptionalRwxMemoryWriteScope::new(),
            page_ref: OptionalJitPageReference::new(),
            allocation: JitAllocation::new(size, type_),
            enforce_write_api,
        }
    }

    /// WritableJitAllocations are used during reloc iteration. But in some
    /// cases, we relocate code off-heap, e.g. when growing AssemblerBuffers.
    /// This function creates a WritableJitAllocation that doesn't unlock the
    /// executable memory.
    #[inline(always)]
    pub unsafe fn for_non_executable_memory(ret: *mut Self, addr: usize, size: usize, type_: JitAllocationType) {
        *ret = Self::with_type(addr, size, type_, false);
    }

    /// Used for patchable baseline JIT.
    #[inline(always)]
    pub unsafe fn new(addr: usize, size: usize) -> Self {
        Self {
            address: addr,
            write_scope: OptionalRwxMemoryWriteScope::with_value(rt::literal(b"WritableJitAllocation\0")),
            page_ref: OptionalJitPageReference::new(),
            allocation: JitAllocation::new(size, JitAllocationType::InstructionStream),
            enforce_write_api: false,
        }
    }

    #[inline(always)]
    pub unsafe fn for_patchable_baseline_jit(ret: *mut Self, addr: usize, size: usize) { *ret = Self::new(addr, size); }

    /// In DEBUG mode, we only make RWX memory writable during the write operations
    /// themselves to ensure that all writes go through this object.
    /// This function returns a write scope that can be used for these writes.
    #[inline(always)]
    pub unsafe fn write_scope_for_api_enforcement(ret: *mut OptionalRwxMemoryWriteScope, this: *const Self) {
        *ret = OptionalRwxMemoryWriteScope::new();
    }
}

impl WritableJumpTablePair {
    #[inline(always)]
    pub unsafe fn construct(
        this: *mut Self,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
    ) {
        (*this).writable_jump_table = WritableJitAllocation::with_type(
            jump_table_address,
            jump_table_size,
            JitAllocationType::WasmJumpTable,
            true,
        );
        (*this).writable_far_jump_table = WritableJitAllocation::with_type(
            far_jump_table_address,
            far_jump_table_size,
            JitAllocationType::WasmFarJumpTable,
            true,
        );
        _ = RwxMemoryWriteScope::new(c"WritableJumpTablePair".as_ptr());
        (*this).jump_table_pages = {
            rt::temp!(t, pair<JitPageReference, JitPageReference>);
            ThreadIsolation::split_jit_pages(
                t.p(),
                far_jump_table_address,
                far_jump_table_size,
                jump_table_address,
                jump_table_size,
            );
            optional_2::<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference>::from_value_jit_page_reference(t.live())
        };
        check!(JitPageReference::contains(&raw const (*optional_2::<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference>::value_mut(&raw mut (*this).jump_table_pages)).second, jump_table_address, jump_table_size, JitAllocationType::WasmJumpTable), c"jump_table_pages_.value().second.Contains( jump_table_address, jump_table_size, ThreadIsolation::JitAllocationType::kWasmJumpTable)");
        check!(JitPageReference::contains(&raw const (*optional_2::<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference>::value_mut(&raw mut (*this).jump_table_pages)).first, far_jump_table_address, far_jump_table_size, JitAllocationType::WasmFarJumpTable), c"jump_table_pages_.value().first.Contains( far_jump_table_address, far_jump_table_size, ThreadIsolation::JitAllocationType::kWasmFarJumpTable)");
    }
}

impl WritableJitAllocation {
    /// Writes a header slot either as a primitive or as a Tagged value.
    /// Important: this function will not trigger a write barrier by itself,
    /// since we want to keep the code running with write access to executable
    /// memory to a minimum. You should trigger the write barriers after this
    /// function goes out of scope.
    #[inline(always)]
    pub unsafe fn write_header_slot_u32(this: *mut Self, value: u32) {
        let mut write_scope = rt::room!(OptionalRwxMemoryWriteScope);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        // This assert is no strict requirement, it just guards against
        // non-implemented functionality.
        write_maybe_unaligned_value((*this).address.wrapping_add(12), value);
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_map_word(this: *mut Self, value: MapWord) {
        let mut write_scope = rt::room!(OptionalRwxMemoryWriteScope);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        // This assert is no strict requirement, it just guards against
        // non-implemented functionality.
        <TaggedField<MapWord>>::relaxed_store_map_word(HeapObject::from_address((*this).address), value);
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_smi(this: *mut Self, value: TaggedSmi, p2: ReleaseStoreTag) {
        let mut write_scope = rt::room!(OptionalRwxMemoryWriteScope);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        // These asserts are no strict requirements, they just guard against
        // non-implemented functionality.
        <TaggedField<Smi, 4>>::release_store(HeapObject::from_address((*this).address), value);
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_map(this: *mut Self, value: Tagged<Map>, p2: RelaxedStoreTag) {
        let mut write_scope = rt::room!(OptionalRwxMemoryWriteScope);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        <TaggedField<Map>>::relaxed_store_map_word(HeapObject::from_address((*this).address), value);
    }

    #[inline(always)]
    pub unsafe fn write_protected_pointer_header_slot<T_2: Copy, const OFFSET: usize, T: Copy, const N: i32>(
        this: *mut Self,
        value: T,
        p2: RelaxedStoreTag,
    ) where
        TaggedField<T_2, N, TrustedSpaceCompressionScheme>: RelaxedStore<T, OFFSET>,
    {
        let mut write_scope = rt::room!(OptionalRwxMemoryWriteScope);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        <TaggedField<T_2, N, TrustedSpaceCompressionScheme> as RelaxedStore<T, OFFSET>>::relaxed_store(
            HeapObject::from_address((*this).address),
            value,
        );
    }

    #[inline(always)]
    pub unsafe fn write_unaligned_value<T: Copy>(this: *mut Self, address: usize, value: T) {
        let mut write_scope = rt::room!(OptionalRwxMemoryWriteScope);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        // DCHECK_GE(address, address);
        // DCHECK_LT(address - address, size());
        write_unaligned_value(address, value);
    }

    #[inline(always)]
    pub unsafe fn write_value<T: Copy>(this: *mut Self, address: usize, value: T) {
        let mut write_scope = rt::room!(OptionalRwxMemoryWriteScope);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        // DCHECK_GE(address, address);
        // DCHECK_LT(address - address, size());
        *memory::<T>(address) = value;
    }
}

pub trait RelaxedStore<T, const N: usize>: Sized {
    unsafe fn relaxed_store(host: TaggedHeapObject, value: T);
}

impl WritableJitAllocation {
    #[inline(always)]
    pub unsafe fn write_protected_pointer_header_slot_code(this: *mut Self, value: Tagged<Code>, p2: ReleaseStoreTag) {
        let mut write_scope = rt::room!(OptionalRwxMemoryWriteScope);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        TaggedField::<Code, 4, TrustedSpaceCompressionScheme>::release_store(
            HeapObject::from_address((*this).address),
            value,
        );
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_usize(this: *mut Self, address: usize, value: TaggedObject, tag: RelaxedStoreTag) {
        let _cmp = cmp_eq_impl_jit_allocation_type((*this).allocation.type_(), JitAllocationType::InstructionStream);
        rt::check!(_cmp, v8_fatal, c"allocation_.Type() == ThreadIsolation::JitAllocationType::kInstructionStream");
        let offset = address.wrapping_sub((*this).address);
        match offset {
            4 /* kCodeOffset */ => {
                Self::write_protected_pointer_header_slot::<Object, 4, _, 4>(this, value, tag);
            }
            8 /* kRelocationInfoOffset */ => {
                Self::write_protected_pointer_header_slot::<Object, 8, _, 8>(this, value, tag);
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline(always)]
    pub unsafe fn write_value_usize(this: *mut Self, address: usize, value: usize, p3: RelaxedStoreTag) {
        let mut write_scope = rt::room!(OptionalRwxMemoryWriteScope);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        // DCHECK_GE(address, address);
        // DCHECK_LT(address - address, size());
        __atomic_base::store(
            &raw mut (*(address as *mut atomic<usize, AtomicBaseTrue<usize>>)).base.base,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// copy_code and copy_data have the same implementation at the moment, but
    /// they will diverge once we implement validation.
    #[inline(always)]
    pub unsafe fn copy_code(this: *mut Self, dst_offset: usize, src: *const u8, num_bytes: usize) {
        let mut write_scope = rt::room!(OptionalRwxMemoryWriteScope);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        copy_bytes((*this).address.wrapping_add(dst_offset) as *mut u8, src, num_bytes);
    }

    #[inline(always)]
    pub unsafe fn copy_data(this: *mut Self, dst_offset: usize, src: *const u8, num_bytes: usize) {
        let mut write_scope = rt::room!(OptionalRwxMemoryWriteScope);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        copy_bytes((*this).address.wrapping_add(dst_offset) as *mut u8, src, num_bytes);
    }

    #[inline(always)]
    pub unsafe fn clear_bytes(this: *mut Self, offset: usize, len: usize) {
        let mut write_scope = rt::room!(OptionalRwxMemoryWriteScope);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        rt::memset((*this).address.wrapping_add(offset) as *mut rt::c_void, 0i32, len);
    }
}

impl WritableJitPage {
    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        JitPageReference::destroy(&raw mut (*this).page_ref);
        RwxMemoryWriteScope::destroy(&raw mut (*this).write_scope);
    }

    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, addr: usize, size: usize) {
        _ = RwxMemoryWriteScope::new(c"WritableJitPage".as_ptr());
        ThreadIsolation::lookup_jit_page(&raw mut (*this).page_ref, addr, size);
    }

    #[inline(always)]
    pub unsafe fn lookup_allocation_containing(ret: *mut WritableJitAllocation, this: *mut Self, addr: usize) {
        let pair = JitPageReference::allocation_containing(&raw mut (*this).page_ref, addr);
        *ret = WritableJitAllocation::with_type(pair.first, (*pair.second).size(), (*pair.second).type_(), false);
    }

    #[inline(always)]
    pub unsafe fn free_range(ret: *mut WritableFreeSpace, this: *mut Self, addr: usize, size: usize) {
        JitPageReference::unregister_range(&raw mut (*this).page_ref, addr, size);
        *ret = WritableFreeSpace::new(addr, size, true);
    }
}

impl WritableFreeSpace {
    /// This function can be used to create a WritableFreeSpace object for
    /// non-executable memory only, i.e. it won't perform CFI validation and
    /// doesn't unlock the code space.
    /// For executable memory, use the WritableJitPage::free_range function.
    #[inline(always)]
    pub unsafe fn for_non_executable_memory(ret: *mut Self, addr: usize, size: usize) {
        *ret = Self::new(addr, size, false);
    }

    #[inline(always)]
    pub unsafe fn new(addr: usize, size: usize, executable: bool) -> Self {
        Self { address: addr, size: size as i32, executable }
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_map(this: *const Self, value: Tagged<Map>, p2: RelaxedStoreTag) {
        let object = HeapObject::from_address((*this).address);
        // TODO(v8:13355): add validation before the write.
        <TaggedField<Map>>::relaxed_store_map_word(object, value);
    }

    #[inline(always)]
    pub unsafe fn write_header_slot<const OFFSET: usize, const N: i32>(
        this: *const Self,
        value: TaggedSmi,
        p2: RelaxedStoreTag,
    ) {
        let object = HeapObject::from_address((*this).address);
        // TODO(v8:13355): add validation before the write.
        <TaggedField<Smi, N>>::relaxed_store_smi::<OFFSET>(object, value);
    }

    pub unsafe fn clear_tagged<const OFFSET: usize>(this: *const Self, count: usize) {
        let start = (*this).address.wrapping_add(OFFSET);
        // TODO(v8:13355): add validation before the write.
        memset_tagged_slot_base(
            CompressedObjectSlot::new(start).base,
            TaggedUnion::from_tagged_object(TaggedObject::with_usize(CLEARED_FREE_MEMORY_VALUE)),
            count,
        );
    }
}

impl RwxMemoryWriteScope {
    /// Returns true if current configuration supports fast write-protection of
    /// executable pages.
    #[inline(always)]
    pub unsafe fn is_supported() -> bool {
        const { assert!(MemoryProtectionKey::NO_MEMORY_PROTECTION_KEY == -1) };
        rt::dcheck!(ThreadIsolation::initialized());
        ThreadIsolation::pkey_is_available()
    }

    /// {set_writable} and {set_executable} implicitly enters/exits the scope.
    /// These methods are exposed only for the purpose of implementing other
    /// scope classes that affect executable pages permissions.
    #[inline(always)]
    pub unsafe fn set_writable() {
        rt::dcheck!(ThreadIsolation::initialized());
        if !Self::is_supported() {
            return;
        }
        rt::dcheck!(!matches!(
            MemoryProtectionKey::get_key_permission(ThreadIsolation::pkey()),
            MemoryProtectionKeyPermission::NoRestrictions
        ));
        MemoryProtectionKey::set_permissions_for_key(
            ThreadIsolation::pkey(),
            MemoryProtectionKeyPermission::NoRestrictions,
        );
    }

    #[inline(always)]
    pub unsafe fn set_executable() {
        rt::dcheck!(ThreadIsolation::initialized());
        if !Self::is_supported() {
            return;
        }
        rt::dcheck!(matches!(
            MemoryProtectionKey::get_key_permission(ThreadIsolation::pkey()),
            MemoryProtectionKeyPermission::NoRestrictions
        ));
        MemoryProtectionKey::set_permissions_for_key(
            ThreadIsolation::pkey(),
            MemoryProtectionKeyPermission::DisableWrite,
        );
    }
}

pub static TRUSTED_DATA: rt::Global<TrustedData> = rt::Global::zeroed();

pub unsafe fn start_trusted_data() { TrustedData::construct(TRUSTED_DATA.p()); }

impl RwxMemoryWriteScope {
    pub unsafe fn memory_protection_key() -> i32 { ThreadIsolation::pkey() }

    // DCHECK(ThreadIsolation::initialized());
    pub unsafe fn is_pku_writable() -> bool {
        matches!(
            MemoryProtectionKey::get_key_permission(ThreadIsolation::pkey()),
            MemoryProtectionKeyPermission::NoRestrictions
        )
    }
}

impl RwxMemoryWriteScopeForTesting {
    pub unsafe fn construct(this: *mut Self) { _ = RwxMemoryWriteScope::new(c"For Testing".as_ptr()); }

    pub unsafe fn destroy(this: *mut Self) { RwxMemoryWriteScope::destroy(this as *mut RwxMemoryWriteScope); }
}

impl ThreadIsolation {
    pub unsafe fn enabled() -> bool { !Self::allocator().is_null() }

    #[cfg(not(feature = "libv8.so"))]
    /// Allocate and construct C++ objects using memory backed by the
    /// ThreadIsolated allocator.
    pub unsafe fn construct_new<T: Copy>(ptr: *mut *mut T)
    where
        T: Construct,
    {
        if Self::enabled() {
            *ptr = DefaultThreadIsolatedAllocator::allocate(
                TRUSTED_DATA.allocator as *mut DefaultThreadIsolatedAllocator,
                size_of::<T>(),
            ) as *mut T;
            if (*ptr).is_null() {
                return;
            }
            <T as Construct>::construct(*ptr);
        } else {
            let p = rt::operator_new(size_of::<T>()) as *mut T;
            <T as Construct>::construct(p);
            *ptr = p;
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn delete<T: Copy>(ptr: *mut T)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if Self::enabled() {
            <T as Dtor<(), (), (), 0, 0, 0>>::dtor(ptr);
            DefaultThreadIsolatedAllocator::free(
                TRUSTED_DATA.allocator as *mut DefaultThreadIsolatedAllocator,
                ptr as *mut rt::c_void,
            );
        } else if !ptr.is_null() {
            <T as Dtor<(), (), (), 0, 0, 0>>::dtor(ptr);
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct_new_jit_page(ptr: *mut *mut JitPage, args: *mut usize) {
        if Self::enabled() {
            *ptr = DefaultThreadIsolatedAllocator::allocate(
                TRUSTED_DATA.allocator as *mut DefaultThreadIsolatedAllocator,
                size_of::<JitPage>(),
            ) as *mut JitPage;
            if (*ptr).is_null() {
                return;
            }
            JitPage::construct(*ptr, *args);
        } else {
            let p = rt::operator_new(size_of::<JitPage>()) as *mut JitPage;
            JitPage::construct(p, *args);
            *ptr = p;
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn delete_usize(ptr: *mut MapJitPage) {
        if Self::enabled() {
            MapJitPage::destroy_2::<StlAllocator<TreeNodeJitPage>>(ptr);
            DefaultThreadIsolatedAllocator::free(
                TRUSTED_DATA.allocator as *mut DefaultThreadIsolatedAllocator,
                ptr as *mut rt::c_void,
            );
        } else if !ptr.is_null() {
            MapJitPage::destroy_2::<StlAllocator<TreeNodeJitPage>>(ptr);
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn initialize(thread_isolated_allocator: *mut ThreadIsolatedAllocator) {
        (*TRUSTED_DATA.p()).initialized = true;
        let mut enable = !thread_isolated_allocator.is_null();
        if V8_FLAGS.jitless.to_value() {
            enable = V8_FLAGS.force_memory_protection_keys.to_value();
        }
        // DCHECK_IMPLIES(v8_flags.force_memory_protection_keys, thread_isolated_allocator != nullptr);
        if !V8_FLAGS.memory_protection_keys.to_value() || !MemoryProtectionKey::has_memory_protection_key_apis() {
            // DCHECK_IMPLIES(v8_flags.force_memory_protection_keys, v8_flags.memory_protection_keys);
            // DCHECK_IMPLIES(v8_flags.force_memory_protection_keys,
            //     base::MemoryProtectionKey::has_memory_protection_key_apis());
            enable = false;
        }
        if enable {
            (*TRUSTED_DATA.p()).allocator = thread_isolated_allocator;
            (*TRUSTED_DATA.p()).pkey = ThreadIsolatedAllocator::dyn_pkey(TRUSTED_DATA.allocator);
            // We need to inform our MemoryProtectionKey class that there was an
            // externally-allocated pkey that we will be using. This is necessary for
            // signal handlers to have access to memory protected with this key. For
            // more details see https://crbug.com/416209124.
            MemoryProtectionKey::register_externally_allocated_key(TRUSTED_DATA.pkey);
        }
        {
            // We need to allocate the memory for jit page tracking even if we don't
            // enable the ThreadIsolation protections.
            let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Initialize thread isolation.".as_ptr()));
            Self::construct_new(&raw mut (*TRUSTED_DATA.p()).jit_pages_mutex);
            Self::construct_new(&raw mut (*TRUSTED_DATA.p()).jit_pages);
        }
        rt::check!(
            !V8_FLAGS.force_memory_protection_keys.to_value() || enable,
            v8_fatal,
            c"v8_flags.force_memory_protection_keys implies enable"
        );
        if !enable {
            return;
        }
        // Check that our compile time assumed page size that we use for padding was
        // large enough.
        let _cmp = cmp_ge_impl_i32(0x1000, PageAllocator::commit_page_size(get_platform_page_allocator()));
        rt::check!(_cmp, v8_fatal, c"0x1000 >= GetPlatformPageAllocator()->CommitPageSize()");
        // TODO(sroettger): make this immutable once there's OS support.
        let success = MemoryProtectionKey::set_permissions_and_key(
            AddressRegion::with_address(TRUSTED_DATA.p() as usize, size_of::<TrustedData>()),
            PagePermissions::Read,
            MemoryProtectionKey::DEFAULT_PROTECTION_KEY,
        );
        rt::check!(
            !V8_FLAGS.force_memory_protection_keys.to_value() || success,
            v8_fatal,
            c"v8_flags.force_memory_protection_keys implies success"
        );
    }

    pub unsafe fn tear_down() {
        check!(Self::initialized(), c"initialized()");
        if Self::enabled() {
            check!(MemoryProtectionKey::set_permissions_and_key(AddressRegion::with_address(TRUSTED_DATA.p() as usize, size_of::<TrustedData>()), PagePermissions::ReadWrite, MemoryProtectionKey::DEFAULT_PROTECTION_KEY), c"base::MemoryProtectionKey::SetPermissionsAndKey( {reinterpret_cast<Address>(&trusted_data_), sizeof(trusted_data_)}, PagePermissions::kReadWrite, base::MemoryProtectionKey::kDefaultProtectionKey)");
        }
        check_not_null!(TRUSTED_DATA.jit_pages, c"(trusted_data_.jit_pages_) != nullptr");
        check!(MapJitPage::empty(TRUSTED_DATA.jit_pages), c"trusted_data_.jit_pages_->empty()");
        Self::delete_usize(TRUSTED_DATA.jit_pages);
        check_not_null!(TRUSTED_DATA.jit_pages_mutex, c"(trusted_data_.jit_pages_mutex_) != nullptr");
        Self::delete(TRUSTED_DATA.jit_pages_mutex);
    }

    pub unsafe fn lookup_jit_page_locked(ret: *mut JitPageReference, addr: usize, size: usize) {
        rt::object!(OptionalJitPageReference, jit_page = Self::try_lookup_jit_page_locked(addr, size));
        check!(
            __optional_storage_base::<JitPageReference, __optional_destruct_base<JitPageReference>>::has_value(
                &raw const (*jit_page).base.base.base.base.base
            ),
            c"jit_page.has_value()"
        );
        *ret = JitPageReference::new_move(OptionalJitPageReference::value_mut(jit_page));
    }

    /// Lookup a JitPage that spans a given range. Note that JitPages are not
    /// required to align with OS pages. There are no minimum size requirements and
    /// we can split and merge them under the hood for performance optimizations.
    /// IOW, the returned JitPage is guaranteed to span the given range, but
    /// doesn't need to be the exact previously registered JitPage.
    pub unsafe fn lookup_jit_page(ret: *mut JitPageReference, addr: usize, size: usize) {
        let _guard = rt::scoped(MutexGuard::new(TRUSTED_DATA.jit_pages_mutex));
        Self::lookup_jit_page_locked(ret, addr, size);
    }

    /// Unlock a larger region. This allowsV us to lookup allocations in this
    /// region more quickly without switching the write permissions all the time.
    pub unsafe fn lookup_writable_jit_page(ret: *mut WritableJitPage, addr: usize, size: usize) {
        WritableJitPage::construct(ret, addr, size);
    }

    pub unsafe fn try_lookup_jit_page(ret: *mut OptionalJitPageReference, addr: usize, size: usize) {
        let _guard = rt::scoped(MutexGuard::new(TRUSTED_DATA.jit_pages_mutex));
        Self::try_lookup_jit_page_locked(ret, addr, size);
    }

    pub unsafe fn try_lookup_jit_page_without_blocking(ret: *mut OptionalJitPageReference, addr: usize) {
        // Try to lock the pages mutex and the mutex of the page itself to prevent
        // potential deadlocks. The profiler can try to do a lookup from a signal
        // handler. If that signal handler runs while the thread locked one of these
        // mutexes, it would result in a deadlock.
        let mut guard = rt::room!(OptionalMutexGuard);
        MutexGuard::try_lock(&raw mut guard, TRUSTED_DATA.jit_pages_mutex);
        let _guard = rt::guard(&raw mut guard);
        if !OptionalMutexGuard::to_bool(&raw const guard) {
            *ret = OptionalJitPageReference::new();
            return;
        }
        // upper_bound gives us an iterator to the position after address.
        let mut it = MapJitPage::upper_bound_mut_usize_2(TRUSTED_DATA.jit_pages, &raw const addr);
        // The previous page should be the one we're looking for.
        if map::eq(it, MapJitPage::begin_mut(TRUSTED_DATA.jit_pages)) {
            *ret = OptionalJitPageReference::new();
            return;
        }
        MapIteratorJitPage::post_dec(&raw mut it, 0);
        rt::object!(
            OptionalJitPageReference,
            jit_page = JitPageReference::try_lock(
                (*MapIteratorJitPage::arrow(&raw const it)).second,
                (*MapIteratorJitPage::arrow(&raw const it)).first
            )
        );
        if !OptionalJitPageReference::to_bool(jit_page) {
            *ret = OptionalJitPageReference::new();
            return;
        }
        // If the address is not in the range of the jit page, return.
        if JitPageReference::end(OptionalJitPageReference::arrow_mut_2(jit_page)) <= addr {
            *ret = OptionalJitPageReference::new();
            return;
        }
        OptionalJitPageReference::construct_move(ret, jit_page);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// The caller needs to hold a lock of the jit_pages_mutex
    pub unsafe fn try_lookup_jit_page_locked(ret: *mut OptionalJitPageReference, addr: usize, size: usize) {
        let end = addr.wrapping_add(size);
        check_gt_3!(end, addr, c"end > addr");
        // upper_bound gives us an iterator to the position after address.
        let mut it = MapJitPage::upper_bound_mut_usize_2(TRUSTED_DATA.jit_pages, &raw const addr);
        // The previous page should be the one we're looking for.
        if map::eq(it, MapJitPage::begin_mut(TRUSTED_DATA.jit_pages)) {
            *ret = OptionalJitPageReference::new();
            return;
        }
        MapIteratorJitPage::post_dec(&raw mut it, 0);
        rt::object!(
            jit_page = JitPageReference::construct(
                (*MapIteratorJitPage::arrow(&raw const it)).second,
                (*MapIteratorJitPage::arrow(&raw const it)).first
            )
        );
        // If the address is not in the range of the jit page, return.
        if JitPageReference::end(jit_page) <= addr {
            *ret = OptionalJitPageReference::new();
            return;
        }
        if JitPageReference::end(jit_page) >= end {
            *ret = OptionalJitPageReference::from_value(jit_page);
            return;
        }
        // It's possible that the allocation spans multiple pages, merge them.
        let to_delete_start = *MapIteratorJitPage::inc(&raw mut it);
        while JitPageReference::end(jit_page) < end && ne(it, MapJitPage::end_mut(TRUSTED_DATA.jit_pages)) {
            {
                rt::object!(
                    next_page = JitPageReference::construct(
                        (*MapIteratorJitPage::arrow(&raw const it)).second,
                        (*MapIteratorJitPage::arrow(&raw const it)).first
                    )
                );
                check_eq_3!(
                    JitPageReference::address(next_page),
                    JitPageReference::end(jit_page),
                    c"next_page.Address() == jit_page.End()"
                );
                JitPageReference::merge(jit_page, next_page);
            }
            Self::delete((*MapIteratorJitPage::arrow(&raw const it)).second);
            MapIteratorJitPage::post_inc(&raw mut it, 0);
        }
        MapJitPage::erase_with_usize::<StlAllocator<TreeNodeJitPage>>(
            TRUSTED_DATA.jit_pages,
            MapConstIteratorJitPage::from___value_type_tree_iterator(to_delete_start),
            MapConstIteratorJitPage::from___value_type_tree_iterator(it),
        );
        if JitPageReference::end(jit_page) < end {
            *ret = OptionalJitPageReference::new();
            return;
        }
        *ret = OptionalJitPageReference::from_value(jit_page);
    }
}

pub unsafe fn get_size(jit_page: *mut JitPage) -> usize {
    rt::temp!(t, JitPageReference);
    JitPageReference::construct(t.p(), jit_page, 0);
    JitPageReference::size(t.live())
}

rt::forward!(*mut JitPage as GetSize: get_size(jit_page: Self) -> usize = get_size);

pub unsafe fn get_size_jit_allocation(allocation: JitAllocation) -> usize { allocation.size() }

rt::forward!(JitAllocation as GetSize: get_size(allocation: Self) -> usize = get_size_jit_allocation);

pub trait GetSize: Sized {
    unsafe fn get_size(allocation: Self) -> usize;
}

pub unsafe fn check_for_region_overlap<T: Copy>(
    map: *const map::map<usize, T, less<usize>, StlAllocator<pair<usize, T>>>,
    addr: usize,
    size: usize,
) where
    map::map<usize, T, less<usize>, StlAllocator<pair<usize, T>>>:
        UpperBound<usize, T, __tree_node<__value_type<usize, T>, pair<usize, T>>, ()>,
    T: GetSize,
{
    // The data is untrusted from the pov of CFI, so we check that there's no
    // overlaps with existing regions etc.
    check_ge_2!(addr.wrapping_add(size), addr, c"addr + size >= addr");
    // Find an entry in the map with key > addr
    let mut it = <map::map<usize, T, less<usize>, StlAllocator<pair<usize, T>>> as UpperBound<
        usize,
        T,
        __tree_node<__value_type<usize, T>, pair<usize, T>>,
        (),
    >>::upper_bound(map, &raw const addr);
    let is_begin =
        eq_tree_const_iterator(it, map::map::<usize, T, less<usize>, StlAllocator<pair<usize, T>>>::begin(map));
    let is_end = eq_tree_const_iterator(it, map::map::end(map));
    // Check for overlap with the next entry
    if !is_end {
        let next_addr = (*__map_const_iterator::arrow(&raw const it)).first;
        let offset = next_addr.wrapping_sub(addr);
        check_le!(size, offset, c"size <= offset");
    }
    // Check the previous entry for overlap
    if !is_begin {
        __map_const_iterator::post_dec(&raw mut it, 0);
        let prev_addr = (*__map_const_iterator::arrow(&raw const it)).first;
        let prev_entry = &raw const (*__map_const_iterator::arrow(&raw const it)).second;
        let offset = addr.wrapping_sub(prev_addr);
        check_le!(<T as GetSize>::get_size(*prev_entry), offset, c"GetSize(prev_entry) <= offset");
    }
}

pub trait UpperBound<_Key, _Tp, T, U>: Sized {
    unsafe fn upper_bound(
        this: *const Self,
        __k: *const _Key,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>;
}

pub unsafe fn allocation_is_behind_range(
    range_start: usize,
    range_size: usize,
    it: *const MapIteratorJitAllocation,
) -> bool {
    let range_end = range_start.wrapping_add(range_size);
    let allocation_start = (*MapIteratorJitAllocation::arrow(it)).first;
    let allocation_size = (*MapIteratorJitAllocation::arrow(it)).second.size();
    let allocation_end = allocation_start.wrapping_add(allocation_size);
    if allocation_start >= range_end {
        return true;
    }
    check_le!(allocation_end, range_end, c"allocation_end <= range_end");
    false
}

impl JitPageReference {
    pub unsafe fn construct(this: *mut Self, jit_page: *mut JitPage, address: usize) {
        (*this).page_lock = MutexGuard::new(&raw mut (*jit_page).mutex);
        (*this).jit_page = jit_page;
        (*this).address = address;
    }

    pub unsafe fn construct_with_page_lock(
        this: *mut Self,
        page_lock: *mut MutexGuard,
        jit_page: *mut JitPage,
        address: usize,
    ) {
        (*this).page_lock = MutexGuard::new_move(page_lock);
        (*this).jit_page = jit_page;
        (*this).address = address;
    }

    pub unsafe fn try_lock(ret: *mut OptionalJitPageReference, jit_page: *mut JitPage, address: usize) {
        let mut page_lock = rt::room!(OptionalMutexGuard);
        MutexGuard::try_lock(&raw mut page_lock, &raw mut (*jit_page).mutex);
        let _page_lock = rt::guard(&raw mut page_lock);
        if !OptionalMutexGuard::to_bool(&raw const page_lock) {
            *ret = OptionalJitPageReference::new();
            return;
        }
        *ret = {
            rt::temp!(t, Self);
            Self::construct_with_page_lock(t.p(), OptionalMutexGuard::deref_mut(&raw mut page_lock), jit_page, address);
            OptionalJitPageReference::from_value(t.live())
        };
    }
}

impl JitPage {
    pub unsafe fn destroy(this: *mut Self) {
        MapJitAllocation::destroy_2::<StlAllocator<TreeNodeJitAllocation>>(&raw mut (*this).allocations);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(JitPage as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl JitPageReference {
    pub unsafe fn size(this: *const Self) -> usize { (*(*this).jit_page).size }

    pub unsafe fn shrink(this: *mut Self, tail: *mut JitPage) {
        (*(*this).jit_page).size = (*(*this).jit_page).size.wrapping_sub((*tail).size);
        // Move all allocations that are out of bounds.
        let it = MapJitAllocation::lower_bound::<(), ()>(&raw mut (*(*this).jit_page).allocations, &Self::end(this));
        MapJitAllocation::insert_first(
            &raw mut (*tail).allocations,
            it,
            MapJitAllocation::end_mut(&raw mut (*(*this).jit_page).allocations),
        );
        MapJitAllocation::erase_with_usize::<StlAllocator<TreeNodeJitAllocation>>(
            &raw mut (*(*this).jit_page).allocations,
            MapConstIteratorJitAllocation::from___value_type_tree_iterator(it),
            MapConstIteratorJitAllocation::from___value_type_tree_iterator(MapJitAllocation::end_mut(
                &raw mut (*(*this).jit_page).allocations,
            )),
        );
    }

    pub unsafe fn expand(this: *mut Self, offset: usize) {
        (*(*this).jit_page).size = (*(*this).jit_page).size.wrapping_add(offset);
    }

    pub unsafe fn merge(this: *mut Self, next: *mut Self) {
        rt::dcheck!(Self::end(this) == Self::address(next));
        (*(*this).jit_page).size = (*(*this).jit_page).size.wrapping_add((*(*next).jit_page).size);
        (*(*next).jit_page).size = 0;
        MapJitAllocation::merge(&raw mut (*(*this).jit_page).allocations, &raw mut (*(*next).jit_page).allocations);
        // DCHECK(next.jit_page->allocations.empty());
    }

    pub unsafe fn register_allocation(
        this: *mut Self,
        mut addr: usize,
        size: usize,
        type_: JitAllocationType,
    ) -> *mut JitAllocation {
        // The data is untrusted from the pov of CFI, so the checks are security
        // sensitive.
        check_ge_2!(addr, (*this).address, c"addr >= address_");
        let offset = addr.wrapping_sub((*this).address);
        let end_offset = offset.wrapping_add(size);
        check_gt_3!(end_offset, offset, c"end_offset > offset");
        check_gt_3!((*(*this).jit_page).size, offset, c"jit_page_->size_ > offset");
        check_ge_2!((*(*this).jit_page).size, end_offset, c"jit_page_->size_ >= end_offset");
        check_for_region_overlap::<JitAllocation>(&raw const (*(*this).jit_page).allocations, addr, size);
        &raw mut (*MapIteratorJitAllocation::arrow(
            &MapJitAllocation::emplace::<
                *mut usize,
                JitAllocation,
                _,
                *mut JitAllocation,
                TreeNodeJitAllocation,
                (),
                (),
                unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>>,
                (),
            >(
                &raw mut (*(*this).jit_page).allocations, &raw mut addr, &mut JitAllocation::new(size, type_)
            )
            .first,
        ))
        .second
    }

    pub unsafe fn lookup_allocation(
        this: *mut Self,
        addr: usize,
        size: usize,
        type_: JitAllocationType,
    ) -> *mut JitAllocation {
        let it = MapJitAllocation::find_mut(&raw mut (*(*this).jit_page).allocations, &raw const addr);
        let _cmp = cmp_ne_impl_usize(it, MapJitAllocation::end_mut(&raw mut (*(*this).jit_page).allocations));
        rt::check!(_cmp, v8_fatal, c"it != jit_page_->allocations_.end()");
        check_eq_3!(
            (*MapIteratorJitAllocation::arrow(&raw const it)).second.size(),
            size,
            c"it->second.Size() == size"
        );
        let _cmp =
            cmp_eq_impl_jit_allocation_type((*MapIteratorJitAllocation::arrow(&raw const it)).second.type_(), type_);
        rt::check!(_cmp, v8_fatal, c"it->second.Type() == type");
        &raw mut (*MapIteratorJitAllocation::arrow(&raw const it)).second
    }

    pub unsafe fn contains(this: *const Self, addr: usize, size: usize, type_: JitAllocationType) -> bool {
        let it = MapJitAllocation::find_mut(&raw mut (*(*this).jit_page).allocations, &raw const addr);
        ne(it, MapJitAllocation::end_mut(&raw mut (*(*this).jit_page).allocations))
            && (*MapIteratorJitAllocation::arrow(&raw const it)).second.size() == size
            && (*MapIteratorJitAllocation::arrow(&raw const it)).second.type_() == type_
    }

    pub unsafe fn unregister_allocation(this: *mut Self, addr: usize) {
        // TODO(sroettger): check that the memory is not in use (scan shadow stacks).
        let _cmp = cmp_eq_impl_i32_lhs(
            MapJitAllocation::erase_value::<TreeNodeJitAllocation, StlAllocator<TreeNodeJitAllocation>>(
                &raw mut (*(*this).jit_page).allocations,
                &raw const addr,
            ),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"jit_page_->allocations_.erase(addr) == 1");
    }

    pub unsafe fn unregister_range(this: *mut Self, start: usize, size: usize) {
        let begin = MapJitAllocation::lower_bound::<(), ()>(&raw mut (*(*this).jit_page).allocations, &raw const start);
        let mut end = begin;
        while ne(end, MapJitAllocation::end_mut(&raw mut (*(*this).jit_page).allocations))
            && !allocation_is_behind_range(start, size, &raw const end)
        {
            MapIteratorJitAllocation::post_inc(&raw mut end, 0);
        }
        // TODO(sroettger): check that the memory is not in use (scan shadow stacks).
        MapJitAllocation::erase_with_usize::<StlAllocator<TreeNodeJitAllocation>>(
            &raw mut (*(*this).jit_page).allocations,
            MapConstIteratorJitAllocation::from___value_type_tree_iterator(begin),
            MapConstIteratorJitAllocation::from___value_type_tree_iterator(end),
        );
    }

    pub unsafe fn unregister_allocations_except(
        this: *mut Self,
        start: usize,
        size: usize,
        keep: *const vector<usize, allocator<usize>>,
    ) {
        // TODO(sroettger): check that the page is not in use (scan shadow stacks).
        rt::object!(keep_allocations = MapJitAllocation::construct());
        let mut keep_before =
            MapJitAllocation::lower_bound::<(), ()>(&raw mut (*(*this).jit_page).allocations, &raw const start);
        let keep_after = MapJitAllocation::lower_bound::<(), ()>(
            &raw mut (*(*this).jit_page).allocations,
            &start.wrapping_add(size),
        );
        // keep all allocations before the start address.
        if ne(keep_before, MapJitAllocation::begin_mut(&raw mut (*(*this).jit_page).allocations)) {
            MapIteratorJitAllocation::post_dec(&raw mut keep_before, 0);
            MapJitAllocation::insert_first(
                keep_allocations,
                MapJitAllocation::begin_mut(&raw mut (*(*this).jit_page).allocations),
                keep_before,
            );
        }
        // from the start address, keep only allocations passed in the vector
        let mut keep_iterator = vector::begin(keep);
        let mut it = keep_before;
        while ne(it, keep_after) {
            if eq_wrap_iter_wrap_iter(keep_iterator, vector::end(keep)) {
                break;
            }
            if (*MapIteratorJitAllocation::arrow(&raw const it)).first == *keep_iterator.deref() {
                MapJitAllocation::emplace_hint::<
                    *const usize,
                    *mut JitAllocation,
                    *const usize,
                    StlAllocator<TreeNodeJitAllocation>,
                >(
                    keep_allocations,
                    MapConstIteratorJitAllocation::from___value_type_tree_iterator(MapJitAllocation::end_mut(
                        keep_allocations,
                    )),
                    &raw const (*MapIteratorJitAllocation::arrow(&raw const it)).first,
                    &raw mut (*MapIteratorJitAllocation::arrow(&raw const it)).second,
                );
                __wrap_iter::post_inc(&raw mut keep_iterator, 0);
            }
            MapIteratorJitAllocation::post_inc(&raw mut it, 0);
        }
        let _cmp = cmp_eq_impl_15(keep_iterator, vector::end(keep));
        rt::check!(_cmp, v8_fatal, c"keep_iterator == keep.end()");
        // keep all allocations after the region
        MapJitAllocation::insert_first(
            keep_allocations,
            keep_after,
            MapJitAllocation::end_mut(&raw mut (*(*this).jit_page).allocations),
        );
        MapJitAllocation::swap(&raw mut (*(*this).jit_page).allocations, keep_allocations);
    }

    pub unsafe fn start_of_allocation_at(
        this: *mut Self,
        inner_pointer: usize,
        type_: JitAllocationType,
    ) -> optional<usize> {
        let mut it =
            MapJitAllocation::upper_bound_mut_usize(&raw mut (*(*this).jit_page).allocations, &raw const inner_pointer);
        if map::eq(it, MapJitAllocation::begin_mut(&raw mut (*(*this).jit_page).allocations)) {
            return optional::<usize>::new_2();
        }
        MapIteratorJitAllocation::post_dec(&raw mut it, 0);
        let offset = inner_pointer.wrapping_sub((*MapIteratorJitAllocation::arrow(&raw const it)).first);
        if (*MapIteratorJitAllocation::arrow(&raw const it)).second.size() <= offset
            || (*MapIteratorJitAllocation::arrow(&raw const it)).second.type_() != type_
        {
            return optional::<usize>::new_2();
        }
        optional::from_value_2((*MapIteratorJitAllocation::arrow(&raw const it)).first)
    }

    pub unsafe fn allocation_containing(this: *mut Self, inner_pointer: usize) -> pair<usize, *mut JitAllocation> {
        let mut it =
            MapJitAllocation::upper_bound_mut_usize(&raw mut (*(*this).jit_page).allocations, &raw const inner_pointer);
        let _cmp = cmp_ne_impl_usize(it, MapJitAllocation::begin_mut(&raw mut (*(*this).jit_page).allocations));
        rt::check!(_cmp, v8_fatal, c"it != jit_page_->allocations_.begin()");
        MapIteratorJitAllocation::post_dec(&raw mut it, 0);
        let offset = inner_pointer.wrapping_sub((*MapIteratorJitAllocation::arrow(&raw const it)).first);
        check_gt_3!(
            (*MapIteratorJitAllocation::arrow(&raw const it)).second.size(),
            offset,
            c"it->second.Size() > offset"
        );
        pair::with_t1(
            (*MapIteratorJitAllocation::arrow(&raw const it)).first,
            &raw mut (*MapIteratorJitAllocation::arrow(&raw const it)).second,
        )
    }

    pub unsafe fn end_of_last_allocation(this: *mut Self) -> usize {
        if MapJitAllocation::empty(&raw const (*(*this).jit_page).allocations) {
            return (*this).address;
        }
        let last = MapJitAllocation::rbegin_mut(&raw mut (*(*this).jit_page).allocations);
        (*last.arrow_2::<*mut pair<usize, JitAllocation>>())
            .first
            .wrapping_add((*last.arrow_2::<*mut pair<usize, JitAllocation>>()).second.size())
    }
}

impl ThreadIsolation {
    /// Register a new JIT region.
    pub unsafe fn register_jit_page(mut address: usize, mut size: usize) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Adding new executable memory.".as_ptr()));
        let _guard = rt::scoped(MutexGuard::new(TRUSTED_DATA.jit_pages_mutex));
        check_for_region_overlap::<*mut JitPage>(TRUSTED_DATA.jit_pages, address, size);
        let mut jit_page = ptr::null_mut::<JitPage>();
        Self::construct_new_jit_page(&raw mut jit_page, &raw mut size);
        MapJitPage::emplace::<
            *mut usize,
            *mut *mut JitPage,
            _,
            _,
            TreeNodeJitPage,
            (),
            (),
            unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>>,
            (),
        >(TRUSTED_DATA.jit_pages, &raw mut address, &raw mut jit_page);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Unregister a JIT region that is about to be unmpapped.
    pub unsafe fn unregister_jit_page(address: usize, mut size: usize) {
        // TODO(sroettger): merge the write scopes higher up.
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Removing executable memory.".as_ptr()));
        let to_delete: *mut JitPage;
        {
            let _guard = rt::scoped(MutexGuard::new(TRUSTED_DATA.jit_pages_mutex));
            rt::object!(JitPageReference, jit_page = Self::lookup_jit_page_locked(address, size));
            // We're merging jit pages together, so potentially split them back up
            // if we're only freeing a subrange.

            let mut to_free_end = address.wrapping_add(size);
            let jit_page_end = JitPageReference::address(jit_page).wrapping_add(JitPageReference::size(jit_page));
            if to_free_end < jit_page_end {
                // There's a tail after the page that we release. Shrink the page and
                // add the tail to the map.
                let mut tail_size = jit_page_end.wrapping_sub(to_free_end);
                let mut tail = ptr::null_mut::<JitPage>();
                Self::construct_new_jit_page(&raw mut tail, &raw mut tail_size);
                JitPageReference::shrink(jit_page, tail);
                MapJitPage::emplace::<
                    *mut usize,
                    *mut *mut JitPage,
                    _,
                    _,
                    TreeNodeJitPage,
                    (),
                    (),
                    unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>>,
                    (),
                >(TRUSTED_DATA.jit_pages, &raw mut to_free_end, &raw mut tail);
            }
            rt::dcheck!(
                to_free_end == JitPageReference::address(jit_page).wrapping_add(JitPageReference::size(jit_page))
            );
            if address == JitPageReference::address(jit_page) {
                // We remove the start of the region, just remove it from the map.
                to_delete = JitPageReference::jit_page(jit_page);
                MapJitPage::erase_value::<TreeNodeJitPage, StlAllocator<TreeNodeJitPage>>(
                    TRUSTED_DATA.jit_pages,
                    &raw const address,
                );
            } else {
                // Otherwise, we need to shrink the region.
                rt::dcheck!(address > JitPageReference::address(jit_page));
                let mut tail = ptr::null_mut::<JitPage>();
                Self::construct_new_jit_page(&raw mut tail, &raw mut size);
                JitPageReference::shrink(jit_page, tail);
                to_delete = tail;
            }
        }
        Self::delete(to_delete);
    }

    /// Make a page executable. Needs to be registered first. Should only be called
    /// if enabled() is true.
    pub unsafe fn make_executable(address: usize, size: usize) -> bool {
        rt::dcheck!(Self::enabled());
        // TODO(sroettger): ensure that this can only happen at prcoess startup.

        MemoryProtectionKey::set_permissions_and_key(
            AddressRegion::with_address(address, size),
            PagePermissions::ReadWriteExecute,
            Self::pkey(),
        )
    }

    /// Register a new JIT allocation for tracking and return a writable reference
    /// to it. All writes should go through the returned WritableJitAllocation
    /// object since it will perform additional validation required for CFI.
    pub unsafe fn register_jit_allocation(
        ret: *mut WritableJitAllocation,
        obj: usize,
        size: usize,
        type_: JitAllocationType,
        enforce_write_api: bool,
    ) {
        WritableJitAllocation::construct(ret, obj, size, type_, JitAllocationSource::Register, enforce_write_api);
    }

    /// TODO(sroettger): remove this overwrite and use register_jit_allocation
    /// instead.
    pub unsafe fn register_instruction_stream_allocation(
        ret: *mut WritableJitAllocation,
        addr: usize,
        size: usize,
        enforce_write_api: bool,
    ) {
        Self::register_jit_allocation(ret, addr, size, JitAllocationType::InstructionStream, enforce_write_api);
    }

    /// Get writable reference to a previously registered allocation. All writes to
    /// executable memory need to go through one of these Writable* objects since
    /// this is where we perform CFI validation.
    /// If enforce_write_api is set, all writes to JIT memory need to go through
    /// this object.
    pub unsafe fn lookup_jit_allocation(
        ret: *mut WritableJitAllocation,
        addr: usize,
        size: usize,
        type_: JitAllocationType,
        enforce_write_api: bool,
    ) {
        WritableJitAllocation::construct(ret, addr, size, type_, JitAllocationSource::Lookup, enforce_write_api);
    }

    /// Register multiple consecutive allocations together.
    pub unsafe fn register_jit_allocations(
        mut start: usize,
        sizes: *const vector<usize, allocator<usize>>,
        type_: JitAllocationType,
    ) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Register bulk allocations.".as_ptr()));
        let mut total_size: usize = 0;
        for size in rt::values(vector::begin(sizes).__i, vector::end(sizes).__i) {
            total_size = total_size.wrapping_add(size);
        }
        let split_threshold: usize = 0x40000;
        let mut page_ref = rt::room!(JitPageReference);
        if total_size >= split_threshold {
            Self::split_jit_page(&raw mut page_ref, start, total_size);
        } else {
            Self::lookup_jit_page(&raw mut page_ref, start, total_size);
        }
        let _page_ref = rt::guard(&raw mut page_ref);
        for size in rt::values(vector::begin(sizes).__i, vector::end(sizes).__i) {
            JitPageReference::register_allocation(&raw mut page_ref, start, size, type_);
            start = start.wrapping_add(size);
        }
    }

    pub unsafe fn register_jit_allocation_for_testing(obj: usize, size: usize, type_: JitAllocationType) {
        {
            rt::temp!(t, WritableJitAllocation);
            Self::register_jit_allocation(t.p(), obj, size, type_, false);
            t.live();
        }
    }

    pub unsafe fn unregister_jit_allocation_for_testing(addr: usize, size: usize) {
        {
            rt::temp!(t, JitPageReference);
            Self::lookup_jit_page(t.p(), addr, size);
            JitPageReference::unregister_allocation(t.live(), addr);
        }
    }

    pub unsafe fn unregister_wasm_allocation(addr: usize, size: usize) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"UnregisterWasmAllocation".as_ptr()));
        {
            rt::temp!(t, JitPageReference);
            Self::lookup_jit_page(t.p(), addr, size);
            JitPageReference::unregister_allocation(t.live(), addr);
        }
    }

    pub unsafe fn split_jit_page(ret: *mut JitPageReference, addr: usize, size: usize) {
        let _guard = rt::scoped(MutexGuard::new(TRUSTED_DATA.jit_pages_mutex));
        Self::split_jit_page_locked(ret, addr, size);
    }

    pub unsafe fn split_jit_page_locked(ret: *mut JitPageReference, mut addr: usize, mut size: usize) {
        rt::object!(JitPageReference, jit_page = Self::lookup_jit_page_locked(addr, size));
        // Split the JitPage into upto three pages.
        let head_size = addr.wrapping_sub(JitPageReference::address(jit_page));
        let mut tail_size = JitPageReference::size(jit_page).wrapping_sub(size).wrapping_sub(head_size);
        if tail_size > 0 {
            let mut tail = ptr::null_mut::<JitPage>();
            Self::construct_new_jit_page(&raw mut tail, &raw mut tail_size);
            JitPageReference::shrink(jit_page, tail);
            MapJitPage::emplace::<
                usize,
                *mut *mut JitPage,
                *mut usize,
                _,
                TreeNodeJitPage,
                (),
                (),
                unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>>,
                (),
            >(TRUSTED_DATA.jit_pages, &mut addr.wrapping_add(size), &raw mut tail);
        }
        if head_size > 0 {
            let mut mid = ptr::null_mut::<JitPage>();
            Self::construct_new_jit_page(&raw mut mid, &raw mut size);
            JitPageReference::shrink(jit_page, mid);
            // Defense in depth: the cut should not be in the middle of a code object.
            check!(
                JitPageReference::end_of_last_allocation(jit_page) <= JitPageReference::end(jit_page),
                c"jit_page.EndOfLastAllocation() <= jit_page.End()"
            );
            MapJitPage::emplace::<
                *mut usize,
                *mut *mut JitPage,
                _,
                _,
                TreeNodeJitPage,
                (),
                (),
                unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>>,
                (),
            >(TRUSTED_DATA.jit_pages, &raw mut addr, &raw mut mid);
            JitPageReference::construct(ret, mid, addr);
            return;
        }
        *ret = JitPageReference::new_move(jit_page);
    }

    pub unsafe fn split_jit_pages(
        ret: *mut pair<JitPageReference, JitPageReference>,
        addr1: usize,
        size1: usize,
        addr2: usize,
        size2: usize,
    ) {
        if addr1 > addr2 {
            rt::object!(pair<JitPageReference, JitPageReference>, reversed_pair = Self::split_jit_pages(addr2, size2, addr1, size1));
            *ret = pair::with_u1_move_3(&raw mut (*reversed_pair).second, &raw mut (*reversed_pair).first);
            return;
        }
        // Make sure there's no overlap. split_jit_page_locked will do additional checks
        // that the sizes don't overflow.
        check_le!(addr1.wrapping_add(size1), addr2, c"addr1 + size1 <= addr2");
        let _guard = rt::scoped(MutexGuard::new(TRUSTED_DATA.jit_pages_mutex));
        *ret = {
            rt::temp!(t, JitPageReference);
            rt::temp!(t_2, JitPageReference);
            Self::split_jit_page_locked(t.p(), addr1, size1);
            pair::<JitPageReference, JitPageReference>::with_u1_move_3::<*mut JitPageReference>(t.live(), {
                Self::split_jit_page_locked(t_2.p(), addr2, size2);
                t_2.live()
            })
        };
    }

    pub unsafe fn start_of_jit_allocation_at(inner_pointer: usize, type_: JitAllocationType) -> optional<usize> {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"StartOfJitAllocationAt".as_ptr()));
        rt::object!(OptionalJitPageReference, page = Self::try_lookup_jit_page(inner_pointer, 1));
        if !OptionalJitPageReference::to_bool(page) {
            return optional::<usize>::new_2();
        }
        JitPageReference::start_of_allocation_at(OptionalJitPageReference::arrow_mut_2(page), inner_pointer, type_)
    }

    /// Write-protect a given range of memory. Address and size need to be page
    /// aligned.
    pub unsafe fn write_protect_memory(addr: usize, size: usize, page_permissions: PageAllocatorPermission) -> bool {
        if !Self::enabled() {
            return true;
        }
        MemoryProtectionKey::set_permissions_and_key(
            AddressRegion::with_address(addr, size),
            PagePermissions::NoAccess,
            Self::pkey(),
        )
    }

    /// Try to lookup the start of a jit allocation from inside a signal handler,
    /// returning std::nullopt if a required lock is already held.
    pub unsafe fn try_lookup_start_of_jit_allocation_at(
        inner_pointer: usize,
        type_: JitAllocationType,
    ) -> optional<usize> {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"TryLookupStartOfJitAllocationAt".as_ptr()));
        rt::object!(OptionalJitPageReference, page = Self::try_lookup_jit_page_without_blocking(inner_pointer));
        if !OptionalJitPageReference::to_bool(page) {
            return optional::<usize>::new_2();
        }
        JitPageReference::start_of_allocation_at(OptionalJitPageReference::arrow_mut_2(page), inner_pointer, type_)
    }
}

impl WritableJitAllocation {
    pub unsafe fn for_instruction_stream(ret: *mut Self, istream: Tagged<InstructionStream>) {
        Self::construct(
            ret,
            HeapObject::address(istream.arrow() as *const HeapObject),
            InstructionStream::size(istream.arrow()) as usize,
            JitAllocationType::InstructionStream,
            JitAllocationSource::Lookup,
            false,
        );
    }

    pub unsafe fn update_wasm_code_pointer(this: *mut Self, code_pointer: WasmCodePointer, signature_hash: usize) {
        let mut write_scope = rt::room!(OptionalRwxMemoryWriteScope);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        WasmCodePointerTable::update_entrypoint_unlocked(
            get_process_wide_wasm_code_pointer_table(),
            code_pointer,
            (*this).address,
            signature_hash,
        );
    }
}

impl ThreadIsolation {
    /// A special case of lookup_jit_allocation since in Wasm, we sometimes have to
    /// unlock two allocations (jump tables) together.
    pub unsafe fn lookup_jump_table_allocations(
        ret: *mut WritableJumpTablePair,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
    ) {
        WritableJumpTablePair::construct(
            ret,
            jump_table_address,
            jump_table_size,
            far_jump_table_address,
            far_jump_table_size,
        );
    }
}

impl WritableJumpTablePair {
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference>::destroy_jit_page_reference(&raw mut (*this).jump_table_pages);
        RwxMemoryWriteScope::destroy(&raw mut (*this).write_scope);
        WritableJitAllocation::destroy(&raw mut (*this).writable_far_jump_table);
        WritableJitAllocation::destroy(&raw mut (*this).writable_jump_table);
    }

    pub unsafe fn construct_with_for_testing_tag(
        this: *mut Self,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
        p5: ForTestingTag,
    ) {
        WritableJitAllocation::for_non_executable_memory(
            &raw mut (*this).writable_jump_table,
            jump_table_address,
            jump_table_size,
            JitAllocationType::WasmJumpTable,
        );
        WritableJitAllocation::for_non_executable_memory(
            &raw mut (*this).writable_far_jump_table,
            far_jump_table_address,
            far_jump_table_size,
            JitAllocationType::WasmFarJumpTable,
        );
        _ = RwxMemoryWriteScope::new(c"for testing".as_ptr());
        (*this).jump_table_pages = optional_2::new();
    }

    pub unsafe fn for_testing(
        ret: *mut Self,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
    ) {
        Self::construct_with_for_testing_tag(
            ret,
            jump_table_address,
            jump_table_size,
            far_jump_table_address,
            far_jump_table_size,
            ForTestingTag { _empty: 0 },
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/common/code_memory_access.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
