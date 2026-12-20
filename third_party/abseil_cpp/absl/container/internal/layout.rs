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

use std::marker::PhantomData;
use crate::lib::array::array;
use crate::lib::utility::{integer_sequence, integer_sequence_0, integer_sequence_2, integer_sequence_5};
use crate::src::base::small_vector::SmallVector;
use crate::third_party::abseil_cpp::absl::container::internal::btree::btree_node;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;

/// Note: workaround for https://gcc.gnu.org/PR88115
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignOf<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

pub type AlignOfU32 = AlignOf<map_slot_type<u32, SmallVector<u8, 8>>>;

impl AlignOf<*mut btree_node> {
    pub const VALUE: usize = align_of::<*mut btree_node>();
}

impl AlignOfU32 {
    pub const VALUE: usize = align_of::<map_slot_type<u32, SmallVector<u8, 8>>>();
}

impl AlignOf<u8> {
    pub const VALUE: usize = align_of::<u8>();
}

impl AlignOf<u32> {
    pub const VALUE: usize = align_of::<u32>();
}

/// Returns `q * m` for the smallest `q` such that `q * m >= n`.
/// Requires: `m` is a power of two. It's enforced by IsLegalElementType below.
#[inline]
pub unsafe fn align(n: usize, m: usize) -> usize { n.wrapping_add(m).wrapping_sub(1) & !m.wrapping_sub(1) }

/// Public base class of `Layout` and the result type of `Layout::Partial()`.
///
/// `elements...` contains all template arguments of `Layout` that created this
/// instance.
///
/// `StaticSizeSeq...` is an index_sequence containing the sizes specified at
/// compile-time.
///
/// `RuntimeSizeSeq...` is `[0, NumRuntimeSizes)`, where `NUM_RUNTIME_SIZES` is the
/// number of arguments passed to `Layout::Partial()` or `Layout::Layout()`.
///
/// `SizeSeq...` is `[0, NumSizes)` where `NUM_SIZES` is `NUM_RUNTIME_SIZES` plus
/// the number of sizes in `StaticSizeSeq`.
///
/// `OffsetSeq...` is `[0, NumOffsets)` where `NUM_OFFSETS` is
/// `min(sizeof...(Elements), NumSizes + 1)` (the number of arrays for which we
/// can compute offsets).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutImpl<StaticSizeSeq, RuntimeSizeSeq, const N: usize> {
    /// Arguments of `Layout::Partial()` or `Layout::Layout()`.
    pub size: [usize; N],
    pub _of: PhantomData<(StaticSizeSeq, RuntimeSizeSeq)>,
}

pub type LayoutImpl6 = LayoutImpl<integer_sequence_5<usize>, integer_sequence_0<usize>, 1>;

pub type LayoutImplUsize = LayoutImpl<integer_sequence<usize>, integer_sequence_2<usize>, 2>;

pub type LayoutImplEnum = u32;
impl LayoutImplUsize {
    pub const NUM_TYPES: LayoutImplEnum = 5;
    pub const NUM_STATIC_SIZES: LayoutImplEnum = 3;
    pub const NUM_RUNTIME_SIZES: LayoutImplEnum = 2;
    pub const NUM_SIZES: LayoutImplEnum = 5;
    pub const NUM_OFFSETS: LayoutImplEnum = 5;
}

pub static STATIC_SIZES: rt::Const<array<usize, 5>> = rt::Const::new(array::<usize, 5> { __elems: [1, 0, 4, 6, 7] });

pub static STATIC_SIZES_2: rt::Const<array<usize, 3>> = rt::Const::new(array::<usize, 3> { __elems: [1, 0, 4] });

impl LayoutImpl6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { size: [0; 1], _of: PhantomData } }

    /// Pointer to the beginning of the Nth array.
    ///
    /// `Char` must be `[const] [signed|unsigned] char`.
    ///
    ///   // int[3], 4 bytes of padding, double[4].
    ///   Layout<int, double> x(3, 4);
    ///   unsigned char* p = new unsigned char[x.alloc_size()];
    ///   int* ints = x.pointer<0>(p);
    ///   double* doubles = x.pointer<1>(p);
    ///
    /// Requires: `N <= NumSizes && N < sizeof...(Ts)`.
    /// Requires: `p` is aligned to `Alignment()`.
    #[inline]
    pub unsafe fn pointer_u32(self, p: *mut i8) -> *mut *mut btree_node {
        p.add(self.offset_0()) as *mut *mut btree_node
    }

    #[inline]
    pub unsafe fn pointer_u32_const(self, p: *const i8) -> *const *mut btree_node {
        p.add(self.offset_0()) as *const *mut btree_node
    }

    /// The size of the allocation that fits all arrays.
    ///
    ///   // int[3], 4 bytes of padding, double[4].
    ///   Layout<int, double> x(3, 4);
    ///   unsigned char* p = new unsigned char[x.alloc_size()];  // 48 bytes
    ///
    /// Requires: `NUM_SIZES == sizeof...(Ts)`.
    #[inline]
    pub unsafe fn alloc_size(self) -> usize {
        self.offset::<3, 40, { AlignOf::<*mut btree_node>::VALUE }>()
            .wrapping_add(8usize.wrapping_mul(self.size::<4>()))
    }
}

impl LayoutImplUsize {
    #[inline]
    pub unsafe fn new(sizes: usize, sizes_2: usize) -> Self { Self { size: [sizes, sizes_2], _of: PhantomData } }

