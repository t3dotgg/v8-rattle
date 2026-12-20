// Copyright 2018 The Abseil Authors.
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
//                           MOTIVATION AND TUTORIAL
//
// If you want to put in a single heap allocation N doubles followed by M ints,
// it's easy if N and M are known at compile time.
//
//   struct S {
//     double a[N];
//     int b[M];
//   };
//
//   S* p = new S;
//
// But what if N and M are known only in run time? Class template Layout to the
// rescue! It's a portable generalization of the technique known as struct hack.
//
//   // This object will tell us everything we need to know about the memory
//   // layout of double[N] followed by int[M]. It's structurally identical to
//   // size_t[2] that stores N and M. It's very cheap to create.
//   const Layout<double, int> layout(N, M);
//
//   // Allocate enough memory for both arrays. `AllocSize()` tells us how much
//   // memory is needed. We are free to use any allocation function we want as
//   // long as it returns aligned memory.
//   std::unique_ptr<unsigned char[]> p(new unsigned char[layout.AllocSize()]);
//
//   // Obtain the pointer to the array of doubles.
//   // Equivalent to `reinterpret_cast<double*>(p.get())`.
//   //
//   // We could have written layout.Pointer<0>(p) instead. If all the types are
//   // unique you can use either form, but if some types are repeated you must
//   // use the index form.
//   double* a = layout.Pointer<double>(p.get());
//
//   // Obtain the pointer to the array of ints.
//   // Equivalent to `reinterpret_cast<int*>(p.get() + N * 8)`.
//   int* b = layout.Pointer<int>(p);
//
// If we are unable to specify sizes of all fields, we can pass as many sizes as
// we can to `Partial()`. In return, it'll allow us to access the fields whose
// locations and sizes can be computed from the provided information.
// `Partial()` comes in handy when the array sizes are embedded into the
// allocation.
//
//   // size_t[0] containing N, size_t[1] containing M, double[N], int[M].
//   using L = Layout<size_t, size_t, double, int>;
//
//   unsigned char* Allocate(size_t n, size_t m) {
//     const L layout(1, 1, n, m);
//     unsigned char* p = new unsigned char[layout.AllocSize()];
//     *layout.Pointer<0>(p) = n;
//     *layout.Pointer<1>(p) = m;
//     return p;
//   }
//
//   void Use(unsigned char* p) {
//     // First, extract N and M.
//     // Specify that the first array has only one element. Using `prefix` we
//     // can access the first two arrays but not more.
//     constexpr auto prefix = L::Partial(1);
//     size_t n = *prefix.Pointer<0>(p);
//     size_t m = *prefix.Pointer<1>(p);
//
//     // Now we can get pointers to the payload.
//     const L layout(1, 1, n, m);
//     double* a = layout.Pointer<double>(p);
//     int* b = layout.Pointer<int>(p);
//   }
//
// The layout we used above combines fixed-size with dynamically-sized fields.
// This is quite common. Layout is optimized for this use case and attempts to
// generate optimal code. To help the compiler do that in more cases, you can
// specify the fixed sizes using `WithStaticSizes`. This ensures that all
// computations that can be performed at compile time are indeed performed at
// compile time. Note that sometimes the `template` keyword is needed. E.g.:
//
//   using SL = L::template WithStaticSizes<1, 1>;
//
//   void Use(unsigned char* p) {
//     // First, extract N and M.
//     // Using `prefix` we can access the first three arrays but not more.
//     //
//     // More details: The first element always has offset 0. `SL`
//     // has offsets for the second and third array based on sizes of
//     // the first and second array, specified via `WithStaticSizes`.
//     constexpr auto prefix = SL::Partial();
//     size_t n = *prefix.Pointer<0>(p);
//     size_t m = *prefix.Pointer<1>(p);
//
//     // Now we can get a pointer to the final payload.
//     const SL layout(n, m);
//     double* a = layout.Pointer<double>(p);
//     int* b = layout.Pointer<int>(p);
//   }
//
// Efficiency tip: The order of fields matters. In `Layout<T1, ..., TN>` try to
// ensure that `alignof(T1) >= ... >= alignof(TN)`. This way you'll have no
// padding in between arrays.
//
// You can manually override the alignment of an array by wrapping the type in
// `Aligned<T, N>`. `Layout<..., Aligned<T, N>, ...>` has exactly the same API
// and behavior as `Layout<..., T, ...>` except that the first element of the
// array of `T` is aligned to `N` (the rest of the elements follow without
// padding). `N` cannot be less than `alignof(T)`.
//
// `AllocSize()` and `Pointer()` are the most basic methods for dealing with
// memory layouts. Check out the reference or code below to discover more.
//
//                            EXAMPLE
//
//   // Immutable move-only string with sizeof equal to sizeof(void*). The
//   // string size and the characters are kept in the same heap allocation.
//   class CompactString {
//    public:
//     CompactString(const char* s = "") {
//       const size_t size = strlen(s);
//       // size_t[1] followed by char[size + 1].
//       const L layout(size + 1);
//       p_.reset(new unsigned char[layout.AllocSize()]);
//       // If running under ASAN, mark the padding bytes, if any, to catch
//       // memory errors.
//       layout.PoisonPadding(p_.get());
//       // Store the size in the allocation.
//       *layout.Pointer<size_t>(p_.get()) = size;
//       // Store the characters in the allocation.
//       memcpy(layout.Pointer<char>(p_.get()), s, size + 1);
//     }
//
//     size_t size() const {
//       // Equivalent to reinterpret_cast<size_t&>(*p).
//       return *L::Partial().Pointer<size_t>(p_.get());
//     }
//
//     const char* c_str() const {
//       // Equivalent to reinterpret_cast<char*>(p.get() + sizeof(size_t)).
//       return L::Partial().Pointer<char>(p_.get());
//     }
//
//    private:
//     // Our heap allocation contains a single size_t followed by an array of
//     // chars.
//     using L = Layout<size_t, char>::WithStaticSizes<1>;
//     std::unique_ptr<unsigned char[]> p_;
//   };
//
//   int main() {
//     CompactString s = "hello";
//     assert(s.size() == 5);
//     assert(strcmp(s.c_str(), "hello") == 0);
//   }
//
//                               DOCUMENTATION
//
// The interface exported by this file consists of:
// - class `Layout<>` and its public members.
// - The public members of classes `internal_layout::LayoutWithStaticSizes<>`
//   and `internal_layout::LayoutImpl<>`. Those classes aren't intended to be
//   used directly, and their name and template parameter list are internal
//   implementation details, but the classes themselves provide most of the
//   functionality in this file. See comments on their members for detailed
//   documentation.
//
// `Layout<T1,... Tn>::Partial(count1,..., countm)` (where `m` <= `n`) returns a
// `LayoutImpl<>` object. `Layout<T1,..., Tn> layout(count1,..., countn)`
// creates a `Layout` object, which exposes the same functionality by inheriting
// from `LayoutImpl<>`.
//
// From third_party/abseil-cpp/absl/container/internal/layout.h

