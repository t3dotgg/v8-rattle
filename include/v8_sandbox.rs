// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-sandbox.h

use crate::include::v8_internal::{
    Internals, TagRange, kCppHeapPointerPayloadShift, kCppHeapPointerTagShift, kExternalPointerIndexShift,
};
use crate::include::v8_isolate::Isolate;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::copies::lib::__atomic::atomic::atomic_load_explicit_usize;

/// *
/// A pointer tag used for wrapping and unwrapping `CppHeap` pointers as used
/// with JS API wrapper objects that rely on `v8::Object::Wrap()` and
/// `v8::Object::Unwrap()`.
///
/// The CppHeapPointers use a range-based type checking scheme, where on access
/// to a pointer, the actual type of the pointer is checked to be within a
/// specified range of types. This allows supporting type hierarchies, where a
/// type check for a supertype must succeed for any subtype.
///
/// The tag is currently in practice limited to 15 bits since it needs to fit
/// together with a marking bit into the unused parts of a pointer.
pub type CppHeapPointerTag = u16;
pub mod cpp_heap_pointer_tag {
    pub const kFirstTag: u16 = 0;
    pub const kNullTag: u16 = 0;
    /// Subtypes of v8::Object::Wrappable [0x0001 .. 0x6fff]
    pub const kFirstObjectWrappableTag: u16 = 1;
    pub const kFirstEmbedderWrappableTag: u16 = kFirstObjectWrappableTag;
    /// *
    /// The lower type ids are reserved for the embedder to assign. For that, the
    /// main requirement is that all (transitive) child classes of a given parent
    /// class have type ids in the same range, and that there are no unrelated
    /// types in that range. For example, given the following type hierarchy:
    ///
    ///         A     F
    ///        / \
    ///       B   E
    ///      / \
    ///     C   D
    ///
    /// a potential type id assignment that satistifes these requirements is
    /// {C: 0, D: 1, B: 2, A: 3, E: 4, F: 5}. With that, the type check for type A
    /// would check for the range [0, 4], while the check for B would check range
    /// [0, 2], and for F it would simply check [5, 5].
    ///
    /// In addition, there is an option for performance tweaks: if the size of the
    /// type range corresponding to a supertype is a power of two and starts at a
    /// power of two (e.g. [0x100, 0x13f]), then the compiler can often optimize
    /// the type check to use even fewer instructions (essentially replace a AND +
    /// SUB with a single AND).
    pub const kLastEmbedderWrappableTag: u16 = 0x6eff;
    /// V8-internal Oilpan objects that inherit from v8::Object::Wrappable.
    pub const kFirstV8InternalWrappableTag: u16 = 0x6f00;
    /// Kept temporarily for backwards compatibility with Chromium's
    /// wrapper_type_info.h across the V8 roll.
    pub const kFirstV8InternalTag: u16 = kFirstV8InternalWrappableTag;
    pub const kLastV8InternalWrappableTag: u16 = 0x6fff;
    pub const kLastObjectWrappableTag: u16 = kLastV8InternalWrappableTag;
    /// Non-v8::Object::Wrappable CppHeap objects [0x7000 .. 0x7ffc]
    pub const kFirstNonWrappableTag: u16 = 0x7000;
    pub const kFirstV8InternalNonWrappableTag: u16 = kFirstNonWrappableTag;
    /// The cppgc object holding the resource of an external string. Exposed here
    /// because the inline fast paths of v8::String::GetExternalStringResource*()
    /// read it; must match the V8-internal definition of the tag.
    pub const kExternalStringResourceTag: u16 = 0x7003;
    pub const kLastV8InternalNonWrappableTag: u16 = 0x70ff;
    pub const kFirstEmbedderNonWrappableTag: u16 = 0x7100;
    pub const kLastEmbedderNonWrappableTag: u16 = 0x7ffc;
    pub const kLastNonWrappableTag: u16 = kLastEmbedderNonWrappableTag;
    pub const kZappedEntryTag: u16 = 0x7ffd;
    pub const kEvacuationEntryTag: u16 = 0x7ffe;
    pub const kFreeEntryTag: u16 = 0x7fff;
    /// The tags are limited to 15 bits, so the last tag is 0x7fff.
    pub const kLastTag: u16 = 0x7fff;
}

