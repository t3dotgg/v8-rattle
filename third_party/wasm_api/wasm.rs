// From third_party/wasm-api/wasm.h, third_party/wasm-api/wasm.hh

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::AssignMove;
use crate::imports::strncpy;
use crate::include::cppgc::cross_thread_persistent::ToBool;
use crate::lib::memory::{
    UniquePtrArrayDefaultDelete, UniquePtrExternUniquePtrArray, UniquePtrI8Array, UniquePtrValTypeUniquePtrArray,
    unique_ptr,
};
use crate::lib::string::basic_string;
use crate::src::wasm::c_api::{
    Destroy, wasm_exporttype_t, wasm_extern_t, wasm_externtype_t, wasm_frame_t, wasm_functype_t, wasm_globaltype_t,
    wasm_importtype_t, wasm_memorytype_t, wasm_ref_t, wasm_tabletype_t, wasm_valtype_t,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_byte_vec_t {
    pub size: usize,
    pub data: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_limits_t {
    pub min: u32,
    pub max: u32,
}

// Value Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_valtype_vec_t {
    // Value Types
    pub size: usize,
    // Value Types
    pub data: *mut *mut wasm_valtype_t,
}

// Function Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_functype_vec_t {
    // Function Types
    pub size: usize,
    // Function Types
    pub data: *mut *mut wasm_functype_t,
}

// Global Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_globaltype_vec_t {
    // Global Types
    pub size: usize,
    // Global Types
    pub data: *mut *mut wasm_globaltype_t,
}

// Table Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_tabletype_vec_t {
    // Table Types
    pub size: usize,
    // Table Types
    pub data: *mut *mut wasm_tabletype_t,
}

// Memory Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_memorytype_vec_t {
    // Memory Types
    pub size: usize,
    // Memory Types
    pub data: *mut *mut wasm_memorytype_t,
}

// Extern Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_externtype_vec_t {
    // Extern Types
    pub size: usize,
    // Extern Types
    pub data: *mut *mut wasm_externtype_t,
}

// Import Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_importtype_vec_t {
    // Import Types
    pub size: usize,
    // Import Types
    pub data: *mut *mut wasm_importtype_t,
}

