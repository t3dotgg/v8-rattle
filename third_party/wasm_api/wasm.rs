// From third_party/wasm-api/wasm.h, third_party/wasm-api/wasm.hh

use crate::imports::strncpy;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3dab3, __Cr_unique_ptr_80a71, unique_ptr_1c29, unique_ptr_8a25, unique_ptr_Val_array,
    unique_ptr_i8_array,
};
use crate::lib::string::basic_string;
use crate::src::wasm::c_api::{
    StoreImpl, wasm_config_t, wasm_exporttype_t, wasm_extern_t, wasm_externtype_t, wasm_frame_t, wasm_functype_t,
    wasm_globaltype_t, wasm_importtype_t, wasm_memorytype_t, wasm_ref_t, wasm_tabletype_t, wasm_trap_t, wasm_valtype_t,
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
    pub of: wasm_val_t_Union,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_val_t_Union {
    pub i64_: isize,
}

impl wasm_val_t_Union {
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
    pub size_: usize,
    pub data_: __Cr_unique_ptr_80a71<[T; 0], *mut T>,
}

impl rt::Destroy for vec<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec<i8>) { vec::<i8>::wasm_dtor_2bfef(this) }
}

pub type vec_unique_ptr_ExportType_destroyer = vec<__Cr_unique_ptr_3dab3<ExportType, destroyer>>;

impl rt::Destroy for vec_unique_ptr_ExportType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_ExportType_destroyer) {
        vec_unique_ptr_ExportType_destroyer::wasm_dtor_19993(this)
    }
}

pub type vec_unique_ptr_Extern_destroyer = vec<__Cr_unique_ptr_3dab3<Extern, destroyer>>;

impl rt::Destroy for vec_unique_ptr_Extern_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_Extern_destroyer) {
        vec_unique_ptr_Extern_destroyer::wasm_dtor_19993(this)
    }
}

pub type vec_unique_ptr_ExternType_destroyer = vec<__Cr_unique_ptr_3dab3<ExternType, destroyer>>;

impl rt::Destroy for vec_unique_ptr_ExternType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_ExternType_destroyer) {
        vec_unique_ptr_ExternType_destroyer::wasm_dtor_19993(this)
    }
}

pub type vec_unique_ptr_Frame_destroyer = vec<__Cr_unique_ptr_3dab3<Frame, destroyer>>;

impl rt::Destroy for vec_unique_ptr_Frame_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_Frame_destroyer) {
        vec_unique_ptr_Frame_destroyer::wasm_dtor_19993(this)
    }
}

pub type vec_unique_ptr_FuncType_destroyer = vec<__Cr_unique_ptr_3dab3<FuncType, destroyer>>;

impl rt::Destroy for vec_unique_ptr_FuncType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_FuncType_destroyer) {
        vec_unique_ptr_FuncType_destroyer::wasm_dtor_19993(this)
    }
}

pub type vec_unique_ptr_GlobalType_destroyer = vec<__Cr_unique_ptr_3dab3<GlobalType, destroyer>>;

impl rt::Destroy for vec_unique_ptr_GlobalType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_GlobalType_destroyer) {
        vec_unique_ptr_GlobalType_destroyer::wasm_dtor_19993(this)
    }
}

pub type vec_unique_ptr_ImportType_destroyer = vec<__Cr_unique_ptr_3dab3<ImportType, destroyer>>;

impl rt::Destroy for vec_unique_ptr_ImportType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_ImportType_destroyer) {
        vec_unique_ptr_ImportType_destroyer::wasm_dtor_19993(this)
    }
}

pub type vec_unique_ptr_MemoryType_destroyer = vec<__Cr_unique_ptr_3dab3<MemoryType, destroyer>>;

impl rt::Destroy for vec_unique_ptr_MemoryType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_MemoryType_destroyer) {
        vec_unique_ptr_MemoryType_destroyer::wasm_dtor_19993(this)
    }
}

pub type vec_unique_ptr_TableType_destroyer = vec<__Cr_unique_ptr_3dab3<TableType, destroyer>>;

impl rt::Destroy for vec_unique_ptr_TableType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_TableType_destroyer) {
        vec_unique_ptr_TableType_destroyer::wasm_dtor_19993(this)
    }
}

pub type vec_unique_ptr_ValType_destroyer = vec<__Cr_unique_ptr_3dab3<ValType, destroyer>>;