pub const kAnyCppHeapPointer: TagRange =
    TagRange { first: cpp_heap_pointer_tag::kFirstTag, last: cpp_heap_pointer_tag::kZappedEntryTag };

/// *
/// Hardware support for the V8 Sandbox.
///
/// This is an experimental feature that may change or be removed without
/// further notice. Use at your own risk.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxHardwareSupport {
    pub _empty: u8,
}

#[inline(always)]
pub unsafe fn GetCppHeapPointerTableBase(isolate: *mut Isolate) -> *mut usize {
    let addr = (isolate as usize)
        .wrapping_add(Internals::kIsolateCppHeapPointerTableOffset as usize)
        .wrapping_add(Internals::kExternalEntityTableBasePointerOffset as usize);
    *(addr as *mut *mut usize)
}

#[inline(always)]
pub unsafe fn ReadCppHeapPointerField<T: Copy>(
    isolate: *mut Isolate,
    heap_object_ptr: usize,
    offset: i32,
    tag_range: TagRange,
) -> *mut T {
    // This is a specialized version of the CppHeapPointerTable accessors
    // which (1) allows the code to be inlined into the callers for performance
    // and (2) is optimized for code size as there are a huge number of callers
    // from auto-generated bindings code.

    let handle = Internals::ReadRawField::<u32>(heap_object_ptr, offset);
    let index = handle.wrapping_shr(kExternalPointerIndexShift);
    let table = GetCppHeapPointerTableBase(isolate) as *const usize;
    let ptr = table.offset(index as isize) as *const __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>;
    let entry = atomic_load_explicit_usize(ptr, memory_order_relaxed);
    // Note: the cast to uint32_t is important here. Otherwise, the uint16_t's
    // would be promoted to int in the range check below, which would result in
    // undefined behavior (signed integer underflow) if the actual value is less
    // than the lower bound. Then, the compiler would take advantage of the
    // undefined behavior and turn the range check into a simple
    // `actual_tag <= last_tag` comparison, which is incorrect.
    let actual_tag = entry as u16 as u32;
    // The actual_tag is shifted to the left by one and contains the marking
    // bit in the LSB. To ignore that during the type check, simply add one to
    // the (shifted) range.
    let kTagShift = kCppHeapPointerTagShift as i32;
    let first_tag = (tag_range.first as u32).wrapping_shl(kTagShift as u32);
    let last_tag = (tag_range.last as u32).wrapping_shl(kTagShift as u32).wrapping_add(1);
    // Avoid DCE of the entry logic using volatile.
    let mut safe_entry: usize = 0;
    if actual_tag >= first_tag && actual_tag <= last_tag {
        rt::store_volatile(&raw mut safe_entry, entry.wrapping_shr(kCppHeapPointerPayloadShift as u32));
    } else {
        // If the type check failed, we simply return nullptr here. That way:
        //  1. The null handle always results in nullptr being returned here, which
        //     is a desired property. Otherwise, we would need an explicit check for
        //     the null handle above, and therefore an additional branch. This
        //     works because the 0th entry of the table always contains nullptr
        //     tagged with the null tag (i.e. an all-zeros entry). As such,
        //     regardless of whether the type check succeeds, the result will
        //     always be nullptr.
        //  2. The returned pointer is guaranteed to crash even on platforms with
        //     top byte ignore (TBI), such as Arm64. The alternative would be to
        //     simply return the original entry with the left-shifted payload.
        //     However, due to TBI, an access to that may not always result in a
        //     crash (specifically, if the second most significant byte happens to
        //     be zero). In addition, there shouldn't be a difference on Arm64
        //     between returning nullptr or the original entry, since it will
        //     simply compile to a `csel x0, x8, xzr, lo` instead of a
        //     `csel x0, x10, x8, lo` instruction.
        //  3. The machine code sequence ends up being pretty short, which is
        //     important here as this code will be inlined into a lot of functions.
        rt::store_volatile(&raw mut safe_entry, 0usize);
    }
    rt::load_volatile(&raw mut safe_entry) as *mut T
}

/// TODO(saelo): temporary workaround needed to introduce range-based type
/// checks for the external pointer table. See comment above
/// ExternalPointerCanBeEmpty(ExternalPointerTagRange) function for details.
#[inline(always)]
pub unsafe fn ExternalPointerCanBeEmpty(tag_range: TagRange) -> bool { true }