// Export Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_exporttype_vec_t {
    // Export Types
    pub size: usize,
    // Export Types
    pub data: *mut *mut wasm_exporttype_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_val_t {
    pub kind: u8,
    pub of: WasmValTUnion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmValTUnion {
    pub i64_: isize,
}

impl WasmValTUnion {
    #[inline(always)]
    pub unsafe fn i32_(&self) -> *mut i32 { &raw const self.i64_ as *mut i32 }

    #[inline(always)]
    pub unsafe fn f32_(&self) -> *mut f32 { &raw const self.i64_ as *mut f32 }

    #[inline(always)]
    pub unsafe fn f64_(&self) -> *mut f64 { &raw const self.i64_ as *mut f64 }

    #[inline(always)]
    pub unsafe fn ref_(&self) -> *mut *mut wasm_ref_t { &raw const self.i64_ as *mut *mut wasm_ref_t }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_val_vec_t {
    pub size: usize,
    pub data: *mut wasm_val_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_frame_vec_t {
    pub size: usize,
    pub data: *mut *mut wasm_frame_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_extern_vec_t {
    pub size: usize,
    pub data: *mut *mut wasm_extern_t,
}

// Vectors

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec<T> {
    pub size: usize,
    pub data: UniquePtrArrayDefaultDelete<[T; 0], *mut T>,
}

pub type VecExportType = vec<unique_ptr<ExportType, destroyer>>;

pub type VecExtern = vec<unique_ptr<Extern, destroyer>>;

pub type VecExternType = vec<unique_ptr<ExternType, destroyer>>;

pub type VecFrame = vec<unique_ptr<Frame, destroyer>>;

pub type VecFuncType = vec<unique_ptr<FuncType, destroyer>>;

pub type VecGlobalType = vec<unique_ptr<GlobalType, destroyer>>;

pub type VecImportType = vec<unique_ptr<ImportType, destroyer>>;

pub type VecMemoryType = vec<unique_ptr<MemoryType, destroyer>>;

pub type VecTableType = vec<unique_ptr<TableType, destroyer>>;

pub type VecValType = vec<unique_ptr<ValType, destroyer>>;

pub const INVALID_SIZE: usize = usize::MAX;

impl<T: Copy> vec<T> {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::with_data(
            size,
            if size != 0 {
                rt::operator_new_nothrow(rt::array_size::<T>(size, 0)) as *mut T
            } else {
                std::ptr::null_mut::<T>()
            },
        )
    }

    #[inline]
    pub unsafe fn with_data(size: usize, data: *mut T) -> Self {
        Self { size, data: UniquePtrArrayDefaultDelete::<[T; 0], *mut T>::with_ptr(data) }
    }

    #[inline]
    pub unsafe fn new_move(that: *mut Self) -> Self {
        let this = Self::with_data(
            (*that).size,
            UniquePtrArrayDefaultDelete::<[T; 0], *mut T>::release(&raw mut (*that).data),
        );
        (*that).size = INVALID_SIZE;
        this
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        UniquePtrArrayDefaultDelete::<[T; 0], *mut T>::destroy(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: rt::Destroy,
    {
        UniquePtrArrayDefaultDelete::<[T; 0], *mut T>::destroy_2(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).size != INVALID_SIZE }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size }

    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut T {
        (*this).size = INVALID_SIZE;
        UniquePtrArrayDefaultDelete::<[T; 0], *mut T>::release(&raw mut (*this).data)
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, that: *mut Self) -> *mut Self
    where
        Self: Reset,
    {
        <Self as Reset>::reset(this, that);
        this
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, i: usize) -> *mut T {
        UniquePtrArrayDefaultDelete::<[T; 0], *mut T>::index_3(&raw const (*this).data, i)
    }

    #[inline]
    pub unsafe fn index_const_2(this: *const Self, i: usize) -> *const T { (*this).data.index(i) }

    #[inline]
    pub unsafe fn index_const(this: *const Self, i: usize) -> *const T {
        UniquePtrArrayDefaultDelete::<[T; 0], *mut T>::index_3(&raw const (*this).data, i)
    }

    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize)
    where
        Self: New,
    {
        *ret = <Self as New>::new(size);
    }

    #[inline]
    pub unsafe fn make_with_size(ret: *mut Self, size: usize, init: *mut T)
    where
        Self: rt::Destroy,
    {
        *ret = Self::new(size);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            for i in 0..size {
                *(*ret).data.index(i) = *init.add(i);
            }
        }
        core::mem::forget(_v);
    }

    #[inline]
    pub unsafe fn make_with_size_2(ret: *mut Self, size: usize, init: *mut T)
    where
        Self: rt::Destroy + New,
        T: AssignMove<*mut T, (), ()>,
    {
        *ret = <Self as New>::new(size);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            for i in 0..size {
                let a = init.add(i);
                <T as AssignMove<*mut T, (), ()>>::assign_move(
                    UniquePtrArrayDefaultDelete::<[T; 0], *mut T>::index_3(&raw const (*ret).data, i),
                    a,
                );
            }
        }
        core::mem::forget(_v);
    }

    /// TODO(mvsc): MVSC requires this special case:
    #[inline]
    pub unsafe fn make(ret: *mut Self)
    where
        Self: New,
    {
        *ret = <Self as New>::new(0);
    }

    #[inline]
    pub unsafe fn make_with_args_3(
        ret: *mut Self,
        args: *mut T,
        args_2: *mut T,
        args_3: *mut T,
        args_4: *mut T,
        args_5: *mut T,
    ) where
        Self: rt::Destroy + New,
        T: rt::Destroy + modules_fuzztest::New<*mut T, false, (), (), (), false> + AssignMove<*mut T, (), ()>,
    {
        rt::scoped!(
            [T; 5],
            data = [
                <T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(args),
                <T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(args_2),
                <T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(args_3),
                <T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(args_4),
                <T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(args_5)
            ]
        );
        Self::make_with_size_2(ret, 5, &raw mut data as *mut T);
    }

    #[inline]
    pub unsafe fn make_with_args_move(ret: *mut Self, args: *mut T, args_2: *mut T, args_3: *mut T, args_4: *mut T)
    where
        Self: rt::Destroy + New,
        T: rt::Destroy + modules_fuzztest::New<*mut T, false, (), (), (), false> + AssignMove<*mut T, (), ()>,
    {
        rt::scoped!(
            [T; 4],
            data = [
                <T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(args),
                <T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(args_2),
                <T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(args_3),
                <T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(args_4)
            ]
        );
        Self::make_with_size_2(ret, 4, &raw mut data as *mut T);
    }

    #[inline]
    pub unsafe fn make_with_args_2(ret: *mut Self, args: *mut T, args_2: *mut T)
    where
        Self: rt::Destroy + New,
        T: rt::Destroy + modules_fuzztest::New<*mut T, false, (), (), (), false> + AssignMove<*mut T, (), ()>,
    {
        rt::scoped!(
            [T; 2],
            data = [
                <T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(args),
                <T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(args_2)
            ]
        );
        Self::make_with_size_2(ret, 2, &raw mut data as *mut T);
    }

    #[inline]
    pub unsafe fn make_with_args(ret: *mut Self, args: *mut T)
    where
        Self: rt::Destroy + New,
        T: rt::Destroy + modules_fuzztest::New<*mut T, false, (), (), (), false> + AssignMove<*mut T, (), ()>,
    {
        rt::scoped!([T; 1], data = [<T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(args)]);
        Self::make_with_size_2(ret, 1, &raw mut data as *mut T);
    }

    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut T) { *ret = Self::with_data(size, data); }
}