impl rt::Destroy for vec_unique_ptr_ValType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_ValType_destroyer) {
        vec_unique_ptr_ValType_destroyer::wasm_dtor_19993(this)
    }
}

impl rt::Destroy for vec<*mut Extern> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec<*mut Extern>) { vec::<*mut Extern>::wasm_dtor_2bfef(this) }
}

impl rt::Destroy for vec<Val> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec<Val>) { vec::<Val>::wasm_dtor_19993(this) }
}

pub const invalid_size: usize = usize::MAX;

impl<T: Copy> vec<T> {
    #[inline]
    pub unsafe fn wasm_new_usize_7971f(size: usize) -> Self {
        Self::new_usize_T(
            size,
            if size != 0 {
                rt::operator_new_nothrow(rt::array_size::<T>(size, 0)) as *mut T
            } else {
                std::ptr::null_mut::<T>()
            },
        )
    }

    #[inline]
    pub unsafe fn new_usize_T(size: usize, data: *mut T) -> Self {
        Self { size_: size, data_: __Cr_unique_ptr_80a71::<[T; 0], *mut T>::new_445(data) }
    }

    #[inline]
    pub unsafe fn new(that: *mut Self) -> Self {
        let this = Self::new_usize_T(
            (*that).size_,
            __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_release_abd2b(&raw mut (*that).data_),
        );
        (*that).size_ = invalid_size;
        this
    }

    #[inline]
    pub unsafe fn wasm_dtor_2bfef(this: *mut Self) {
        __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_dtor_1d923(&raw mut (*this).data_);
    }

    #[inline]
    pub unsafe fn wasm_dtor_19993(this: *mut Self)
    where
        T: rt::Destroy,
    {
        __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_dtor_67e15(&raw mut (*this).data_);
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).size_ != invalid_size }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }

    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut T {
        (*this).size_ = invalid_size;
        __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_release_abd2b(&raw mut (*this).data_)
    }

    #[inline]
    pub unsafe fn wasm_op_index_usize_9cb95(this: *mut Self, i: usize) -> *mut T {
        __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_op_index_usize_const_7c687(&raw const (*this).data_, i)
    }

    #[inline]
    pub unsafe fn wasm_op_index_usize_const_57e7d(this: *const Self, i: usize) -> *const T {
        (*this).data_.__Cr_op_index_usize_const_49957(i)
    }

    #[inline]
    pub unsafe fn wasm_op_index_usize_const_964e9(this: *const Self, i: usize) -> *const T {
        __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_op_index_usize_const_7c687(&raw const (*this).data_, i)
    }

    #[inline]
    pub unsafe fn wasm_make_uninitialized_usize_5e58d(ret: *mut Self, size: usize) {
        *ret = Self::wasm_new_usize_7971f(size);
    }

    #[inline]
    pub unsafe fn make_usize_T(ret: *mut Self, size: usize, init: *mut T)
    where
        vec<T>: rt::Destroy,
    {
        *ret = Self::wasm_new_usize_7971f(size);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            for i in 0..size {
                *(*ret).data_.__Cr_op_index_usize_const_49957(i) = *init.add(i);
            }
        }
        core::mem::forget(_v);
    }

    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut T) { *ret = Self::new_usize_T(size, data); }
}

impl<T: Copy> vec<__Cr_unique_ptr_3dab3<T, destroyer>> {
    #[inline]
    pub unsafe fn wasm_new_usize_cf65f(size: usize) -> Self {
        Self::new_usize_T(
            size,
            if size != 0 {
                let p_1 = rt::start_array::<__Cr_unique_ptr_3dab3<T, destroyer>, _>(
                    rt::operator_new_nothrow(rt::array_size::<__Cr_unique_ptr_3dab3<T, destroyer>>(
                        size,
                        rt::array_cookie::<__Cr_unique_ptr_3dab3<T, destroyer>>(),
                    )),
                    size,
                );
                if !p_1.is_null() {
                    rt::construct_array(p_1, size, |e_2| *e_2 = __Cr_unique_ptr_3dab3::<T, destroyer>::new_157());
                }
                p_1
            } else {
                std::ptr::null_mut::<__Cr_unique_ptr_3dab3<T, destroyer>>()
            },
        )
    }

