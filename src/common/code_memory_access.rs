// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/code-memory-access-inl.h, src/common/code-memory-access.cc, src/common/code-memory-access.h

use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_platform::{PageAllocatorPermission, PagePermissions, ThreadIsolatedAllocator};
use crate::lib::map;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::functional::less;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::{
    MapConstIteratorJitAllocation, MapConstIteratorJitPage, MapIteratorJitAllocation, MapJitAllocation, MapJitPage,
    __map_value_compare, eq_tree_const_iterator, ne,
};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    OptionalJitPageReference, OptionalMoveBaseJitPageReference, OptionalMutexGuard, OptionalRwxMemoryWriteScope,
    __optional_destruct_base, __optional_storage_base, optional, optional_2,
};
use crate::lib::tree::{LowerUpperBoundUniqueImpl, TreeNodeJitAllocation, TreeNodeJitPage, __tree, __tree_node};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::opaque::__value_type;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_ge, check_gt, check_le, check_not_null, cmp_eq_impl_7, cmp_ge_impl_i32,
    unreachable, v8_fatal,
};
use crate::src::base::memory::{memory, write_unaligned_value};
use crate::src::base::platform::memory_protection_key::{MemoryProtectionKey, MemoryProtectionKeyPermission};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::common::globals::{CLEARED_FREE_MEMORY_VALUE, RelaxedStoreTag, ReleaseStoreTag, WasmCodePointer};
use crate::src::common::ptr_compr::{TrustedSpaceCompressionScheme, write_maybe_unaligned_value};
use crate::src::copies::base::logging::cmp_ne_impl_usize;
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
use crate::src::wasm::wasm_code_pointer_table::get_process_wide_wasm_code_pointer_table;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::New;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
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
    /// Whether the memory was writable before this scope, so that it has to stay
    /// writable after it.
    pub nested: bool,
}

impl rt::Destroy for RwxMemoryWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RwxMemoryWriteScope) { RwxMemoryWriteScope::destroy(&*this) }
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
    pub unsafe fn allocate(&self, n: usize) -> Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>> {
        if ThreadIsolation::enabled() {
            ThreadIsolation::allocator()
                .cast::<DefaultThreadIsolatedAllocator>()
                .allocate(n.wrapping_mul(size_of::<__tree_node<__value_type<usize, T>, pair<usize, T>>>()))
                .cast()
        } else {
            rt::operator_new(n.wrapping_mul(size_of::<__tree_node<__value_type<usize, T>, pair<usize, T>>>())).cast()
        }
    }

    #[inline]
    pub unsafe fn deallocate(&self, ptr: Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>, n: usize) {
        if ThreadIsolation::enabled() {
            ThreadIsolation::allocator().cast::<DefaultThreadIsolatedAllocator>().free(ptr.cast());
        } else {
            rt::operator_delete(ptr.cast::<rt::c_void>());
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
    pub jit_page: Ptr<JitPage>,
    /// We get the address from the key of the map when we do a JitPage lookup.
    /// We can save some memory by storing it as part of the reference instead.
    pub address: usize,
}

impl JitPageReference {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { page_lock: MutexGuard::new_move(other.page_lock.p()), jit_page: other.jit_page, address: other.address }
    }

    #[inline]
    pub unsafe fn address(&self) -> usize { self.address }

    #[inline]
    pub unsafe fn end(&self) -> usize { self.address().wrapping_add(self.size()) }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.jit_page.allocations.empty() }

    #[inline]
    pub unsafe fn jit_page(&self) -> Ptr<JitPage> { self.jit_page }
}

impl rt::Destroy for JitPageReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut JitPageReference) { JitPageReference::destroy(&*this) }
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
    pub unsafe fn construct(&self, size: usize) {
        self.mutex.construct();
        self.allocations.construct();
        self.m().size = size;
    }
}

/// The TrustedData needs to be page aligned so that we can protect it using
/// per-thread memory permissions (e.g. pkeys on x64).
#[repr(C, align(4096))]
#[derive(Clone, Copy)]
pub struct TrustedData {
    pub allocator: Ptr<ThreadIsolatedAllocator>,
    pub pkey: i32,
    pub jit_pages_mutex: Ptr<Mutex>,
    pub jit_pages: Ptr<MapJitPage>,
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
    pub unsafe fn destroy(&self) { self.page_lock.destroy(); }
}

impl ThreadIsolation {
    #[inline]
    pub unsafe fn allocator() -> Ptr<ThreadIsolatedAllocator> { TRUSTED_DATA.allocator }
}

impl TrustedData {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().allocator = Ptr::null();
        self.m().pkey = -1;
        self.m().initialized = false;
    }
}

rt::forward!(StlAllocator<pair<usize, JitAllocation>> as New<StlAllocator<TreeNodeJitAllocation>, TreeNodeJitAllocation>: new(p1: StlAllocator<TreeNodeJitAllocation>) -> Self = Self::new);
rt::forward!(JitPageReference as NewWithZone<Ptr<JitPageReference>, false, (), (), (), false>: new(other: Ptr<JitPageReference>) -> Self = Self::new_move);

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
    pub unsafe fn size(&self) -> usize { self.allocation.size() }
}

impl rt::Destroy for WritableJitAllocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableJitAllocation) { WritableJitAllocation::destroy(&*this) }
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
    pub unsafe fn address(&self) -> usize { self.address }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.size }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableJitPage {
    pub write_scope: RwxMemoryWriteScope,
    pub page_ref: JitPageReference,
}

impl WritableJitPage {
    #[inline]
    pub unsafe fn empty(&self) -> bool { self.page_ref.empty() }
}

impl rt::Destroy for WritableJitPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableJitPage) { WritableJitPage::destroy(&*this) }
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
    pub jump_table_pages: optional<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference>,
}

/// This constructor is only used for testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForTestingTag {
    pub _empty: u8,
}

impl WritableJumpTablePair {
    #[inline]
    pub unsafe fn jump_table(&self) -> Ptr<WritableJitAllocation> { self.writable_jump_table.p() }

    #[inline]
    pub unsafe fn far_jump_table(&self) -> Ptr<WritableJitAllocation> { self.writable_far_jump_table.p() }
}

impl rt::Destroy for WritableJumpTablePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableJumpTablePair) { WritableJumpTablePair::destroy(&*this) }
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
    pub unsafe fn new(comment: Ptr<i8>) -> Self { Self { _empty: 0 } }
}

rt::forward!(NopRwxMemoryWriteScope as segmented_table::New<i8>: new(comment: Ptr<i8>) -> Self = Self::new);

/// Same as the RwxMemoryWriteScope but without inlining the code.
/// This is a workaround for component build issue (crbug/1316800), when
/// a thread_local value can't be properly exported.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RwxMemoryWriteScopeForTesting {
    pub base: RwxMemoryWriteScope,
}

rt::derives!(RwxMemoryWriteScopeForTesting, base: RwxMemoryWriteScope);