impl<T: Copy> vec<unique_ptr<T, destroyer>> {
    #[inline]
    pub unsafe fn from_usize(size: usize) -> Self {
        Self::with_data(
            size,
            if size != 0 {
                let p = rt::start_array::<unique_ptr<T, destroyer>, _>(
                    rt::operator_new_nothrow(rt::array_size::<unique_ptr<T, destroyer>>(
                        size,
                        rt::array_cookie::<unique_ptr<T, destroyer>>(),
                    )),
                    size,
                );
                if !p.is_null() {
                    rt::construct_array(p, size, |e_2| *e_2 = unique_ptr::<T, destroyer>::new());
                }
                p
            } else {
                std::ptr::null_mut::<unique_ptr<T, destroyer>>()
            },
        )
    }

    #[inline]
    pub unsafe fn reset_with_that(this: *mut Self, that: *mut Self)
    where
        unique_ptr<T, destroyer>: rt::Destroy,
    {
        (*this).size = (*that).size;
        UniquePtrArrayDefaultDelete::<[unique_ptr<T, destroyer>; 0], *mut unique_ptr<T, destroyer>>::reset_with_ptr_ptr_2(&raw mut (*this).data, UniquePtrArrayDefaultDelete::<[unique_ptr<T, destroyer>; 0], *mut unique_ptr<T, destroyer>>::release(&raw mut (*that).data));
        (*that).size = INVALID_SIZE;
    }
}

impl vec<Val> {
    #[inline]
    pub unsafe fn from_val(size: usize) -> Self {
        Self::with_data(
            size,
            if size != 0 {
                let p = rt::start_array::<Val, _>(
                    rt::operator_new_nothrow(rt::array_size::<Val>(size, rt::array_cookie::<Val>())),
                    size,
                );
                if !p.is_null() {
                    rt::construct_array(p, size, |e_2| *e_2 = Val::new());
                }
                p
            } else {
                std::ptr::null_mut::<Val>()
            },
        )
    }

