// Copyright 2021 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/strings/internal/cord_internal.h

use crate::imports::IncrementOverflow;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_relaxed;

/// Compact class for tracking the reference count and state flags for CordRep
/// instances.  Data is stored in an atomic int32_t for compactness and speed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefcountAndFlags {
    pub count_: atomic_i32,
}

impl RefcountAndFlags {
    /// Increments the reference count. Imposes no memory ordering.
    #[inline]
    pub unsafe fn Increment(this: *mut Self) {
        let prev_count = __Cr___atomic_base_b8bb1::<i32>::fetch_add(
            &raw mut (*this).count_.base,
            Self::kRefIncrement as i32,
            memory_order_relaxed,
        );
        if prev_count >= i32::MAX / 3 * 2 {
            IncrementOverflow();
        }
    }
}

/// We reserve the bottom bit for flag.
/// kImmortalBit indicates that this entity should never be collected; it is
/// used for the StringConstant constructor to avoid collecting immutable
/// constant cords.
pub type RefcountAndFlags_Flags = u32;
impl RefcountAndFlags {
    pub const kNumFlags: RefcountAndFlags_Flags = 1;
    pub const kImmortalFlag: RefcountAndFlags_Flags = 1;
    pub const kRefIncrement: RefcountAndFlags_Flags = (1i32 << RefcountAndFlags::kNumFlags as i32) as u32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CordRep {
    /// The following three fields have to be less than 32 bytes since
    /// that is the smallest supported flat node size. Some code optimizations rely
    /// on the specific layout of these fields. Notably: the non-trivial field
    /// `refcount` being preceded by `length`, and being tailed by POD data
    /// members only.
    /// LINT.IfChange
    pub length: usize,
    pub refcount: RefcountAndFlags,
    /// If tag < FLAT, it represents CordRepKind and indicates the type of node.
    /// Otherwise, the node type is CordRepFlat and the tag is the encoded size.
    pub tag: u8,
    /// `storage` provides two main purposes:
    /// - the starting point for FlatCordRep.Data() [flexible-array-member]
    /// - 3 bytes of additional storage for use by derived classes.
    /// The latter is used by CordrepConcat and CordRepBtree. CordRepConcat stores
    /// a 'depth' value in storage[0], and the (future) CordRepBtree class stores
    /// `height`, `begin` and `end` in the 3 entries. Otherwise we would need to
    /// allocate room for these in the derived class, as not all compilers reuse
    /// padding space from the base class (clang and gcc do, MSVC does not, etc)
    pub storage: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlineData {
    pub rep_: InlineData_Rep,
}

impl InlineData {
    /// kNullCordzInfo holds the little endian representation of intptr_t(1)
    /// This is the 'null' / initial value of 'cordz_info'. The null value
    /// is specifically big endian 1 as with 64-bit pointers, the last
    /// byte of cordz_info overlaps with the last byte holding the tag.
    pub const kNullCordzInfo: isize = 1;
}

#[inline]
pub unsafe fn op_eq(lhs: *const InlineData, rhs: *const InlineData) -> bool {
    rt::memcmp(lhs as *const rt::c_void, rhs as *const rt::c_void, size_of::<InlineData>()) == 0
}

impl InlineData {
    /// Returns true if the current instance holds a tree value.
    #[inline]
    pub unsafe fn is_tree(this: *const Self) -> bool { (InlineData_Rep::tag(&raw const (*this).rep_) & 1) != 0 }

    /// Returns true if either of the provided instances hold a cordz_info value.
    /// This method is more efficient than the equivalent `data1.is_profiled() ||
    /// data2.is_profiled()`. Requires both arguments to hold a tree.
    #[inline]
    pub unsafe fn is_either_profiled(data1: Self, data2: Self) -> bool {
        (data1.rep_.cordz_info() | data2.rep_.cordz_info()) != Self::kNullCordzInfo
    }

    /// Returns the tree value of this value.
    /// Requires the current instance to hold a tree value.
    #[inline]
    pub unsafe fn as_tree(self) -> *mut CordRep { self.rep_.tree() }

    /// Initialize this instance to holding the tree value `rep`,
    /// initializing the cordz_info to null, i.e.: 'not profiled'.
    #[inline]
    pub unsafe fn make_tree(this: *mut Self, rep: *mut CordRep) {
        InlineData_Rep::make_tree(&raw mut (*this).rep_, rep);
    }

    /// Returns the size of the inlined character data inside this instance.
    /// Requires the current instance to hold inline data.
    #[inline]
    pub unsafe fn inline_size(this: *const Self) -> usize { InlineData_Rep::inline_size(&raw const (*this).rep_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlineData_Rep {
    pub as_tree: InlineData_Rep_AsTree,
}

impl InlineData_Rep {
    #[inline(always)]
    pub unsafe fn data(&self) -> *mut [i8; 16] { &raw const *self as *mut [i8; 16] }
}

/// See cordz_info_t for forced alignment and size of `cordz_info` details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlineData_Rep_AsTree {
    pub cordz_info: isize,
    pub rep: *mut CordRep,
}

impl InlineData_Rep {
    #[inline]
    pub unsafe fn tag(this: *const Self) -> i8 { *(this as *const i8).add(0) }

    #[inline]
    pub unsafe fn inline_size(this: *const Self) -> usize { Self::tag(this) as usize >> 1 }

    #[inline]
    pub unsafe fn tree(self) -> *mut CordRep { self.as_tree.rep }

    #[inline]
    pub unsafe fn cordz_info(self) -> isize { self.as_tree.cordz_info }

    #[inline]
    pub unsafe fn make_tree(this: *mut Self, tree: *mut CordRep) {
        (*this).as_tree.rep = tree;
        (*this).as_tree.cordz_info = InlineData::kNullCordzInfo;
    }
}

impl CordRep {
    /// Increments the reference count of `rep`.
    /// Requires `rep` to be a non-null pointer value.
    #[inline]
    pub unsafe fn Ref(rep: *mut Self) -> *mut Self {
        // ABSL_ASSUME is a workaround for
        // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=105585
        RefcountAndFlags::Increment(&raw mut (*rep).refcount);
        rep
    }
}