impl rt::Destroy for RwxMemoryWriteScopeForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut RwxMemoryWriteScopeForTesting) { RwxMemoryWriteScopeForTesting::destroy(&*this) }
}

impl RwxMemoryWriteScope {
    // Include the non-inl header before the rest of the headers.

    /// The comment argument is used only for ensuring that explanation about why
    /// the scope is needed is given at particular use case.
    #[inline(always)]
    pub unsafe fn new(comment: Ptr<i8>) -> Self {
        let mut this = Self { nested: false };
        if !V8_FLAGS.jitless.to_value() || V8_FLAGS.force_memory_protection_keys.to_value() {
            // Reading the permission is much cheaper than changing it.
            if Self::is_supported() && Self::is_pku_writable() {
                this.nested = true;
                return this;
            }
            Self::set_writable();
        }
        this
    }
}

rt::forward!(RwxMemoryWriteScope as segmented_table::New<i8>: new(comment: Ptr<i8>) -> Self = Self::new);

impl RwxMemoryWriteScope {
    #[inline(always)]
    pub unsafe fn destroy(&self) {
        if self.nested {
            return;
        }
        if !V8_FLAGS.jitless.to_value() || V8_FLAGS.force_memory_protection_keys.to_value() {
            Self::set_executable();
        }
    }
}

impl WritableJitAllocation {
    #[inline(always)]
    pub unsafe fn destroy(&self) {
        self.page_ref.destroy();
        self.write_scope.destroy();
    }