use crate::src::copies::lib::array::{array_usize_3, array_usize_5};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_u32_SmallVector_u8_8;
use crate::third_party::abseil_cpp::absl::container::internal::btree::btree_node_c0b6;

// Note: workaround for https://gcc.gnu.org/PR88115
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignOf_9049 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignOf_89ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignOf_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignOf_u32 {
    pub _empty: u8,
}

impl AlignOf_9049 {
    pub const value: usize = align_of::<*mut btree_node_c0b6>();
}

impl AlignOf_89ec {
    pub const value: usize = align_of::<map_slot_type_u32_SmallVector_u8_8>();
}

impl AlignOf_u8 {
    pub const value: usize = align_of::<u8>();
}

impl AlignOf_u32 {
    pub const value: usize = align_of::<u32>();
}

// Returns `q * m` for the smallest `q` such that `q * m >= n`.
// Requires: `m` is a power of two. It's enforced by IsLegalElementType below.
#[inline]
pub unsafe fn Align(n: usize, m: usize) -> usize { n.wrapping_add(m).wrapping_sub(1) & !m.wrapping_sub(1) }

// Public base class of `Layout` and the result type of `Layout::Partial()`.
//
// `Elements...` contains all template arguments of `Layout` that created this
// instance.
//
// `StaticSizeSeq...` is an index_sequence containing the sizes specified at
// compile-time.
//
// `RuntimeSizeSeq...` is `[0, NumRuntimeSizes)`, where `NumRuntimeSizes` is the
// number of arguments passed to `Layout::Partial()` or `Layout::Layout()`.
//
// `SizeSeq...` is `[0, NumSizes)` where `NumSizes` is `NumRuntimeSizes` plus
// the number of sizes in `StaticSizeSeq`.
//
// `OffsetSeq...` is `[0, NumOffsets)` where `NumOffsets` is
// `Min(sizeof...(Elements), NumSizes + 1)` (the number of arrays for which we
// can compute offsets).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutImpl_2625 {
    // Arguments of `Layout::Partial()` or `Layout::Layout()`.
    pub size_: [usize; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutImpl_68a0 {
    // Arguments of `Layout::Partial()` or `Layout::Layout()`.
    pub size_: [usize; 2],
}

pub static LayoutImpl_2625_kStaticSizes: rt::Const<array_usize_5> =
    rt::Const::new(array_usize_5 { __elems_: [1, 0, 4, 6, 7] });

pub static LayoutImpl_68a0_kStaticSizes: rt::Const<array_usize_3> =
    rt::Const::new(array_usize_3 { __elems_: [1, 0, 4] });

impl LayoutImpl_2625 {
    #[inline]
    pub unsafe fn new() -> Self { Self { size_: [0; 1] } }
}

impl LayoutImpl_68a0 {
    #[inline]
    pub unsafe fn new(sizes: usize, sizes_2: usize) -> Self { Self { size_: [sizes, sizes_2] } }
}

impl LayoutImpl_2625 {
    // Offset in bytes of the Nth array.
    //
    //   // int[3], 4 bytes of padding, double[4].
    //   Layout<int, double> x(3, 4);
    //   assert(x.Offset<0>() == 0);   // The ints starts from 0.
    //   assert(x.Offset<1>() == 16);  // The doubles starts from 16.
    //
    // Requires: `N <= NumSizes && N < sizeof...(Ts)`.
    #[inline]
    pub unsafe fn Offset_0(self) -> usize { 0 }

    #[inline]
    pub unsafe fn Offset_1(self) -> usize {
        Align(self.Offset_0().wrapping_add(8usize.wrapping_mul(self.Size_0())), AlignOf_u32::value)
    }

    #[inline]
    pub unsafe fn Offset_2(self) -> usize {
        Align(self.Offset_1().wrapping_add(4usize.wrapping_mul(self.Size_1())), AlignOf_u8::value)
    }

    #[inline]
    pub unsafe fn Offset_3(self) -> usize {
        Align(self.Offset_2().wrapping_add(1usize.wrapping_mul(self.Size_2())), AlignOf_89ec::value)
    }

    #[inline]
    pub unsafe fn Offset_4(self) -> usize {
        Align(self.Offset_3().wrapping_add(40usize.wrapping_mul(self.Size_3())), AlignOf_9049::value)
    }
}

impl LayoutImpl_68a0 {
    #[inline]
    pub unsafe fn Offset_0(self) -> usize { 0 }

    #[inline]
    pub unsafe fn Offset_1(self) -> usize {
        Align(self.Offset_0().wrapping_add(8usize.wrapping_mul(self.Size_0())), AlignOf_u32::value)
    }

    #[inline]
    pub unsafe fn Offset_2(self) -> usize {
        Align(self.Offset_1().wrapping_add(4usize.wrapping_mul(self.Size_1())), AlignOf_u8::value)
    }

    #[inline]
    pub unsafe fn Offset_3(self) -> usize {
        Align(self.Offset_2().wrapping_add(1usize.wrapping_mul(self.Size_2())), AlignOf_89ec::value)
    }

    #[inline]
    pub unsafe fn Offset_4(self) -> usize {
        Align(self.Offset_3().wrapping_add(40usize.wrapping_mul(self.Size_3())), AlignOf_9049::value)
    }
}

impl LayoutImpl_2625 {
    // The number of elements in the Nth array (zero-based).
    //
    //   // int[3], 4 bytes of padding, double[4].
    //   Layout<int, double> x(3, 4);
    //   assert(x.Size<0>() == 3);
    //   assert(x.Size<1>() == 4);
    //
    // Requires: `N < NumSizes`.
    #[inline]
    pub unsafe fn Size_0(self) -> usize { *array_usize_5::op_index(LayoutImpl_2625_kStaticSizes.p(), 0) }

    #[inline]
    pub unsafe fn Size_1(self) -> usize { *array_usize_5::op_index(LayoutImpl_2625_kStaticSizes.p(), 1) }

    #[inline]
    pub unsafe fn Size_2(self) -> usize { *array_usize_5::op_index(LayoutImpl_2625_kStaticSizes.p(), 2) }

    #[inline]
    pub unsafe fn Size_3(self) -> usize { *array_usize_5::op_index(LayoutImpl_2625_kStaticSizes.p(), 3) }

    #[inline]
    pub unsafe fn Size_4(self) -> usize { *array_usize_5::op_index(LayoutImpl_2625_kStaticSizes.p(), 4) }
}

impl LayoutImpl_68a0 {
    #[inline]
    pub unsafe fn Size_0(self) -> usize { *array_usize_3::op_index(LayoutImpl_68a0_kStaticSizes.p(), 0) }

    #[inline]
    pub unsafe fn Size_1(self) -> usize { *array_usize_3::op_index(LayoutImpl_68a0_kStaticSizes.p(), 1) }

    #[inline]
    pub unsafe fn Size_2(self) -> usize { *array_usize_3::op_index(LayoutImpl_68a0_kStaticSizes.p(), 2) }

    #[inline]
    pub unsafe fn Size_3(self) -> usize { self.size_[0] }

    #[inline]
    pub unsafe fn Size_4(self) -> usize { self.size_[1] }
}

impl LayoutImpl_2625 {
    // Pointer to the beginning of the Nth array.
    //
    // `Char` must be `[const] [signed|unsigned] char`.
    //
    //   // int[3], 4 bytes of padding, double[4].
    //   Layout<int, double> x(3, 4);
    //   unsigned char* p = new unsigned char[x.AllocSize()];
    //   int* ints = x.Pointer<0>(p);
    //   double* doubles = x.Pointer<1>(p);
    //
    // Requires: `N <= NumSizes && N < sizeof...(Ts)`.
    // Requires: `p` is aligned to `Alignment()`.
    #[inline]
    pub unsafe fn Pointer_0_i8(self, p: *mut i8) -> *mut *mut btree_node_c0b6 {
        p.add(self.Offset_0()) as *mut *mut btree_node_c0b6
    }

    #[inline]
    pub unsafe fn Pointer_0_const_i8(self, p: *const i8) -> *const *mut btree_node_c0b6 {
        p.add(self.Offset_0()) as *const *mut btree_node_c0b6
    }

    #[inline]
    pub unsafe fn Pointer_1_i8(self, p: *mut i8) -> *mut u32 { p.add(self.Offset_1()) as *mut u32 }

    #[inline]
    pub unsafe fn Pointer_1_const_i8(self, p: *const i8) -> *const u32 { p.add(self.Offset_1()) as *const u32 }

    #[inline]
    pub unsafe fn Pointer_2_i8(self, p: *mut i8) -> *mut u8 { p.add(self.Offset_2()) as *mut u8 }

    #[inline]
    pub unsafe fn Pointer_2_const_i8(self, p: *const i8) -> *const u8 { p.add(self.Offset_2()) as *const u8 }

    #[inline]
    pub unsafe fn Pointer_3_i8(self, p: *mut i8) -> *mut map_slot_type_u32_SmallVector_u8_8 {
        p.add(self.Offset_3()) as *mut map_slot_type_u32_SmallVector_u8_8
    }

    #[inline]
    pub unsafe fn Pointer_3_const_i8(self, p: *const i8) -> *const map_slot_type_u32_SmallVector_u8_8 {
        p.add(self.Offset_3()) as *const map_slot_type_u32_SmallVector_u8_8
    }

    #[inline]
    pub unsafe fn Pointer_4_i8(self, p: *mut i8) -> *mut *mut btree_node_c0b6 {
        p.add(self.Offset_4()) as *mut *mut btree_node_c0b6
    }

    #[inline]
    pub unsafe fn Pointer_4_const_i8(self, p: *const i8) -> *const *mut btree_node_c0b6 {
        p.add(self.Offset_4()) as *const *mut btree_node_c0b6
    }

    // The size of the allocation that fits all arrays.
    //
    //   // int[3], 4 bytes of padding, double[4].
    //   Layout<int, double> x(3, 4);
    //   unsigned char* p = new unsigned char[x.AllocSize()];  // 48 bytes
    //
    // Requires: `NumSizes == sizeof...(Ts)`.
    #[inline]
    pub unsafe fn AllocSize(self) -> usize { self.Offset_4().wrapping_add(8usize.wrapping_mul(self.Size_4())) }
}

impl LayoutImpl_68a0 {
    #[inline]
    pub unsafe fn AllocSize(self) -> usize { self.Offset_4().wrapping_add(8usize.wrapping_mul(self.Size_4())) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutWithStaticSizes_8726 {
    pub base: LayoutImpl_2625,
}

impl LayoutWithStaticSizes_8726 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: LayoutImpl_2625::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutWithStaticSizes_6dc5 {
    pub base: LayoutImpl_68a0,
}

impl LayoutWithStaticSizes_6dc5 {
    #[inline]
    pub unsafe fn new(p1: usize, p2: usize) -> Self { Self { base: LayoutImpl_68a0::new(p1, p2) } }
}