    #[inline]
    pub unsafe fn reset_T(this: *mut Self, that: *mut Self)
    where
        __Cr_unique_ptr_3dab3<T, destroyer>: rt::Destroy,
    {
        (*this).size_ = (*that).size_;
        __Cr_unique_ptr_80a71::<[__Cr_unique_ptr_3dab3<T, destroyer>; 0], *mut __Cr_unique_ptr_3dab3<T, destroyer>>::__Cr_reset_T_558_e4c9d(&raw mut (*this).data_, __Cr_unique_ptr_80a71::<[__Cr_unique_ptr_3dab3<T, destroyer>; 0], *mut __Cr_unique_ptr_3dab3<T, destroyer>>::__Cr_release_abd2b(&raw mut (*that).data_));
        (*that).size_ = invalid_size;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, that: *mut Self) -> *mut Self
    where
        __Cr_unique_ptr_3dab3<T, destroyer>: rt::Destroy,
    {
        Self::reset_T(this, that);
        this
    }

    #[inline]
    pub unsafe fn wasm_make_uninitialized_usize_07c61(ret: *mut Self, size: usize) {
        *ret = Self::wasm_new_usize_cf65f(size);
    }

    /// TODO(mvsc): MVSC requires this special case:
    #[inline]
    pub unsafe fn wasm_make_096d5(ret: *mut Self) { *ret = Self::wasm_new_usize_cf65f(0); }
}

impl vec<Val> {
    #[inline]
    pub unsafe fn wasm_new_usize_570d7(size: usize) -> Self {
        Self::new_usize_T(
            size,
            if size != 0 {
                let p_1 = rt::start_array::<Val, _>(
                    rt::operator_new_nothrow(rt::array_size::<Val>(size, rt::array_cookie::<Val>())),
                    size,
                );
                if !p_1.is_null() {
                    rt::construct_array(p_1, size, |e_2| *e_2 = Val::new());
                }
                p_1
            } else {
                std::ptr::null_mut::<Val>()
            },
        )
    }

    #[inline]
    pub unsafe fn wasm_make_uninitialized_usize_b94ff(ret: *mut Self, size: usize) {
        *ret = Self::wasm_new_usize_570d7(size);
    }

    #[inline]
    pub unsafe fn make_usize_Val_ptr(ret: *mut Self, size: usize, init: *mut Val) {
        *ret = Self::wasm_new_usize_570d7(size);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            for i in 0..size {
                let a_1 = init.add(i);
                Val::op_assign(unique_ptr_Val_array::__Cr_op_index_usize_const_7c687(&raw const (*ret).data_, i), a_1);
            }
        }
        core::mem::forget(_v);
    }

    #[inline]
    pub unsafe fn wasm_make_48fcd(ret: *mut Self) { *ret = Self::wasm_new_usize_570d7(0); }

    #[inline]
    pub unsafe fn make_Val_Val_Val_Val_78f0(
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
        *(data as *mut Val) = Val::new_Val_ref(args);
        *(data as *mut Val).add(1) = Val::new_Val_ref(args_2);
        *(data as *mut Val).add(2) = Val::new_Val_ref(args_3);
        *(data as *mut Val).add(3) = Val::new_Val_ref(args_4);
        *(data as *mut Val).add(4) = Val::new_Val_ref(args_5);
        *(data as *mut Val).add(5) = Val::new_Val_ref(args_6);
        *(data as *mut Val).add(6) = Val::new_Val_ref(args_7);
        *(data as *mut Val).add(7) = Val::new_Val_ref(args_8);
        *(data as *mut Val).add(8) = Val::new_Val_ref(args_9);
        *(data as *mut Val).add(9) = Val::new_Val_ref(args_10);
        *(data as *mut Val).add(10) = Val::new_Val_ref(args_11);
        *(data as *mut Val).add(11) = Val::new_Val_ref(args_12);
        *(data as *mut Val).add(12) = Val::new_Val_ref(args_13);
        *(data as *mut Val).add(13) = Val::new_Val_ref(args_14);
        let _data = rt::guard(data);
        Self::make_usize_Val_ptr(ret, 14, data as *mut Val);
    }

    #[inline]
    pub unsafe fn make_Val_Val_Val_Val_Val(
        ret: *mut Self,
        args: *mut Val,
        args_2: *mut Val,
        args_3: *mut Val,
        args_4: *mut Val,
        args_5: *mut Val,
    ) {
        let mut data: [Val; 5] = [
            Val::new_Val_ref(args),
            Val::new_Val_ref(args_2),
            Val::new_Val_ref(args_3),
            Val::new_Val_ref(args_4),
            Val::new_Val_ref(args_5),
        ];
        let _data = rt::guard(&raw mut data);
        Self::make_usize_Val_ptr(ret, 5, &raw mut data as *mut Val);
    }

    #[inline]
    pub unsafe fn make_Val_Val_Val_Val(
        ret: *mut Self,
        args: *mut Val,
        args_2: *mut Val,
        args_3: *mut Val,
        args_4: *mut Val,
    ) {
        let mut data: [Val; 4] =
            [Val::new_Val_ref(args), Val::new_Val_ref(args_2), Val::new_Val_ref(args_3), Val::new_Val_ref(args_4)];
        let _data = rt::guard(&raw mut data);
        Self::make_usize_Val_ptr(ret, 4, &raw mut data as *mut Val);
    }

    #[inline]
    pub unsafe fn make_Val_Val(ret: *mut Self, args: *mut Val, args_2: *mut Val) {
        let mut data: [Val; 2] = [Val::new_Val_ref(args), Val::new_Val_ref(args_2)];
        let _data = rt::guard(&raw mut data);
        Self::make_usize_Val_ptr(ret, 2, &raw mut data as *mut Val);
    }

    #[inline]
    pub unsafe fn make_Val(ret: *mut Self, args: *mut Val) {
        let mut data: [Val; 1] = [Val::new_Val_ref(args)];
        let _data = rt::guard(&raw mut data);
        Self::make_usize_Val_ptr(ret, 1, &raw mut data as *mut Val);
    }
}