    #[inline(always)]
    pub unsafe fn construct(
        &self,
        addr: usize,
        size: usize,
        type_: JitAllocationType,
        source: JitAllocationSource,
        enforce_write_api: bool,
    ) {
        self.m().address = addr;
        self.m().write_scope =
            OptionalRwxMemoryWriteScope::with_value(Ptr::new(rt::literal(b"WritableJitAllocation\0")));
        self.m().page_ref = {
            rt::object!(JitPageReference, t = ThreadIsolation::lookup_jit_page(addr, size));
            OptionalJitPageReference::from_value(t)
        };
        self.m().allocation = *if matches!(source, JitAllocationSource::Register) {
            self.page_ref.arrow_mut_2().register_allocation(addr, size, type_)
        } else {
            self.page_ref.arrow_mut_2().lookup_allocation(addr, size, type_)
        };
        self.m().enforce_write_api = enforce_write_api;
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
    pub unsafe fn for_non_executable_memory(ret: Ptr<Self>, addr: usize, size: usize, type_: JitAllocationType) {
        *ret.m() = Self::with_type(addr, size, type_, false);
    }

    /// Used for patchable baseline JIT.
    #[inline(always)]
    pub unsafe fn new(addr: usize, size: usize) -> Self {
        Self {
            address: addr,
            write_scope: OptionalRwxMemoryWriteScope::with_value(Ptr::new(rt::literal(b"WritableJitAllocation\0"))),
            page_ref: OptionalJitPageReference::new(),
            allocation: JitAllocation::new(size, JitAllocationType::InstructionStream),
            enforce_write_api: false,
        }
    }

    #[inline(always)]
    pub unsafe fn for_patchable_baseline_jit(ret: Ptr<Self>, addr: usize, size: usize) {
        *ret.m() = Self::new(addr, size);
    }

    /// In DEBUG mode, we only make RWX memory writable during the write operations
    /// themselves to ensure that all writes go through this object.
    /// This function returns a write scope that can be used for these writes.
    #[inline(always)]
    pub unsafe fn write_scope_for_api_enforcement(&self, ret: Ptr<OptionalRwxMemoryWriteScope>) {
        *ret.m() = OptionalRwxMemoryWriteScope::new();
    }
}

impl WritableJumpTablePair {
    #[inline(always)]
    pub unsafe fn construct(
        &self,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
    ) {
        self.m().writable_jump_table = WritableJitAllocation::with_type(
            jump_table_address,
            jump_table_size,
            JitAllocationType::WasmJumpTable,
            true,
        );
        self.m().writable_far_jump_table = WritableJitAllocation::with_type(
            far_jump_table_address,
            far_jump_table_size,
            JitAllocationType::WasmFarJumpTable,
            true,
        );
        self.m().write_scope = RwxMemoryWriteScope::new(c"WritableJumpTablePair".p());
        self.m().jump_table_pages = {
            rt::object!(pair<JitPageReference, JitPageReference>, t = ThreadIsolation::split_jit_pages(far_jump_table_address, far_jump_table_size, jump_table_address, jump_table_size));
            optional::<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference>::from_value_jit_page_reference(t)
        };
        check!(self.jump_table_pages.value_mut().second.contains(jump_table_address, jump_table_size, JitAllocationType::WasmJumpTable), c"jump_table_pages_.value().second.Contains( jump_table_address, jump_table_size, ThreadIsolation::JitAllocationType::kWasmJumpTable)");
        check!(self.jump_table_pages.value_mut().first.contains(far_jump_table_address, far_jump_table_size, JitAllocationType::WasmFarJumpTable), c"jump_table_pages_.value().first.Contains( far_jump_table_address, far_jump_table_size, ThreadIsolation::JitAllocationType::kWasmFarJumpTable)");
    }
}

impl WritableJitAllocation {
    /// Writes a header slot either as a primitive or as a Tagged value.
    /// Important: this function will not trigger a write barrier by itself,
    /// since we want to keep the code running with write access to executable
    /// memory to a minimum. You should trigger the write barriers after this
    /// function goes out of scope.
    #[inline(always)]
    pub unsafe fn write_header_slot_u32(&self, value: u32) {
        rt::object!(OptionalRwxMemoryWriteScope, mut write_scope = self.write_scope_for_api_enforcement());
        // This assert is no strict requirement, it just guards against
        // non-implemented functionality.
        write_maybe_unaligned_value(self.address.wrapping_add(12), value);
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_map_word(&self, value: MapWord) {
        rt::object!(OptionalRwxMemoryWriteScope, mut write_scope = self.write_scope_for_api_enforcement());
        // This assert is no strict requirement, it just guards against
        // non-implemented functionality.
        <TaggedField<MapWord>>::relaxed_store_map_word(HeapObject::from_address(self.address), value);
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_smi(&self, value: TaggedSmi, p2: ReleaseStoreTag) {
        rt::object!(OptionalRwxMemoryWriteScope, mut write_scope = self.write_scope_for_api_enforcement());
        // These asserts are no strict requirements, they just guard against
        // non-implemented functionality.
        <TaggedField<Smi, 4>>::release_store(HeapObject::from_address(self.address), value);
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_map(&self, value: Tagged<Map>, p2: RelaxedStoreTag) {
        rt::object!(OptionalRwxMemoryWriteScope, mut write_scope = self.write_scope_for_api_enforcement());
        <TaggedField<Map>>::relaxed_store_map_word(HeapObject::from_address(self.address), value);
    }

    #[inline(always)]
    pub unsafe fn write_protected_pointer_header_slot<T_2: Copy, const OFFSET: usize, T: Copy, const N: i32>(
        &self,
        value: T,
        p2: RelaxedStoreTag,
    ) where
        TaggedField<T_2, N, TrustedSpaceCompressionScheme>: RelaxedStore<T, OFFSET>,
    {
        rt::object!(OptionalRwxMemoryWriteScope, mut write_scope = self.write_scope_for_api_enforcement());
        <TaggedField<T_2, N, TrustedSpaceCompressionScheme> as RelaxedStore<T, OFFSET>>::relaxed_store(
            HeapObject::from_address(self.address),
            value,
        );
    }

    #[inline(always)]
    pub unsafe fn write_unaligned_value<T: Copy>(&self, address: usize, value: T) {
        rt::object!(OptionalRwxMemoryWriteScope, mut write_scope = self.write_scope_for_api_enforcement());
        // DCHECK_GE(address, address);
        // DCHECK_LT(address - address, size());
        write_unaligned_value(address, value);
    }

    #[inline(always)]
    pub unsafe fn write_value<T: Copy>(&self, address: usize, value: T) {
        rt::object!(OptionalRwxMemoryWriteScope, mut write_scope = self.write_scope_for_api_enforcement());
        // DCHECK_GE(address, address);
        // DCHECK_LT(address - address, size());
        *memory::<T>(address).m() = value;
    }
}

pub trait RelaxedStore<T, const N: usize>: Sized {
    unsafe fn relaxed_store(host: TaggedHeapObject, value: T);
}

impl WritableJitAllocation {
    #[inline(always)]
    pub unsafe fn write_protected_pointer_header_slot_code(&self, value: Tagged<Code>, p2: ReleaseStoreTag) {
        rt::object!(OptionalRwxMemoryWriteScope, mut write_scope = self.write_scope_for_api_enforcement());
        TaggedField::<Code, 4, TrustedSpaceCompressionScheme>::release_store(
            HeapObject::from_address(self.address),
            value,
        );
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_usize(&self, address: usize, value: TaggedObject, tag: RelaxedStoreTag) {
        let _cmp = matches!(self.allocation.type_(), JitAllocationType::InstructionStream);
        rt::check!(_cmp, v8_fatal, c"allocation_.Type() == ThreadIsolation::JitAllocationType::kInstructionStream");
        let offset = address.wrapping_sub(self.address);
        match offset {
            4 /* kCodeOffset */ => {
                self.write_protected_pointer_header_slot::<Object, 4, _, 4>(value, tag);
            }
            8 /* kRelocationInfoOffset */ => {
                self.write_protected_pointer_header_slot::<Object, 8, _, 8>(value, tag);
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline(always)]
    pub unsafe fn write_value_usize(&self, address: usize, value: usize, p3: RelaxedStoreTag) {
        rt::object!(OptionalRwxMemoryWriteScope, mut write_scope = self.write_scope_for_api_enforcement());
        // DCHECK_GE(address, address);
        // DCHECK_LT(address - address, size());
        Ptr::new(address as *mut atomic<usize, __atomic_base<usize>>).store(value, MEMORY_ORDER_RELAXED);
    }

    /// copy_code and copy_data have the same implementation at the moment, but
    /// they will diverge once we implement validation.
    #[inline(always)]
    pub unsafe fn copy_code(&self, dst_offset: usize, src: Ptr<u8>, num_bytes: usize) {
        rt::object!(OptionalRwxMemoryWriteScope, mut write_scope = self.write_scope_for_api_enforcement());
        copy_bytes(Ptr::new(self.address.wrapping_add(dst_offset) as *mut u8), src, num_bytes);
    }

    #[inline(always)]
    pub unsafe fn copy_data(&self, dst_offset: usize, src: Ptr<u8>, num_bytes: usize) {
        rt::object!(OptionalRwxMemoryWriteScope, mut write_scope = self.write_scope_for_api_enforcement());
        copy_bytes(Ptr::new(self.address.wrapping_add(dst_offset) as *mut u8), src, num_bytes);
    }

    #[inline(always)]
    pub unsafe fn clear_bytes(&self, offset: usize, len: usize) {
        rt::object!(OptionalRwxMemoryWriteScope, mut write_scope = self.write_scope_for_api_enforcement());
        rt::memset(Ptr::new(self.address.wrapping_add(offset) as *mut rt::c_void), 0i32, len);
    }
}

impl WritableJitPage {
    #[inline(always)]
    pub unsafe fn destroy(&self) {
        self.page_ref.destroy();
        self.write_scope.destroy();
    }

    #[inline(always)]
    pub unsafe fn construct(&self, addr: usize, size: usize) {
        self.m().write_scope = RwxMemoryWriteScope::new(c"WritableJitPage".p());
        ThreadIsolation::lookup_jit_page(self.page_ref.p(), addr, size);
    }

    #[inline(always)]
    pub unsafe fn lookup_allocation_containing(&self, ret: Ptr<WritableJitAllocation>, addr: usize) {
        let pair = self.page_ref.allocation_containing(addr);
        *ret.m() = WritableJitAllocation::with_type(pair.first, pair.second.size(), pair.second.type_(), false);
    }

    #[inline(always)]
    pub unsafe fn free_range(&self, ret: Ptr<WritableFreeSpace>, addr: usize, size: usize) {
        self.page_ref.unregister_range(addr, size);
        *ret.m() = WritableFreeSpace::new(addr, size, true);
    }
}

impl WritableFreeSpace {
    /// This function can be used to create a WritableFreeSpace object for
    /// non-executable memory only, i.e. it won't perform CFI validation and
    /// doesn't unlock the code space.
    /// For executable memory, use the WritableJitPage::free_range function.
    #[inline(always)]
    pub unsafe fn for_non_executable_memory(ret: Ptr<Self>, addr: usize, size: usize) {
        *ret.m() = Self::new(addr, size, false);
    }

    #[inline(always)]
    pub unsafe fn new(addr: usize, size: usize, executable: bool) -> Self {
        Self { address: addr, size: size as i32, executable }
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_map(&self, value: Tagged<Map>, p2: RelaxedStoreTag) {
        let object = HeapObject::from_address(self.address);
        // TODO(v8:13355): add validation before the write.
        <TaggedField<Map>>::relaxed_store_map_word(object, value);
    }

    #[inline(always)]
    pub unsafe fn write_header_slot<const OFFSET: usize, const N: i32>(&self, value: TaggedSmi, p2: RelaxedStoreTag) {
        let object = HeapObject::from_address(self.address);
        // TODO(v8:13355): add validation before the write.
        <TaggedField<Smi, N>>::relaxed_store_smi::<OFFSET>(object, value);
    }

    pub unsafe fn clear_tagged<const OFFSET: usize>(&self, count: usize) {
        let start = self.address.wrapping_add(OFFSET);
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

pub unsafe fn start_trusted_data() { TRUSTED_DATA.p().construct(); }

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
    pub unsafe fn construct(&self) {
        *self.p().cast::<RwxMemoryWriteScope>().m() = RwxMemoryWriteScope::new(c"For Testing".p());
    }

    pub unsafe fn destroy(&self) { RwxMemoryWriteScope::destroy(self); }
}

impl ThreadIsolation {
    pub unsafe fn enabled() -> bool { !Self::allocator().is_null() }

    #[cfg(not(feature = "libv8.so"))]
    /// Allocate and construct C++ objects using memory backed by the
    /// ThreadIsolated allocator.
    pub unsafe fn construct_new_usize(ptr: Ptr<Ptr<MapJitPage>>) {
        if Self::enabled() {
            *ptr.m() = TRUSTED_DATA
                .allocator
                .cast::<DefaultThreadIsolatedAllocator>()
                .allocate(size_of::<MapJitPage>())
                .cast();
            if (*ptr).is_null() {
                return;
            }
            (*ptr).construct();
        } else {
            let p = rt::operator_new(size_of::<MapJitPage>()).cast::<MapJitPage>();
            p.construct();
            *ptr.m() = p;
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct_new_mutex(ptr: Ptr<Ptr<Mutex>>) {
        if Self::enabled() {
            *ptr.m() =
                TRUSTED_DATA.allocator.cast::<DefaultThreadIsolatedAllocator>().allocate(size_of::<Mutex>()).cast();
            if (*ptr).is_null() {
                return;
            }
            (*ptr).construct();
        } else {
            let p = rt::operator_new(size_of::<Mutex>()).cast::<Mutex>();
            p.construct();
            *ptr.m() = p;
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct_new_jit_page(ptr: Ptr<Ptr<JitPage>>, args: Ptr<usize>) {
        if Self::enabled() {
            *ptr.m() =
                TRUSTED_DATA.allocator.cast::<DefaultThreadIsolatedAllocator>().allocate(size_of::<JitPage>()).cast();
            if (*ptr).is_null() {
                return;
            }
            (*ptr).construct(*args);
        } else {
            let p = rt::operator_new(size_of::<JitPage>()).cast::<JitPage>();
            p.construct(*args);
            *ptr.m() = p;
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn delete_usize(ptr: Ptr<MapJitPage>) {
        if Self::enabled() {
            ptr.destroy_3::<StlAllocator<TreeNodeJitPage>>();
            TRUSTED_DATA.allocator.cast::<DefaultThreadIsolatedAllocator>().free(ptr.cast());
        } else if !ptr.is_null() {
            ptr.destroy_3::<StlAllocator<TreeNodeJitPage>>();
            rt::operator_delete(ptr.cast::<rt::c_void>());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn delete_mutex(ptr: Ptr<Mutex>) {
        if Self::enabled() {
            ptr.destroy();
            TRUSTED_DATA.allocator.cast::<DefaultThreadIsolatedAllocator>().free(ptr.cast());
        } else if !ptr.is_null() {
            ptr.destroy();
            rt::operator_delete(ptr.cast::<rt::c_void>());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn delete_jit_page(ptr: Ptr<JitPage>) {
        if Self::enabled() {
            ptr.destroy();
            TRUSTED_DATA.allocator.cast::<DefaultThreadIsolatedAllocator>().free(ptr.cast());
        } else if !ptr.is_null() {
            ptr.destroy();
            rt::operator_delete(ptr.cast::<rt::c_void>());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn initialize(thread_isolated_allocator: Ptr<ThreadIsolatedAllocator>) {
        TRUSTED_DATA.p().m().initialized = true;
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
            TRUSTED_DATA.p().m().allocator = thread_isolated_allocator;
            TRUSTED_DATA.p().m().pkey = TRUSTED_DATA.allocator.dyn_pkey();
            // We need to inform our MemoryProtectionKey class that there was an
            // externally-allocated pkey that we will be using. This is necessary for
            // signal handlers to have access to memory protected with this key. For
            // more details see https://crbug.com/416209124.
            MemoryProtectionKey::register_externally_allocated_key(TRUSTED_DATA.pkey);
        }
        {
            // We need to allocate the memory for jit page tracking even if we don't
            // enable the ThreadIsolation protections.
            let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Initialize thread isolation.".p()));
            Self::construct_new_mutex(TRUSTED_DATA.p().jit_pages_mutex.p());
            Self::construct_new_usize(TRUSTED_DATA.p().jit_pages.p());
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
        let _cmp = cmp_ge_impl_i32(0x1000, get_platform_page_allocator().commit_page_size());
        rt::check!(_cmp, v8_fatal, c"0x1000 >= GetPlatformPageAllocator()->CommitPageSize()");
        // TODO(sroettger): make this immutable once there's OS support.
        let success = MemoryProtectionKey::set_permissions_and_key(
            AddressRegion::with_address(TRUSTED_DATA.p().raw() as usize, size_of::<TrustedData>()),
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
            check!(MemoryProtectionKey::set_permissions_and_key(AddressRegion::with_address(TRUSTED_DATA.p().raw() as usize, size_of::<TrustedData>()), PagePermissions::ReadWrite, MemoryProtectionKey::DEFAULT_PROTECTION_KEY), c"base::MemoryProtectionKey::SetPermissionsAndKey( {reinterpret_cast<Address>(&trusted_data_), sizeof(trusted_data_)}, PagePermissions::kReadWrite, base::MemoryProtectionKey::kDefaultProtectionKey)");
        }
        check_not_null!(TRUSTED_DATA.jit_pages, c"(trusted_data_.jit_pages_) != nullptr");
        check!(TRUSTED_DATA.jit_pages.empty(), c"trusted_data_.jit_pages_->empty()");
        Self::delete_usize(TRUSTED_DATA.jit_pages);
        check_not_null!(TRUSTED_DATA.jit_pages_mutex, c"(trusted_data_.jit_pages_mutex_) != nullptr");
        Self::delete_mutex(TRUSTED_DATA.jit_pages_mutex);
    }

    pub unsafe fn lookup_jit_page_locked(ret: Ptr<JitPageReference>, addr: usize, size: usize) {
        rt::object!(OptionalJitPageReference, jit_page = Self::try_lookup_jit_page_locked(addr, size));
        check!(
            __optional_storage_base::<JitPageReference, __optional_destruct_base<JitPageReference>>::has_value(
                &jit_page.base
            ),
            c"jit_page.has_value()"
        );
        *ret.m() = JitPageReference::new_move(jit_page.value_mut());
    }

    /// Lookup a JitPage that spans a given range. Note that JitPages are not
    /// required to align with OS pages. There are no minimum size requirements and
    /// we can split and merge them under the hood for performance optimizations.
    /// IOW, the returned JitPage is guaranteed to span the given range, but
    /// doesn't need to be the exact previously registered JitPage.
    pub unsafe fn lookup_jit_page(ret: Ptr<JitPageReference>, addr: usize, size: usize) {
        let _guard = rt::scoped(MutexGuard::new(TRUSTED_DATA.jit_pages_mutex));
        Self::lookup_jit_page_locked(ret, addr, size);
    }

    /// Unlock a larger region. This allowsV us to lookup allocations in this
    /// region more quickly without switching the write permissions all the time.
    pub unsafe fn lookup_writable_jit_page(ret: Ptr<WritableJitPage>, addr: usize, size: usize) {
        ret.construct(addr, size);
    }

    pub unsafe fn try_lookup_jit_page(ret: Ptr<OptionalJitPageReference>, addr: usize, size: usize) {
        let _guard = rt::scoped(MutexGuard::new(TRUSTED_DATA.jit_pages_mutex));
        Self::try_lookup_jit_page_locked(ret, addr, size);
    }

    pub unsafe fn try_lookup_jit_page_without_blocking(ret: Ptr<OptionalJitPageReference>, addr: usize) {
        // Try to lock the pages mutex and the mutex of the page itself to prevent
        // potential deadlocks. The profiler can try to do a lookup from a signal
        // handler. If that signal handler runs while the thread locked one of these
        // mutexes, it would result in a deadlock.
        rt::object!(OptionalMutexGuard, mut guard = MutexGuard::try_lock(TRUSTED_DATA.jit_pages_mutex));
        if !guard.to_bool() {
            *ret.m() = OptionalJitPageReference::new();
            return;
        }
        // upper_bound gives us an iterator to the position after address.
        let it = TRUSTED_DATA.jit_pages.upper_bound_mut::<TreeNodeJitPage>(addr.p());
        // The previous page should be the one we're looking for.
        if map::eq(it, TRUSTED_DATA.jit_pages.begin_mut()) {
            *ret.m() = OptionalJitPageReference::new();
            return;
        }
        it.post_dec(0);
        rt::object!(
            OptionalJitPageReference,
            jit_page = JitPageReference::try_lock(it.arrow().second, it.arrow().first)
        );
        if !jit_page.to_bool() {
            *ret.m() = OptionalJitPageReference::new();
            return;
        }
        // If the address is not in the range of the jit page, return.
        if jit_page.arrow_mut_2().end() <= addr {
            *ret.m() = OptionalJitPageReference::new();
            return;
        }
        ret.construct_move(jit_page);
    }

    /// The caller needs to hold a lock of the jit_pages_mutex
    pub unsafe fn try_lookup_jit_page_locked(ret: Ptr<OptionalJitPageReference>, addr: usize, size: usize) {
        let end = addr.wrapping_add(size);
        check_gt!(end, addr, c"end > addr");
        // upper_bound gives us an iterator to the position after address.
        let it = TRUSTED_DATA.jit_pages.upper_bound_mut::<TreeNodeJitPage>(addr.p());
        // The previous page should be the one we're looking for.
        if map::eq(it, TRUSTED_DATA.jit_pages.begin_mut()) {
            *ret.m() = OptionalJitPageReference::new();
            return;
        }
        it.post_dec(0);
        rt::object!(jit_page = JitPageReference::construct(it.arrow().second, it.arrow().first));
        // If the address is not in the range of the jit page, return.
        if jit_page.end() <= addr {
            *ret.m() = OptionalJitPageReference::new();
            return;
        }
        if jit_page.end() >= end {
            *ret.m() = OptionalJitPageReference::from_value(jit_page);
            return;
        }
        // It's possible that the allocation spans multiple pages, merge them.
        let to_delete_start = *it.inc();
        while jit_page.end() < end && ne(it, TRUSTED_DATA.jit_pages.end_mut()) {
            {
                rt::object!(next_page = JitPageReference::construct(it.arrow().second, it.arrow().first));
                check_eq!(next_page.address(), jit_page.end(), c"next_page.Address() == jit_page.End()");
                jit_page.merge(next_page);
            }
            Self::delete_jit_page(it.arrow().second);
            it.post_inc(0);
        }
        TRUSTED_DATA.jit_pages.erase_with_usize::<StlAllocator<TreeNodeJitPage>>(
            MapConstIteratorJitPage::from___value_type_tree_iterator(to_delete_start),
            MapConstIteratorJitPage::from___value_type_tree_iterator(it),
        );
        if jit_page.end() < end {
            *ret.m() = OptionalJitPageReference::new();
            return;
        }
        *ret.m() = OptionalJitPageReference::from_value(jit_page);
    }
}

pub unsafe fn get_size(jit_page: Ptr<JitPage>) -> usize {
    rt::object!(t = JitPageReference::construct(jit_page, 0));
    t.size()
}

rt::forward!(Ptr<JitPage> as GetSize: get_size(jit_page: Self) -> usize = get_size);

pub unsafe fn get_size_jit_allocation(allocation: JitAllocation) -> usize { allocation.size() }

rt::forward!(JitAllocation as GetSize: get_size(allocation: Self) -> usize = get_size_jit_allocation);

pub trait GetSize: Sized {
    unsafe fn get_size(allocation: Self) -> usize;
}

pub unsafe fn check_for_region_overlap<T: Copy>(
    map: Ptr<map::map<usize, T, less<usize>, StlAllocator<pair<usize, T>>>>,
    addr: usize,
    size: usize,
) where
    __tree<
        __value_type<usize, T>,
        __map_value_compare<usize, pair<usize, T>, less<usize>>,
        StlAllocator<pair<usize, T>>,
    >: LowerUpperBoundUniqueImpl<usize>,
    T: GetSize,
{
    // The data is untrusted from the pov of CFI, so we check that there's no
    // overlaps with existing regions etc.
    check_ge!(addr.wrapping_add(size), addr, c"addr + size >= addr");
    // Find an entry in the map with key > addr
    let it = map.upper_bound::<__tree_node<__value_type<usize, T>, pair<usize, T>>>(addr.p());
    let is_begin = eq_tree_const_iterator(it, map.begin());
    let is_end = eq_tree_const_iterator(it, map.end());
    // Check for overlap with the next entry
    if !is_end {
        let next_addr = it.arrow().first;
        let offset = next_addr.wrapping_sub(addr);
        check_le!(size, offset, c"size <= offset");
    }
    // Check the previous entry for overlap
    if !is_begin {
        it.post_dec(0);
        let prev_addr = it.arrow().first;
        let prev_entry = it.arrow().second.p();
        let offset = addr.wrapping_sub(prev_addr);
        check_le!(<T as GetSize>::get_size(*prev_entry), offset, c"GetSize(prev_entry) <= offset");
    }
}

pub unsafe fn allocation_is_behind_range(
    range_start: usize,
    range_size: usize,
    it: Ptr<MapIteratorJitAllocation>,
) -> bool {
    let range_end = range_start.wrapping_add(range_size);
    let allocation_start = it.arrow().first;
    let allocation_size = it.arrow().second.size();
    let allocation_end = allocation_start.wrapping_add(allocation_size);
    if allocation_start >= range_end {
        return true;
    }
    check_le!(allocation_end, range_end, c"allocation_end <= range_end");
    false
}

impl JitPageReference {
    pub unsafe fn construct(&self, jit_page: Ptr<JitPage>, address: usize) {
        self.m().page_lock = MutexGuard::new(jit_page.mutex.p());
        self.m().jit_page = jit_page;
        self.m().address = address;
    }

    pub unsafe fn construct_with_page_lock(&self, page_lock: Ptr<MutexGuard>, jit_page: Ptr<JitPage>, address: usize) {
        self.m().page_lock = MutexGuard::new_move(page_lock);
        self.m().jit_page = jit_page;
        self.m().address = address;
    }

    pub unsafe fn try_lock(ret: Ptr<OptionalJitPageReference>, jit_page: Ptr<JitPage>, address: usize) {
        rt::object!(OptionalMutexGuard, mut page_lock = MutexGuard::try_lock(jit_page.mutex.p()));
        if !page_lock.to_bool() {
            *ret.m() = OptionalJitPageReference::new();
            return;
        }
        *ret.m() = {
            rt::object!(t = Self::construct_with_page_lock(page_lock.deref_mut(), jit_page, address));
            OptionalJitPageReference::from_value(t)
        };
    }
}

impl JitPage {
    pub unsafe fn destroy(&self) {
        self.allocations.destroy_3::<StlAllocator<TreeNodeJitAllocation>>();
        self.mutex.destroy();
    }
}

impl JitPageReference {
    pub unsafe fn size(&self) -> usize { self.jit_page.size }

    pub unsafe fn shrink(&self, tail: Ptr<JitPage>) {
        self.jit_page.m().size = self.jit_page.size.wrapping_sub(tail.size);
        // Move all allocations that are out of bounds.
        let it = self.jit_page.allocations.lower_bound(Ptr::to(&mut self.end()));
        tail.allocations.insert_first(it, self.jit_page.allocations.end_mut());
        self.jit_page.allocations.erase_with_usize::<StlAllocator<TreeNodeJitAllocation>>(
            MapConstIteratorJitAllocation::from___value_type_tree_iterator(it),
            MapConstIteratorJitAllocation::from___value_type_tree_iterator(self.jit_page.allocations.end_mut()),
        );
    }

    pub unsafe fn expand(&self, offset: usize) { self.jit_page.m().size = self.jit_page.size.wrapping_add(offset); }

    pub unsafe fn merge(&self, next: Ptr<Self>) {
        rt::dcheck!(self.end() == next.address());
        self.jit_page.m().size = self.jit_page.size.wrapping_add(next.jit_page.size);
        next.jit_page.m().size = 0;
        self.jit_page.allocations.merge(next.jit_page.allocations.p());
        // DCHECK(next.jit_page->allocations.empty());
    }

    pub unsafe fn register_allocation(
        &self,
        mut addr: usize,
        size: usize,
        type_: JitAllocationType,
    ) -> Ptr<JitAllocation> {
        // The data is untrusted from the pov of CFI, so the checks are security
        // sensitive.
        check_ge!(addr, self.address, c"addr >= address_");
        let offset = addr.wrapping_sub(self.address);
        let end_offset = offset.wrapping_add(size);
        check_gt!(end_offset, offset, c"end_offset > offset");
        check_gt!(self.jit_page.size, offset, c"jit_page_->size_ > offset");
        check_ge!(self.jit_page.size, end_offset, c"jit_page_->size_ >= end_offset");
        check_for_region_overlap(self.jit_page.allocations.p(), addr, size);
        self.jit_page
            .allocations
            .emplace::<Ptr<usize>, JitAllocation, _, TreeNodeJitAllocation, StlAllocator<TreeNodeJitAllocation>>(
                addr.p(),
                Ptr::to(&mut JitAllocation::new(size, type_)),
            )
            .first
            .arrow()
            .second
            .p()
    }

    pub unsafe fn lookup_allocation(&self, addr: usize, size: usize, type_: JitAllocationType) -> Ptr<JitAllocation> {
        let it = self.jit_page.allocations.find_mut(addr.p());
        let _cmp = cmp_ne_impl_usize(it, self.jit_page.allocations.end_mut());
        rt::check!(_cmp, v8_fatal, c"it != jit_page_->allocations_.end()");
        check_eq!(it.arrow().second.size(), size, c"it->second.Size() == size");
        check_eq!(it.arrow().second.type_(), type_, c"it->second.Type() == type");
        it.arrow().second.p()
    }

    pub unsafe fn contains(&self, addr: usize, size: usize, type_: JitAllocationType) -> bool {
        let it = self.jit_page.allocations.find_mut(addr.p());
        ne(it, self.jit_page.allocations.end_mut())
            && it.arrow().second.size() == size
            && it.arrow().second.type_() == type_
    }

    pub unsafe fn unregister_allocation(&self, addr: usize) {
        // TODO(sroettger): check that the memory is not in use (scan shadow stacks).
        check_eq_3!(
            self.jit_page
                .allocations
                .erase_value::<TreeNodeJitAllocation, StlAllocator<TreeNodeJitAllocation>>(addr.p()),
            1,
            c"jit_page_->allocations_.erase(addr) == 1"
        );
    }

    pub unsafe fn unregister_range(&self, start: usize, size: usize) {
        let begin = self.jit_page.allocations.lower_bound(start.p());
        let end = begin;
        while ne(end, self.jit_page.allocations.end_mut()) && !allocation_is_behind_range(start, size, end.p()) {
            end.post_inc(0);
        }
        // TODO(sroettger): check that the memory is not in use (scan shadow stacks).
        self.jit_page.allocations.erase_with_usize::<StlAllocator<TreeNodeJitAllocation>>(
            MapConstIteratorJitAllocation::from___value_type_tree_iterator(begin),
            MapConstIteratorJitAllocation::from___value_type_tree_iterator(end),
        );
    }

    pub unsafe fn unregister_allocations_except(
        &self,
        start: usize,
        size: usize,
        keep: Ptr<vector<usize, allocator<usize>>>,
    ) {
        // TODO(sroettger): check that the page is not in use (scan shadow stacks).
        rt::object!(keep_allocations = MapJitAllocation::construct());
        let keep_before = self.jit_page.allocations.lower_bound(start.p());
        let keep_after = self.jit_page.allocations.lower_bound(Ptr::to(&mut start.wrapping_add(size)));
        // keep all allocations before the start address.
        if ne(keep_before, self.jit_page.allocations.begin_mut()) {
            keep_before.post_dec(0);
            keep_allocations.insert_first(self.jit_page.allocations.begin_mut(), keep_before);
        }
        // from the start address, keep only allocations passed in the vector
        let keep_iterator = keep.begin();
        let it = keep_before;
        while ne(it, keep_after) {
            if eq_wrap_iter(keep_iterator, keep.end()) {
                break;
            }
            if it.arrow().first == *keep_iterator.deref() {
                keep_allocations.emplace_hint::<Ptr<usize>, Ptr<JitAllocation>, StlAllocator<TreeNodeJitAllocation>>(
                    MapConstIteratorJitAllocation::from___value_type_tree_iterator(keep_allocations.end_mut()),
                    it.arrow().first.p(),
                    it.arrow().second.p(),
                );
                keep_iterator.post_inc(0);
            }
            it.post_inc(0);
        }
        let _cmp = cmp_eq_impl_7(keep_iterator, keep.end());
        rt::check!(_cmp, v8_fatal, c"keep_iterator == keep.end()");
        // keep all allocations after the region
        keep_allocations.insert_first(keep_after, self.jit_page.allocations.end_mut());
        self.jit_page.allocations.swap(keep_allocations);
    }

    pub unsafe fn start_of_allocation_at(&self, inner_pointer: usize, type_: JitAllocationType) -> optional_2<usize> {
        let it = self.jit_page.allocations.upper_bound_mut::<TreeNodeJitAllocation>(inner_pointer.p());
        if map::eq(it, self.jit_page.allocations.begin_mut()) {
            return optional_2::new();
        }
        it.post_dec(0);
        let offset = inner_pointer.wrapping_sub(it.arrow().first);
        if it.arrow().second.size() <= offset || it.arrow().second.type_() != type_ {
            return optional_2::new();
        }
        optional_2::from_value_2(it.arrow().first)
    }

    pub unsafe fn allocation_containing(&self, inner_pointer: usize) -> pair<usize, Ptr<JitAllocation>> {
        let it = self.jit_page.allocations.upper_bound_mut::<TreeNodeJitAllocation>(inner_pointer.p());
        let _cmp = cmp_ne_impl_usize(it, self.jit_page.allocations.begin_mut());
        rt::check!(_cmp, v8_fatal, c"it != jit_page_->allocations_.begin()");
        it.post_dec(0);
        let offset = inner_pointer.wrapping_sub(it.arrow().first);
        check_gt!(it.arrow().second.size(), offset, c"it->second.Size() > offset");
        pair::with_t1(it.arrow().first, it.arrow().second.p())
    }

    pub unsafe fn end_of_last_allocation(&self) -> usize {
        if self.jit_page.allocations.empty() {
            return self.address;
        }
        let last = self.jit_page.allocations.rbegin_mut();
        last.arrow().first.wrapping_add(last.arrow().second.size())
    }
}

impl ThreadIsolation {
    /// Register a new JIT region.
    pub unsafe fn register_jit_page(mut address: usize, mut size: usize) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Adding new executable memory.".p()));
        let _guard = rt::scoped(MutexGuard::new(TRUSTED_DATA.jit_pages_mutex));
        check_for_region_overlap(TRUSTED_DATA.jit_pages, address, size);
        let mut jit_page = Ptr::<JitPage>::null();
        Self::construct_new_jit_page(jit_page.p(), size.p());
        TRUSTED_DATA
            .jit_pages
            .emplace::<Ptr<usize>, Ptr<Ptr<JitPage>>, _, TreeNodeJitPage, StlAllocator<TreeNodeJitPage>>(
                address.p(),
                jit_page.p(),
            );
    }

    /// Unregister a JIT region that is about to be unmpapped.
    pub unsafe fn unregister_jit_page(address: usize, mut size: usize) {
        // TODO(sroettger): merge the write scopes higher up.
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Removing executable memory.".p()));
        let to_delete: Ptr<JitPage>;
        {
            let _guard = rt::scoped(MutexGuard::new(TRUSTED_DATA.jit_pages_mutex));
            rt::object!(JitPageReference, jit_page = Self::lookup_jit_page_locked(address, size));
            // We're merging jit pages together, so potentially split them back up
            // if we're only freeing a subrange.

            let mut to_free_end = address.wrapping_add(size);
            let jit_page_end = jit_page.address().wrapping_add(jit_page.size());
            if to_free_end < jit_page_end {
                // There's a tail after the page that we release. Shrink the page and
                // add the tail to the map.
                let mut tail_size = jit_page_end.wrapping_sub(to_free_end);
                let mut tail = Ptr::<JitPage>::null();
                Self::construct_new_jit_page(tail.p(), tail_size.p());
                jit_page.shrink(tail);
                TRUSTED_DATA
                    .jit_pages
                    .emplace::<Ptr<usize>, Ptr<Ptr<JitPage>>, _, TreeNodeJitPage, StlAllocator<TreeNodeJitPage>>(
                        to_free_end.p(),
                        tail.p(),
                    );
            }
            rt::dcheck!(to_free_end == jit_page.address().wrapping_add(jit_page.size()));
            if address == jit_page.address() {
                // We remove the start of the region, just remove it from the map.
                to_delete = jit_page.jit_page();
                TRUSTED_DATA.jit_pages.erase_value::<TreeNodeJitPage, StlAllocator<TreeNodeJitPage>>(address.p());
            } else {
                // Otherwise, we need to shrink the region.
                rt::dcheck!(address > jit_page.address());
                let mut tail = Ptr::<JitPage>::null();
                Self::construct_new_jit_page(tail.p(), size.p());
                jit_page.shrink(tail);
                to_delete = tail;
            }
        }
        Self::delete_jit_page(to_delete);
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
        ret: Ptr<WritableJitAllocation>,
        obj: usize,
        size: usize,
        type_: JitAllocationType,
        enforce_write_api: bool,
    ) {
        ret.construct(obj, size, type_, JitAllocationSource::Register, enforce_write_api);
    }

    /// TODO(sroettger): remove this overwrite and use register_jit_allocation
    /// instead.
    pub unsafe fn register_instruction_stream_allocation(
        ret: Ptr<WritableJitAllocation>,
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
        ret: Ptr<WritableJitAllocation>,
        addr: usize,
        size: usize,
        type_: JitAllocationType,
        enforce_write_api: bool,
    ) {
        ret.construct(addr, size, type_, JitAllocationSource::Lookup, enforce_write_api);
    }

    /// Register multiple consecutive allocations together.
    pub unsafe fn register_jit_allocations(
        mut start: usize,
        sizes: Ptr<vector<usize, allocator<usize>>>,
        type_: JitAllocationType,
    ) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Register bulk allocations.".p()));
        let mut total_size: usize = 0;
        for size in rt::values(sizes.begin().__i, sizes.end().__i) {
            total_size = total_size.wrapping_add(size);
        }
        let split_threshold: usize = 0x40000;
        let mut page_ref = rt::room!(JitPageReference);
        if total_size >= split_threshold {
            Self::split_jit_page(page_ref.p(), start, total_size);
        } else {
            Self::lookup_jit_page(page_ref.p(), start, total_size);
        }
        let _page_ref = rt::guard(page_ref.p());
        for size in rt::values(sizes.begin().__i, sizes.end().__i) {
            page_ref.register_allocation(start, size, type_);
            start = start.wrapping_add(size);
        }
    }

    pub unsafe fn register_jit_allocation_for_testing(obj: usize, size: usize, type_: JitAllocationType) {
        rt::object!(WritableJitAllocation, t = Self::register_jit_allocation(obj, size, type_, false));
    }

    pub unsafe fn unregister_jit_allocation_for_testing(addr: usize, size: usize) {
        rt::object!(JitPageReference, t = Self::lookup_jit_page(addr, size));
        t.unregister_allocation(addr);
    }

    pub unsafe fn unregister_wasm_allocation(addr: usize, size: usize) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"UnregisterWasmAllocation".p()));
        rt::object!(JitPageReference, t = Self::lookup_jit_page(addr, size));
        t.unregister_allocation(addr);
    }

    pub unsafe fn split_jit_page(ret: Ptr<JitPageReference>, addr: usize, size: usize) {
        let _guard = rt::scoped(MutexGuard::new(TRUSTED_DATA.jit_pages_mutex));
        Self::split_jit_page_locked(ret, addr, size);
    }

    pub unsafe fn split_jit_page_locked(ret: Ptr<JitPageReference>, mut addr: usize, mut size: usize) {
        rt::object!(JitPageReference, jit_page = Self::lookup_jit_page_locked(addr, size));
        // Split the JitPage into upto three pages.
        let head_size = addr.wrapping_sub(jit_page.address());
        let mut tail_size = jit_page.size().wrapping_sub(size).wrapping_sub(head_size);
        if tail_size > 0 {
            let mut tail = Ptr::<JitPage>::null();
            Self::construct_new_jit_page(tail.p(), tail_size.p());
            jit_page.shrink(tail);
            TRUSTED_DATA
                .jit_pages
                .emplace::<usize, Ptr<Ptr<JitPage>>, _, TreeNodeJitPage, StlAllocator<TreeNodeJitPage>>(
                    Ptr::to(&mut addr.wrapping_add(size)),
                    tail.p(),
                );
        }
        if head_size > 0 {
            let mut mid = Ptr::<JitPage>::null();
            Self::construct_new_jit_page(mid.p(), size.p());
            jit_page.shrink(mid);
            // Defense in depth: the cut should not be in the middle of a code object.
            check!(
                jit_page.end_of_last_allocation() <= jit_page.end(),
                c"jit_page.EndOfLastAllocation() <= jit_page.End()"
            );
            TRUSTED_DATA
                .jit_pages
                .emplace::<Ptr<usize>, Ptr<Ptr<JitPage>>, _, TreeNodeJitPage, StlAllocator<TreeNodeJitPage>>(
                    addr.p(),
                    mid.p(),
                );
            ret.construct(mid, addr);
            return;
        }
        *ret.m() = JitPageReference::new_move(jit_page);
    }

    pub unsafe fn split_jit_pages(
        ret: Ptr<pair<JitPageReference, JitPageReference>>,
        addr1: usize,
        size1: usize,
        addr2: usize,
        size2: usize,
    ) {
        if addr1 > addr2 {
            rt::object!(pair<JitPageReference, JitPageReference>, reversed_pair = Self::split_jit_pages(addr2, size2, addr1, size1));
            *ret.m() = pair::with_u1_6(reversed_pair.second.p(), reversed_pair.first.p());
            return;
        }
        // Make sure there's no overlap. split_jit_page_locked will do additional checks
        // that the sizes don't overflow.
        check_le!(addr1.wrapping_add(size1), addr2, c"addr1 + size1 <= addr2");
        let _guard = rt::scoped(MutexGuard::new(TRUSTED_DATA.jit_pages_mutex));
        *ret.m() = {
            rt::object!(JitPageReference, t = Self::split_jit_page_locked(addr1, size1));
            rt::object!(JitPageReference, t_2 = Self::split_jit_page_locked(addr2, size2));
            pair::<JitPageReference, JitPageReference>::with_u1_6(t, t_2)
        };
    }

    pub unsafe fn start_of_jit_allocation_at(inner_pointer: usize, type_: JitAllocationType) -> optional_2<usize> {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"StartOfJitAllocationAt".p()));
        rt::object!(OptionalJitPageReference, page = Self::try_lookup_jit_page(inner_pointer, 1));
        if !page.to_bool() {
            return optional_2::new();
        }
        page.arrow_mut_2().start_of_allocation_at(inner_pointer, type_)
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
    ) -> optional_2<usize> {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"TryLookupStartOfJitAllocationAt".p()));
        rt::object!(OptionalJitPageReference, page = Self::try_lookup_jit_page_without_blocking(inner_pointer));
        if !page.to_bool() {
            return optional_2::new();
        }
        page.arrow_mut_2().start_of_allocation_at(inner_pointer, type_)
    }
}

impl WritableJitAllocation {
    pub unsafe fn for_instruction_stream(ret: Ptr<Self>, istream: Tagged<InstructionStream>) {
        ret.construct(
            istream.address(),
            istream.size() as usize,
            JitAllocationType::InstructionStream,
            JitAllocationSource::Lookup,
            false,
        );
    }

    pub unsafe fn update_wasm_code_pointer(&self, code_pointer: WasmCodePointer, signature_hash: usize) {
        rt::object!(OptionalRwxMemoryWriteScope, mut write_scope = self.write_scope_for_api_enforcement());
        get_process_wide_wasm_code_pointer_table().update_entrypoint_unlocked(
            code_pointer,
            self.address,
            signature_hash,
        );
    }
}

impl ThreadIsolation {
    /// A special case of lookup_jit_allocation since in Wasm, we sometimes have to
    /// unlock two allocations (jump tables) together.
    pub unsafe fn lookup_jump_table_allocations(
        ret: Ptr<WritableJumpTablePair>,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
    ) {
        ret.construct(jump_table_address, jump_table_size, far_jump_table_address, far_jump_table_size);
    }
}

impl WritableJumpTablePair {
    pub unsafe fn destroy(&self) {
        self.jump_table_pages.destroy();
        self.write_scope.destroy();
        self.writable_far_jump_table.destroy();
        self.writable_jump_table.destroy();
    }

    pub unsafe fn construct_with_for_testing_tag(
        &self,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
        p5: ForTestingTag,
    ) {
        WritableJitAllocation::for_non_executable_memory(
            self.writable_jump_table.p(),
            jump_table_address,
            jump_table_size,
            JitAllocationType::WasmJumpTable,
        );
        WritableJitAllocation::for_non_executable_memory(
            self.writable_far_jump_table.p(),
            far_jump_table_address,
            far_jump_table_size,
            JitAllocationType::WasmFarJumpTable,
        );
        self.m().write_scope = RwxMemoryWriteScope::new(c"for testing".p());
        self.m().jump_table_pages =
            optional::<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReference>::new();
    }

    pub unsafe fn for_testing(
        ret: Ptr<Self>,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
    ) {
        ret.construct_with_for_testing_tag(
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