    #[inline]
    pub unsafe fn make_with_args_val(
        ret: *mut Self,
        args: *mut Val,
        args_2: *mut Val,
        args_3: *mut Val,
        args_4: *mut Val,
        args_5: *mut Val,
        args_6: *mut Val,
        args_7: *mut Val,
        args_8: *mut Val,
        args_9: *mut Val,
        args_10: *mut Val,
        args_11: *mut Val,
        args_12: *mut Val,
        args_13: *mut Val,
        args_14: *mut Val,
    ) {
        rt::local!(data, [Val; 14]);
        *(data as *mut Val) = Val::new_move(args);
        *(data as *mut Val).add(1) = Val::new_move(args_2);
        *(data as *mut Val).add(2) = Val::new_move(args_3);
        *(data as *mut Val).add(3) = Val::new_move(args_4);
        *(data as *mut Val).add(4) = Val::new_move(args_5);
        *(data as *mut Val).add(5) = Val::new_move(args_6);
        *(data as *mut Val).add(6) = Val::new_move(args_7);
        *(data as *mut Val).add(7) = Val::new_move(args_8);
        *(data as *mut Val).add(8) = Val::new_move(args_9);
        *(data as *mut Val).add(9) = Val::new_move(args_10);
        *(data as *mut Val).add(10) = Val::new_move(args_11);
        *(data as *mut Val).add(11) = Val::new_move(args_12);
        *(data as *mut Val).add(12) = Val::new_move(args_13);
        *(data as *mut Val).add(13) = Val::new_move(args_14);
        let _data = rt::guard(data);
        Self::make_with_size_2(ret, 14, data as *mut Val);
    }
}

impl vec<i8> {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const i8 { (*this).data.get() }

    #[inline]
    pub unsafe fn get_mut(this: *mut Self) -> *mut i8 { (*this).data.get() }

    #[inline]
    pub unsafe fn reset_with_that_i8(this: *mut Self, that: *mut Self) {
        (*this).size = (*that).size;
        UniquePtrI8Array::reset_with_ptr(&raw mut (*this).data, UniquePtrI8Array::release(&raw mut (*that).data));
        (*that).size = INVALID_SIZE;
    }

    #[inline]
    pub unsafe fn copy(ret: *mut Self, this: *const Self) {
        *ret = Self::new((*this).size);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            let mut i: usize = 0;
            while i < (*this).size {
                *(*ret).data.index(i) = *(*this).data.index(i);
                i += 1;
            }
        }
        core::mem::forget(_v);
    }

    #[inline]
    pub unsafe fn make_with_s(ret: *mut Self, s: *mut basic_string<i8>) {
        *ret = Self::new(<basic_string<i8>>::length(s));
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            strncpy(Self::get_mut(ret), <basic_string<i8>>::data_mut(s), <basic_string<i8>>::length(s));
        }
        core::mem::forget(_v);
    }
}

impl VecExtern {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        (*this).size = INVALID_SIZE;
        UniquePtrExternUniquePtrArray::reset_3(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn invalid(ret: *mut Self) {
        *ret = Self::with_data(INVALID_SIZE, std::ptr::null_mut::<unique_ptr<Extern, destroyer>>());
    }
}

impl vec<*mut Extern> {
    #[inline]
    pub unsafe fn index_extern(this: *mut Self, i: usize) -> *mut *mut Extern { (*this).data.index(i) }

    #[inline]
    pub unsafe fn make_with_args_extern(ret: *mut Self, args: *mut Func) {
        let mut data: [*mut Extern; 1] = [args as *mut Extern];
        Self::make_with_size(ret, 1, &raw mut data as *mut *mut Extern);
    }