impl vec<i8> {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const i8 { (*this).data_.get() }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut i8 { (*this).data_.get() }

    #[inline]
    pub unsafe fn reset_Name_ref(this: *mut Self, that: *mut Self) {
        (*this).size_ = (*that).size_;
        unique_ptr_i8_array::__Cr_reset_T_558_78df3(
            &raw mut (*this).data_,
            unique_ptr_i8_array::__Cr_release_abd2b(&raw mut (*that).data_),
        );
        (*that).size_ = invalid_size;
    }

    #[inline]
    pub unsafe fn op_assign_Name_ref(this: *mut Self, that: *mut Self) -> *mut Self {
        Self::reset_Name_ref(this, that);
        this
    }

    #[inline]
    pub unsafe fn copy(ret: *mut Self, this: *const Self) {
        *ret = Self::wasm_new_usize_7971f((*this).size_);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            let mut i: usize = 0;
            while i < (*this).size_ {
                *(*ret).data_.__Cr_op_index_usize_const_49957(i) = *(*this).data_.__Cr_op_index_usize_const_49957(i);
                i += 1;
            }
        }
        core::mem::forget(_v);
    }

    #[inline]
    pub unsafe fn make_string(ret: *mut Self, s: *mut basic_string<i8>) {
        *ret = Self::wasm_new_usize_7971f(<basic_string<i8>>::__Cr_length_const_f9999(s));
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            strncpy(
                Self::get(ret),
                <basic_string<i8>>::__Cr_data_2ff9e(s),
                <basic_string<i8>>::__Cr_length_const_f9999(s),
            );
        }
        core::mem::forget(_v);
    }

    #[inline]
    pub unsafe fn wasm_make_3f50f(ret: *mut Self) { *ret = Self::wasm_new_usize_7971f(0); }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        (*this).size_ = invalid_size;
        unique_ptr_1c29::__Cr_reset_mutrtcvoid_4b5bb(&raw mut (*this).data_, std::ptr::null_mut::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn invalid(ret: *mut Self) {
        *ret = Self::new_usize_T(invalid_size, std::ptr::null_mut::<__Cr_unique_ptr_3dab3<Extern, destroyer>>());
    }
}

impl vec<*mut Extern> {
    #[inline]
    pub unsafe fn wasm_op_index_usize_4846b(this: *mut Self, i: usize) -> *mut *mut Extern {
        (*this).data_.__Cr_op_index_usize_const_49957(i)
    }

    #[inline]
    pub unsafe fn make_Func_ptr(ret: *mut Self, args: *mut Func) {
        let mut data: [*mut Extern; 1] = [args as *mut Extern];
        Self::make_usize_T(ret, 1, &raw mut data as *mut *mut Extern);
    }