    /// Offset in bytes of the Nth array.
    ///
    ///   // int[3], 4 bytes of padding, double[4].
    ///   Layout<int, double> x(3, 4);
    ///   assert(x.Offset<0>() == 0);   // The ints starts from 0.
    ///   assert(x.Offset<1>() == 16);  // The doubles starts from 16.
    ///
    /// Requires: `N <= NumSizes && N < sizeof...(Ts)`.
    #[inline]
    pub unsafe fn offset_4(self) -> usize {
        align(
            self.offset::<2, 1, { AlignOfU32::VALUE }>().wrapping_add(40usize.wrapping_mul(self.size::<3>())),
            AlignOf::<*mut btree_node>::VALUE,
        )
    }

    #[inline]
    pub unsafe fn alloc_size(self) -> usize { self.offset_4().wrapping_add(8usize.wrapping_mul(self.size::<4>())) }
}

impl<StaticSizeSeq: Copy, RuntimeSizeSeq: Copy, const N: usize> LayoutImpl<StaticSizeSeq, RuntimeSizeSeq, N> {
    #[inline]
    pub unsafe fn offset_0(self) -> usize { 0 }

    #[inline]
    pub unsafe fn offset_1(self) -> usize
    where
        Self: Size<0>,
    {
        align(self.offset_0().wrapping_add(8usize.wrapping_mul(<Self as Size<0>>::size(self))), AlignOf::<u32>::VALUE)
    }

    #[inline]
    pub unsafe fn offset<const M: usize, const K: usize, const L: usize>(self) -> usize
    where
        Self: Offset<M> + Size<M>,
    {
        align(<Self as Offset<M>>::offset(self).wrapping_add(K.wrapping_mul(<Self as Size<M>>::size(self))), L)
    }
}

impl LayoutImpl6 {
    /// The number of elements in the Nth array (zero-based).
    ///
    ///   // int[3], 4 bytes of padding, double[4].
    ///   Layout<int, double> x(3, 4);
    ///   assert(x.Size<0>() == 3);
    ///   assert(x.Size<1>() == 4);
    ///
    /// Requires: `N < NumSizes`.
    #[inline]
    pub unsafe fn size<const N: usize>(self) -> usize { *array::<usize, 5>::index(STATIC_SIZES.p(), N) }

    #[inline]
    pub unsafe fn pointer<const N: usize, T: Copy>(self, p: *mut i8) -> *mut T
    where
        Self: Offset<N>,
    {
        p.add(<Self as Offset<N>>::offset(self)) as *mut T
    }

    #[inline]
    pub unsafe fn pointer_str<const N: usize, T: Copy>(self, p: *const i8) -> *const T
    where
        Self: Offset<N>,
    {
        p.add(<Self as Offset<N>>::offset(self)) as *const T
    }
}

impl LayoutImplUsize {
    #[inline]
    pub unsafe fn size_2<const N: usize>(self) -> usize { *array::<usize, 3>::index(STATIC_SIZES_2.p(), N) }

    #[inline]
    pub unsafe fn size<const N: usize>(self) -> usize { self.size[N - LayoutImplUsize::NUM_STATIC_SIZES as usize] }
}

pub trait Offset<const N: usize>: Sized {
    unsafe fn offset(this: Self) -> usize;
}

pub trait Size<const N: usize>: Sized {
    unsafe fn size(this: Self) -> usize;
}

impl<StaticSizeSeq: Copy, RuntimeSizeSeq: Copy, const N: usize> Offset<1>
    for LayoutImpl<StaticSizeSeq, RuntimeSizeSeq, N>
where
    Self: Size<0>,
{
    #[inline(always)]
    unsafe fn offset(this: Self) -> usize { LayoutImpl::<StaticSizeSeq, RuntimeSizeSeq, N>::offset_1(this) }
}

impl<T: Copy, U: Copy, const N: usize> Offset<2> for LayoutImpl<T, U, N>
where
    Self: Size<0> + Size<1>,
{
    #[inline(always)]
    unsafe fn offset(this: Self) -> usize { LayoutImpl::<T, U, N>::offset::<1, 4, { AlignOf::<u8>::VALUE }>(this) }
}

impl<T: Copy, U: Copy, const N: usize> Offset<3> for LayoutImpl<T, U, N>
where
    Self: Size<0> + Size<1> + Size<2>,
{
    #[inline(always)]
    unsafe fn offset(this: Self) -> usize { LayoutImpl::<T, U, N>::offset::<2, 1, { AlignOfU32::VALUE }>(this) }
}

rt::forward!(LayoutImpl6 as Offset<4>: offset(this: Self) -> usize = Self::offset::<3, 40, { AlignOf::<*mut btree_node>::VALUE }>);

impl<const N: usize> Size<N> for LayoutImpl6 {
    #[inline(always)]
    unsafe fn size(this: Self) -> usize { LayoutImpl6::size::<N>(this) }
}

impl<const N: usize> Size<N> for LayoutImplUsize {
    #[inline(always)]
    unsafe fn size(this: Self) -> usize { LayoutImplUsize::size_2::<N>(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutWithStaticSizes<StaticSizeSeq, T, const N: usize> {
    pub base: LayoutImpl<StaticSizeSeq, T, N>,
    pub _of: PhantomData<(StaticSizeSeq, T)>,
}

pub type LayoutWithStaticSizes6 = LayoutWithStaticSizes<integer_sequence_5<usize>, integer_sequence_0<usize>, 1>;

impl LayoutWithStaticSizes6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: LayoutImpl6::new(), _of: PhantomData } }
}

pub type LayoutWithStaticSizesU32 = LayoutWithStaticSizes<integer_sequence<usize>, integer_sequence_2<usize>, 2>;

impl LayoutWithStaticSizesU32 {
    #[inline]
    pub unsafe fn with_usize(p1: usize, p2: usize) -> Self {
        Self { base: LayoutImplUsize::new(p1, p2), _of: PhantomData }
    }
}