    #[inline]
    pub unsafe fn make_with_args_global(
        ret: *mut Self,
        args: *mut Global,
        args_2: *mut Global,
        args_3: *mut Global,
        args_4: *mut Global,
    ) {
        let mut data: [*mut Extern; 4] =
            [args as *mut Extern, args_2 as *mut Extern, args_3 as *mut Extern, args_4 as *mut Extern];
        Self::make_with_size(ret, 4, &raw mut data as *mut *mut Extern);
    }
}

impl VecValType {
    /// TODO: This can't be used for e.g. vec<Val>
    #[inline]
    pub unsafe fn deep_copy(ret: *mut Self, this: *const Self) {
        *ret = Self::from_usize((*this).size);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            let mut i: usize = 0;
            while i < (*this).size {
                {
                    rt::temp!(t, unique_ptr<ValType, destroyer>);
                    *t.p() =
                        ValType::copy((*UniquePtrValTypeUniquePtrArray::index_3(&raw const (*this).data, i)).arrow());
                    let a = t.live();
                    unique_ptr::<ValType, destroyer>::assign_move::<(), ()>(
                        UniquePtrValTypeUniquePtrArray::index_3(&raw const (*ret).data, i),
                        a,
                    );
                }
                i += 1;
            }
        }
        core::mem::forget(_v);
    }

    #[inline]
    pub unsafe fn make_with_args_val_type(
        ret: *mut Self,
        args: *mut unique_ptr<ValType, destroyer>,
        args_2: *mut unique_ptr<ValType, destroyer>,
        args_3: *mut unique_ptr<ValType, destroyer>,
        args_4: *mut unique_ptr<ValType, destroyer>,
        args_5: *mut unique_ptr<ValType, destroyer>,
        args_6: *mut unique_ptr<ValType, destroyer>,
        args_7: *mut unique_ptr<ValType, destroyer>,
        args_8: *mut unique_ptr<ValType, destroyer>,
        args_9: *mut unique_ptr<ValType, destroyer>,
        args_10: *mut unique_ptr<ValType, destroyer>,
        args_11: *mut unique_ptr<ValType, destroyer>,
        args_12: *mut unique_ptr<ValType, destroyer>,
        args_13: *mut unique_ptr<ValType, destroyer>,
        args_14: *mut unique_ptr<ValType, destroyer>,
    ) {
        rt::scoped!(
            [unique_ptr<ValType, destroyer>; 14],
            data = [
                unique_ptr::<ValType, destroyer>::new_move(args),
                unique_ptr::<ValType, destroyer>::new_move(args_2),
                unique_ptr::<ValType, destroyer>::new_move(args_3),
                unique_ptr::<ValType, destroyer>::new_move(args_4),
                unique_ptr::<ValType, destroyer>::new_move(args_5),
                unique_ptr::<ValType, destroyer>::new_move(args_6),
                unique_ptr::<ValType, destroyer>::new_move(args_7),
                unique_ptr::<ValType, destroyer>::new_move(args_8),
                unique_ptr::<ValType, destroyer>::new_move(args_9),
                unique_ptr::<ValType, destroyer>::new_move(args_10),
                unique_ptr::<ValType, destroyer>::new_move(args_11),
                unique_ptr::<ValType, destroyer>::new_move(args_12),
                unique_ptr::<ValType, destroyer>::new_move(args_13),
                unique_ptr::<ValType, destroyer>::new_move(args_14)
            ]
        );
        Self::make_with_size_2(ret, 14, &raw mut data as *mut unique_ptr<ValType, destroyer>);
    }
}

impl vec<*mut Extern> {
    #[inline]
    pub unsafe fn make_with_args_func<T: Copy>(ret: *mut Self, args: *mut T, args_2: *mut Func) {
        let mut data: [*mut Extern; 2] = [args as *mut Extern, args_2 as *mut Extern];
        Self::make_with_size(ret, 2, &raw mut data as *mut *mut Extern);
    }
}

impl rt::Destroy for vec<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec<i8>) { vec::<i8>::destroy_2(this) }
}