    #[inline]
    pub unsafe fn make_Global_ptr_0389(
        ret: *mut Self,
        args: *mut Global,
        args_2: *mut Global,
        args_3: *mut Global,
        args_4: *mut Global,
    ) {
        let mut data: [*mut Extern; 4] =
            [args as *mut Extern, args_2 as *mut Extern, args_3 as *mut Extern, args_4 as *mut Extern];
        Self::make_usize_T(ret, 4, &raw mut data as *mut *mut Extern);
    }
}

impl vec_unique_ptr_ValType_destroyer {
    /// TODO: This can't be used for e.g. vec<Val>
    #[inline]
    pub unsafe fn deep_copy(ret: *mut Self, this: *const Self) {
        *ret = Self::wasm_new_usize_cf65f((*this).size_);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            let mut i: usize = 0;
            while i < (*this).size_ {
                {
                    rt::temp!(t_2, __Cr_unique_ptr_3dab3<ValType, destroyer>);
                    *t_2.p() = ValType::copy(
                        (*unique_ptr_8a25::__Cr_op_index_usize_const_7c687(&raw const (*this).data_, i)).op_arrow(),
                    );
                    let a_1 = t_2.live();
                    __Cr_unique_ptr_3dab3::<ValType, destroyer>::op_assign_unique_ptr_ValType_destroyer_ref(
                        unique_ptr_8a25::__Cr_op_index_usize_const_7c687(&raw const (*ret).data_, i),
                        a_1,
                    );
                }
                i += 1;
            }
        }
        core::mem::forget(_v);
    }

    #[inline]
    pub unsafe fn make_usize_unique_ptr_ValType_destroyer_ptr(
        ret: *mut Self,
        size: usize,
        init: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
    ) {
        *ret = Self::wasm_new_usize_cf65f(size);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            for i in 0..size {
                let a_1 = init.add(i);
                __Cr_unique_ptr_3dab3::<ValType, destroyer>::op_assign_unique_ptr_ValType_destroyer_ref(
                    unique_ptr_8a25::__Cr_op_index_usize_const_7c687(&raw const (*ret).data_, i),
                    a_1,
                );
            }
        }
        core::mem::forget(_v);
    }

    #[inline]
    pub unsafe fn make_df98(
        ret: *mut Self,
        args: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_2: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_3: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_4: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_5: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_6: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_7: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_8: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_9: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_10: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_11: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_12: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_13: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_14: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
    ) {
        let mut data: [__Cr_unique_ptr_3dab3<ValType, destroyer>; 14] = [
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_2),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_3),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_4),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_5),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_6),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_7),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_8),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_9),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_10),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_11),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_12),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_13),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_14),
        ];
        let _data = rt::guard(&raw mut data);
        Self::make_usize_unique_ptr_ValType_destroyer_ptr(
            ret,
            14,
            &raw mut data as *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        );
    }

    #[inline]
    pub unsafe fn make_2be5(
        ret: *mut Self,
        args: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_2: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_3: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_4: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_5: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
    ) {
        let mut data: [__Cr_unique_ptr_3dab3<ValType, destroyer>; 5] = [
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_2),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_3),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_4),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_5),
        ];
        let _data = rt::guard(&raw mut data);
        Self::make_usize_unique_ptr_ValType_destroyer_ptr(
            ret,
            5,
            &raw mut data as *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        );
    }

    #[inline]
    pub unsafe fn make_7649(
        ret: *mut Self,
        args: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_2: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_3: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_4: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
    ) {
        let mut data: [__Cr_unique_ptr_3dab3<ValType, destroyer>; 4] = [
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_2),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_3),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_4),
        ];
        let _data = rt::guard(&raw mut data);
        Self::make_usize_unique_ptr_ValType_destroyer_ptr(
            ret,
            4,
            &raw mut data as *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        );
    }

    #[inline]
    pub unsafe fn make_d46a(
        ret: *mut Self,
        args: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        args_2: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
    ) {
        let mut data: [__Cr_unique_ptr_3dab3<ValType, destroyer>; 2] = [
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args),
            __Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args_2),
        ];
        let _data = rt::guard(&raw mut data);
        Self::make_usize_unique_ptr_ValType_destroyer_ptr(
            ret,
            2,
            &raw mut data as *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        );
    }

    #[inline]
    pub unsafe fn make_unique_ptr_ValType_destroyer(
        ret: *mut Self,
        args: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
    ) {
        let mut data: [__Cr_unique_ptr_3dab3<ValType, destroyer>; 1] =
            [__Cr_unique_ptr_3dab3::<ValType, destroyer>::new(args)];
        let _data = rt::guard(&raw mut data);
        Self::make_usize_unique_ptr_ValType_destroyer_ptr(
            ret,
            1,
            &raw mut data as *mut __Cr_unique_ptr_3dab3<ValType, destroyer>,
        );
    }
}