impl rt::Destroy for VecExportType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VecExportType) { VecExportType::destroy(this) }
}

impl rt::Destroy for VecExtern {
    #[inline(always)]
    unsafe fn destroy(this: *mut VecExtern) { VecExtern::destroy(this) }
}

impl rt::Destroy for VecExternType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VecExternType) { VecExternType::destroy(this) }
}

impl rt::Destroy for VecFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut VecFrame) { VecFrame::destroy(this) }
}

impl rt::Destroy for VecFuncType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VecFuncType) { VecFuncType::destroy(this) }
}

impl rt::Destroy for VecGlobalType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VecGlobalType) { VecGlobalType::destroy(this) }
}

impl rt::Destroy for VecImportType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VecImportType) { VecImportType::destroy(this) }
}

impl rt::Destroy for VecMemoryType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VecMemoryType) { VecMemoryType::destroy(this) }
}

impl rt::Destroy for VecTableType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VecTableType) { VecTableType::destroy(this) }
}

impl rt::Destroy for VecValType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VecValType) { VecValType::destroy(this) }
}

impl rt::Destroy for vec<*mut Extern> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec<*mut Extern>) { vec::<*mut Extern>::destroy_2(this) }
}

impl rt::Destroy for vec<Val> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec<Val>) { vec::<Val>::destroy(this) }
}

pub trait New: Sized {
    unsafe fn new(size: usize) -> Self;
}

impl New for vec<i8> {
    #[inline(always)]
    unsafe fn new(size: usize) -> Self { vec::<i8>::new(size) }
}

impl New for vec<*mut Extern> {
    #[inline(always)]
    unsafe fn new(size: usize) -> Self { vec::<*mut Extern>::new(size) }
}

impl<T: Copy> New for vec<unique_ptr<T, destroyer>> {
    #[inline(always)]
    unsafe fn new(size: usize) -> Self { vec::<unique_ptr<T, destroyer>>::from_usize(size) }
}

impl New for vec<Val> {
    #[inline(always)]
    unsafe fn new(size: usize) -> Self { vec::<Val>::from_val(size) }
}

impl<T: Copy> ToBool for vec<T> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { vec::<T>::to_bool(this) }
}

pub trait Reset: Sized {
    unsafe fn reset(this: *mut Self, that: *mut Self);
}

impl Reset for vec<i8> {
    #[inline(always)]
    unsafe fn reset(this: *mut Self, that: *mut Self) { vec::<i8>::reset_with_that_i8(this, that) }
}

impl<T: Copy> Reset for vec<unique_ptr<T, destroyer>>
where
    unique_ptr<T, destroyer>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn reset(this: *mut Self, that: *mut Self) { vec::<unique_ptr<T, destroyer>>::reset_with_that(this, that) }
}

// Ownership

#[repr(C)]
#[derive(Clone, Copy)]
pub struct destroyer {
    pub _empty: u8,
}

impl destroyer {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *mut Self, ptr: *mut T)
    where
        T: Destroy,
    {
        <T as Destroy>::destroy(ptr);
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy>(this: *mut Self, ptr: *mut T)
    where
        U: Destroy,
    {
        <U as Destroy>::destroy(ptr as *mut U);
    }
}

pub unsafe fn make_own<T: Copy>(ptr: *mut T) -> unique_ptr<T, destroyer> { unique_ptr::with_p(ptr) }

//
// Runtime Environment

// Configuration

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Config {
    pub _empty: u8,
}

// Engine

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Engine {
    pub _empty: u8,
}

// Store

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Store {
    pub _empty: u8,
}

impl Mutability {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn mutability(number: u8) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mutability {
    CONST,
    VAR,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Limits {
    pub min: u32,
    pub max: u32,
}

impl Limits {
    #[inline]
    pub unsafe fn new(min: u32, max: u32) -> Self { Self { min, max } }
}

// Value Types

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ValKind {
    I32,
    I64,
    F32,
    F64,
    EXTERNREF = 128,
    FUNCREF,
}

impl ValKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn val_kind(number: u8) -> Self {
        if !matches!(number, 0..=3 | 128..=129) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn is_ref(k: ValKind) -> bool { k as u8 >= ValKind::EXTERNREF as u8 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValType {
    pub _empty: u8,
}

impl ValType {
    #[inline]
    pub unsafe fn is_ref(this: *const Self) -> bool { is_ref(Self::kind(this)) }
}

// External Types

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExternKind {
    FUNC,
    GLOBAL,
    TABLE,
    MEMORY,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternType {
    pub _empty: u8,
}

// Function Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncType {
    pub _empty: u8,
}

// Global Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalType {
    pub _empty: u8,
}

// Table Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableType {
    pub _empty: u8,
}

// Memory Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportType {
    pub _empty: u8,
}

// Export Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportType {
    pub _empty: u8,
}

//
// Runtime Objects

// References

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ref {
    pub _empty: u8,
}