impl vec<*mut Extern> {
    #[inline]
    pub unsafe fn make_T<T: Copy>(ret: *mut Self, args: *mut T, args_2: *mut Func) {
        let mut data: [*mut Extern; 2] = [args as *mut Extern, args_2 as *mut Extern];
        Self::make_usize_T(ret, 2, &raw mut data as *mut *mut Extern);
    }
}

// Ownership

#[repr(C)]
#[derive(Clone, Copy)]
pub struct destroyer {
    pub _empty: u8,
}

impl destroyer {
    #[inline]
    pub unsafe fn call_Config(this: *mut Self, ptr: *mut Config) { Config::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Engine(this: *mut Self, ptr: *mut Engine) { Engine::destroy(ptr); }

    #[inline]
    pub unsafe fn call_ExportType(this: *mut Self, ptr: *mut ExportType) { ExportType::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Extern(this: *mut Self, ptr: *mut Extern) { Extern::destroy(ptr); }

    #[inline]
    pub unsafe fn call_ExternType(this: *mut Self, ptr: *mut ExternType) { ExternType::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Foreign(this: *mut Self, ptr: *mut Foreign) { Foreign::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Frame(this: *mut Self, ptr: *mut Frame) { Frame::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Func(this: *mut Self, ptr: *mut Func) { Func::destroy(ptr); }

    #[inline]
    pub unsafe fn call_FuncType(this: *mut Self, ptr: *mut FuncType) { FuncType::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Global(this: *mut Self, ptr: *mut Global) { Global::destroy(ptr); }

    #[inline]
    pub unsafe fn call_GlobalType(this: *mut Self, ptr: *mut GlobalType) { GlobalType::destroy(ptr); }

    #[inline]
    pub unsafe fn call_ImportType(this: *mut Self, ptr: *mut ImportType) { ImportType::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Instance(this: *mut Self, ptr: *mut Instance) { Instance::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Memory(this: *mut Self, ptr: *mut Memory) { Memory::destroy(ptr); }

    #[inline]
    pub unsafe fn call_MemoryType(this: *mut Self, ptr: *mut MemoryType) { MemoryType::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Module(this: *mut Self, ptr: *mut Module) { Module::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Ref(this: *mut Self, ptr: *mut Ref) { Ref::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Shared_Module(this: *mut Self, ptr: *mut Shared_Module) { Shared_Module::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Store(this: *mut Self, ptr: *mut Store) { Store::destroy(ptr); }

    #[inline]
    pub unsafe fn call_StoreImpl(this: *mut Self, ptr: *mut StoreImpl) { StoreImpl::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Table(this: *mut Self, ptr: *mut Table) { Table::destroy(ptr); }

    #[inline]
    pub unsafe fn call_TableType(this: *mut Self, ptr: *mut TableType) { TableType::destroy(ptr); }

    #[inline]
    pub unsafe fn call_Trap(this: *mut Self, ptr: *mut Trap) { Trap::destroy(ptr); }

    #[inline]
    pub unsafe fn call_ValType(this: *mut Self, ptr: *mut ValType) { ValType::destroy(ptr); }

    #[inline]
    pub unsafe fn call_wasm_config_t(this: *mut Self, ptr: *mut wasm_config_t) { Config::destroy(ptr as *mut Config); }

    #[inline]
    pub unsafe fn call_wasm_exporttype_t(this: *mut Self, ptr: *mut wasm_exporttype_t) {
        ExportType::destroy(ptr as *mut ExportType);
    }

    #[inline]
    pub unsafe fn call_wasm_extern_t(this: *mut Self, ptr: *mut wasm_extern_t) { Extern::destroy(ptr as *mut Extern); }

    #[inline]
    pub unsafe fn call_wasm_externtype_t(this: *mut Self, ptr: *mut wasm_externtype_t) {
        ExternType::destroy(ptr as *mut ExternType);
    }

    #[inline]
    pub unsafe fn call_wasm_frame_t(this: *mut Self, ptr: *mut wasm_frame_t) { Frame::destroy(ptr as *mut Frame); }

    #[inline]
    pub unsafe fn call_wasm_functype_t(this: *mut Self, ptr: *mut wasm_functype_t) {
        FuncType::destroy(ptr as *mut FuncType);
    }

    #[inline]
    pub unsafe fn call_wasm_globaltype_t(this: *mut Self, ptr: *mut wasm_globaltype_t) {
        GlobalType::destroy(ptr as *mut GlobalType);
    }

    #[inline]
    pub unsafe fn call_wasm_importtype_t(this: *mut Self, ptr: *mut wasm_importtype_t) {
        ImportType::destroy(ptr as *mut ImportType);
    }

    #[inline]
    pub unsafe fn call_wasm_memorytype_t(this: *mut Self, ptr: *mut wasm_memorytype_t) {
        MemoryType::destroy(ptr as *mut MemoryType);
    }

    #[inline]
    pub unsafe fn call_wasm_ref_t(this: *mut Self, ptr: *mut wasm_ref_t) { Ref::destroy(ptr as *mut Ref); }

    #[inline]
    pub unsafe fn call_wasm_tabletype_t(this: *mut Self, ptr: *mut wasm_tabletype_t) {
        TableType::destroy(ptr as *mut TableType);
    }

    #[inline]
    pub unsafe fn call_wasm_trap_t(this: *mut Self, ptr: *mut wasm_trap_t) { Trap::destroy(ptr as *mut Trap); }

    #[inline]
    pub unsafe fn call_wasm_valtype_t(this: *mut Self, ptr: *mut wasm_valtype_t) {
        ValType::destroy(ptr as *mut ValType);
    }
}

pub unsafe fn make_own<T: Copy>(ptr: *mut T) -> __Cr_unique_ptr_3dab3<T, destroyer> {
    __Cr_unique_ptr_3dab3::<T, destroyer>::new_165(ptr)
}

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

//
// Type Representations

// Type attributes

pub type Mutability = u8;
pub mod mutability {
    pub const CONST: u8 = 0;
    pub const VAR: u8 = 1;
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

pub type ValKind = u8;
pub mod val_kind {
    pub const I32: u8 = 0;
    pub const I64: u8 = 1;
    pub const F32: u8 = 2;
    pub const F64: u8 = 3;
    pub const EXTERNREF: u8 = 128;
    pub const FUNCREF: u8 = 129;
}

#[inline]
pub unsafe fn is_ref(k: ValKind) -> bool { k >= val_kind::EXTERNREF }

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

pub type ExternKind = u8;
pub mod extern_kind {
    pub const FUNC: u8 = 0;
    pub const GLOBAL: u8 = 1;
    pub const TABLE: u8 = 2;
    pub const MEMORY: u8 = 3;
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
    pub kind_: ValKind,
    pub impl_: Val_impl_,
}

impl rt::Destroy for Val {
    #[inline(always)]
    unsafe fn destroy(this: *mut Val) { Val::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Val_impl_ {
    pub i64_: isize,
}

impl Val_impl_ {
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
    pub unsafe fn new_ValKind(kind: ValKind, impl_: Val_impl_) -> Self { Self { kind_: kind, impl_ } }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { kind_: val_kind::EXTERNREF, impl_: rt::room!(Val_impl_) };
        *this.impl_.ref_() = std::ptr::null_mut::<Ref>();
        this
    }

    #[inline]
    pub unsafe fn new_i32(i: i32) -> Self {
        let mut this = Self { kind_: val_kind::I32, impl_: rt::room!(Val_impl_) };
        *this.impl_.i32_() = i;
        this
    }

    #[inline]
    pub unsafe fn new_isize(i: isize) -> Self {
        let mut this = Self { kind_: val_kind::I64, impl_: rt::room!(Val_impl_) };
        this.impl_.i64_ = i;
        this
    }

    #[inline]
    pub unsafe fn new_f32(z: f32) -> Self {
        let mut this = Self { kind_: val_kind::F32, impl_: rt::room!(Val_impl_) };
        *this.impl_.f32_() = z;
        this
    }

    #[inline]
    pub unsafe fn new_f64(z: f64) -> Self {
        let mut this = Self { kind_: val_kind::F64, impl_: rt::room!(Val_impl_) };
        *this.impl_.f64_() = z;
        this
    }

    #[inline]
    pub unsafe fn new_unique_ptr_Ref_destroyer_ref(r: *mut __Cr_unique_ptr_3dab3<Ref, destroyer>) -> Self {
        let mut this = Self { kind_: val_kind::EXTERNREF, impl_: rt::room!(Val_impl_) };
        *this.impl_.ref_() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::release(r);
        this
    }

    #[inline]
    pub unsafe fn new_Val_ref(that: *mut Self) -> Self {
        let this = Self { kind_: (*that).kind_, impl_: (*that).impl_ };
        if Self::is_ref(&raw const this) {
            *(*that).impl_.ref_() = std::ptr::null_mut::<Ref>();
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this); }

    #[inline]
    pub unsafe fn is_ref(this: *const Self) -> bool { is_ref((*this).kind_) }

    #[inline]
    pub unsafe fn i32_(ret: *mut Self, x: i32) { *ret = Self::new_i32(x); }

    #[inline]
    pub unsafe fn i64__isize(ret: *mut Self, x: isize) { *ret = Self::new_isize(x); }

    #[inline]
    pub unsafe fn f32_(ret: *mut Self, x: f32) { *ret = Self::new_f32(x); }

    #[inline]
    pub unsafe fn f64_(ret: *mut Self, x: f64) { *ret = Self::new_f64(x); }

    #[inline]
    pub unsafe fn ref__unique_ptr_Ref_destroyer_ref(ret: *mut Self, x: *mut __Cr_unique_ptr_3dab3<Ref, destroyer>) {
        *ret = Self::new_unique_ptr_Ref_destroyer_ref(x);
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if Self::is_ref(this) && !(*(*this).impl_.ref_()).is_null() {
            destroyer::call_Ref(&mut rt::zeroed!(destroyer), *(*this).impl_.ref_());
            *(*this).impl_.ref_() = std::ptr::null_mut::<Ref>();
        }
    }

    #[inline]
    pub unsafe fn reset_Val_ref(this: *mut Self, that: *mut Self) {
        Self::reset(this);
        (*this).kind_ = (*that).kind_;
        (*this).impl_ = (*that).impl_;
        if Self::is_ref(this) {
            *(*that).impl_.ref_() = std::ptr::null_mut::<Ref>();
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, that: *mut Self) -> *mut Self {
        Self::reset_Val_ref(this, that);
        this
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> ValKind { (*this).kind_ }

    #[inline]
    pub unsafe fn i32__const(this: *const Self) -> i32 { *(*this).impl_.i32_() }

    #[inline]
    pub unsafe fn i64_(this: *const Self) -> isize { (*this).impl_.i64_ }

    #[inline]
    pub unsafe fn f32__const(this: *const Self) -> f32 { *(*this).impl_.f32_() }

    #[inline]
    pub unsafe fn f64__const(this: *const Self) -> f64 { *(*this).impl_.f64_() }

    #[inline]
    pub unsafe fn ref_(this: *const Self) -> *mut Ref { *(*this).impl_.ref_() }

    #[inline]
    pub unsafe fn release_ref(this: *mut Self) -> __Cr_unique_ptr_3dab3<Ref, destroyer> {
        let ref_ = *(*this).impl_.ref_();
        *(*this).impl_.ref_() = std::ptr::null_mut::<Ref>();
        __Cr_unique_ptr_3dab3::<Ref, destroyer>::new_165(ref_)
    }

    #[inline]
    pub unsafe fn copy(ret: *mut Self, this: *const Self) {
        if Self::is_ref(this) && !(*(*this).impl_.ref_()).is_null() {
            // TODO(mvsc): MVSC cannot handle this:
            // impl impl = {.ref = impl_.ref->copy().release()};
            let mut impl_ = rt::room!(Val_impl_);
            *impl_.ref_() =
                __Cr_unique_ptr_3dab3::<Ref, destroyer>::release(&mut rt::scoped(Ref::copy(*(*this).impl_.ref_())).0);
            *ret = Self::new_ValKind((*this).kind_, impl_);
        } else {
            *ret = Self::new_ValKind((*this).kind_, (*this).impl_);
        }
    }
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
pub struct Shared_Module {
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