// Values

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Val {
    pub kind: ValKind,
    pub impl_: ValImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValImpl {
    pub i64_: isize,
}

impl ValImpl {
    #[inline(always)]
    pub unsafe fn i32_(&self) -> *mut i32 { &raw const self.i64_ as *mut i32 }

    #[inline(always)]
    pub unsafe fn f32_(&self) -> *mut f32 { &raw const self.i64_ as *mut f32 }

    #[inline(always)]
    pub unsafe fn f64_(&self) -> *mut f64 { &raw const self.i64_ as *mut f64 }

    #[inline(always)]
    pub unsafe fn ref_(&self) -> *mut *mut Ref { &raw const self.i64_ as *mut *mut Ref }
}

impl Val {
    #[inline]
    pub unsafe fn with_kind(kind: ValKind, impl_: ValImpl) -> Self { Self { kind, impl_ } }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { kind: ValKind::EXTERNREF, impl_: rt::room!(ValImpl) };
        *this.impl_.ref_() = std::ptr::null_mut::<Ref>();
        this
    }

    #[inline]
    pub unsafe fn with_i(i: i32) -> Self {
        let mut this = Self { kind: ValKind::I32, impl_: rt::room!(ValImpl) };
        *this.impl_.i32_() = i;
        this
    }

    #[inline]
    pub unsafe fn with_i_isize(i: isize) -> Self {
        let mut this = Self { kind: ValKind::I64, impl_: rt::room!(ValImpl) };
        this.impl_.i64_ = i;
        this
    }

    #[inline]
    pub unsafe fn with_z(z: f32) -> Self {
        let mut this = Self { kind: ValKind::F32, impl_: rt::room!(ValImpl) };
        *this.impl_.f32_() = z;
        this
    }

    #[inline]
    pub unsafe fn with_z_f64(z: f64) -> Self {
        let mut this = Self { kind: ValKind::F64, impl_: rt::room!(ValImpl) };
        *this.impl_.f64_() = z;
        this
    }

    #[inline]
    pub unsafe fn with_r(r: *mut unique_ptr<Ref, destroyer>) -> Self {
        let mut this = Self { kind: ValKind::EXTERNREF, impl_: rt::room!(ValImpl) };
        *this.impl_.ref_() = unique_ptr::<Ref, destroyer>::release(r);
        this
    }

    #[inline]
    pub unsafe fn new_move(that: *mut Self) -> Self {
        let this = Self { kind: (*that).kind, impl_: (*that).impl_ };
        if Self::is_ref(&raw const this) {
            *(*that).impl_.ref_() = std::ptr::null_mut::<Ref>();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::reset(this); }

    #[inline]
    pub unsafe fn is_ref(this: *const Self) -> bool { is_ref((*this).kind) }

    #[inline]
    pub unsafe fn i32_with_x(ret: *mut Self, x: i32) { *ret = Self::with_i(x); }

    #[inline]
    pub unsafe fn i64_with_x(ret: *mut Self, x: isize) { *ret = Self::with_i_isize(x); }

    #[inline]
    pub unsafe fn f32_with_x(ret: *mut Self, x: f32) { *ret = Self::with_z(x); }

    #[inline]
    pub unsafe fn f64_with_x(ret: *mut Self, x: f64) { *ret = Self::with_z_f64(x); }

    #[inline]
    pub unsafe fn ref_with_x(ret: *mut Self, x: *mut unique_ptr<Ref, destroyer>) { *ret = Self::with_r(x); }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if Self::is_ref(this) && !(*(*this).impl_.ref_()).is_null() {
            destroyer::call::<Ref>(&mut rt::zeroed!(destroyer), *(*this).impl_.ref_());
            *(*this).impl_.ref_() = std::ptr::null_mut::<Ref>();
        }
    }

    #[inline]
    pub unsafe fn reset_with_that(this: *mut Self, that: *mut Self) {
        Self::reset(this);
        (*this).kind = (*that).kind;
        (*this).impl_ = (*that).impl_;
        if Self::is_ref(this) {
            *(*that).impl_.ref_() = std::ptr::null_mut::<Ref>();
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, that: *mut Self) -> *mut Self {
        Self::reset_with_that(this, that);
        this
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> ValKind { (*this).kind }

    #[inline]
    pub unsafe fn i32(this: *const Self) -> i32 { *(*this).impl_.i32_() }

    #[inline]
    pub unsafe fn i64(this: *const Self) -> isize { (*this).impl_.i64_ }

    #[inline]
    pub unsafe fn f32(this: *const Self) -> f32 { *(*this).impl_.f32_() }

    #[inline]
    pub unsafe fn f64(this: *const Self) -> f64 { *(*this).impl_.f64_() }

    #[inline]
    pub unsafe fn ref_(this: *const Self) -> *mut Ref { *(*this).impl_.ref_() }

    #[inline]
    pub unsafe fn release_ref(this: *mut Self) -> unique_ptr<Ref, destroyer> {
        let ref_ = *(*this).impl_.ref_();
        *(*this).impl_.ref_() = std::ptr::null_mut::<Ref>();
        unique_ptr::with_p(ref_)
    }

    #[inline]
    pub unsafe fn copy(ret: *mut Self, this: *const Self) {
        if Self::is_ref(this) && !(*(*this).impl_.ref_()).is_null() {
            // TODO(mvsc): MVSC cannot handle this:
            // impl impl = {.ref = impl_.ref->copy().release()};
            let mut impl_ = rt::room!(ValImpl);
            *impl_.ref_() = unique_ptr::<Ref, destroyer>::release(&mut rt::scoped(Ref::copy(*(*this).impl_.ref_())).0);
            *ret = Self::with_kind((*this).kind, impl_);
        } else {
            *ret = Self::with_kind((*this).kind, (*this).impl_);
        }
    }
}

impl rt::Destroy for Val {
    #[inline(always)]
    unsafe fn destroy(this: *mut Val) { Val::destroy(this) }
}

impl modules_fuzztest::New<*mut Val, false, (), (), (), false> for Val {
    #[inline(always)]
    unsafe fn new(that: *mut Self) -> Self { Val::new_move(that) }
}

impl AssignMove<*mut Val, (), ()> for Val {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, that: *mut Self) -> *mut Self { Val::assign_move(this, that) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frame {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Trap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module {
    pub _empty: u8,
}

// Shared objects

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shared {
    pub _empty: u8,
}

// Foreign Objects

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Foreign {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extern {
    pub _empty: u8,
}

// Function Instances

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Func {
    pub _empty: u8,
}

// Global Instances

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global {
    pub _empty: u8,
}

// Table Instances

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table {
    pub _empty: u8,
}

// Memory Instances

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory {
    pub _empty: u8,
}

// Module Instances

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instance {
    pub _empty: u8,
}
