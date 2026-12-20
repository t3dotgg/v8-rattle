// From third_party/wasm-api/wasm.h, third_party/wasm-api/wasm.hh

use crate::imports::strncpy;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::string::string;
use crate::src::wasm::c_api::{
    StoreImpl, wasm_config_t, wasm_exporttype_t, wasm_extern_t, wasm_externtype_t, wasm_frame_t, wasm_functype_t,
    wasm_globaltype_t, wasm_importtype_t, wasm_memorytype_t, wasm_ref_t, wasm_tabletype_t, wasm_trap_t, wasm_valtype_t,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    unique_ptr_1c29, unique_ptr_2de3, unique_ptr_4e3d, unique_ptr_4eb0, unique_ptr_5116, unique_ptr_7ed1,
    unique_ptr_8a25, unique_ptr_Engine_destroyer, unique_ptr_ExportType_destroyer, unique_ptr_ExternType_destroyer,
    unique_ptr_Extern_destroyer, unique_ptr_Extern_ptr_array, unique_ptr_Foreign_destroyer, unique_ptr_Frame_destroyer,
    unique_ptr_FuncType_destroyer, unique_ptr_Func_destroyer, unique_ptr_GlobalType_destroyer,
    unique_ptr_Global_destroyer, unique_ptr_ImportType_destroyer, unique_ptr_Instance_destroyer,
    unique_ptr_MemoryType_destroyer, unique_ptr_Memory_destroyer, unique_ptr_Module_destroyer,
    unique_ptr_Ref_destroyer, unique_ptr_Shared_Module_destroyer, unique_ptr_StoreImpl_destroyer,
    unique_ptr_Store_destroyer, unique_ptr_TableType_destroyer, unique_ptr_Table_destroyer, unique_ptr_Trap_destroyer,
    unique_ptr_ValType_destroyer, unique_ptr_Val_array, unique_ptr_bdaf, unique_ptr_ef9a,
    unique_ptr_unique_ptr_Frame_destroyer_array, unique_ptr_wasm_config_t_destroyer,
    unique_ptr_wasm_exporttype_t_destroyer, unique_ptr_wasm_extern_t_destroyer, unique_ptr_wasm_externtype_t_destroyer,
    unique_ptr_wasm_frame_t_destroyer, unique_ptr_wasm_functype_t_destroyer, unique_ptr_wasm_globaltype_t_destroyer,
    unique_ptr_wasm_importtype_t_destroyer, unique_ptr_wasm_memorytype_t_destroyer, unique_ptr_wasm_ref_t_destroyer,
    unique_ptr_wasm_tabletype_t_destroyer, unique_ptr_wasm_trap_t_destroyer, unique_ptr_wasm_valtype_t_destroyer,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_valtype_vec_t {
    pub size: usize,
    pub data: *mut *mut wasm_valtype_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_functype_vec_t {
    pub size: usize,
    pub data: *mut *mut wasm_functype_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_globaltype_vec_t {
    pub size: usize,
    pub data: *mut *mut wasm_globaltype_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_tabletype_vec_t {
    pub size: usize,
    pub data: *mut *mut wasm_tabletype_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_memorytype_vec_t {
    pub size: usize,
    pub data: *mut *mut wasm_memorytype_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_externtype_vec_t {
    pub size: usize,
    pub data: *mut *mut wasm_externtype_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_importtype_vec_t {
    pub size: usize,
    pub data: *mut *mut wasm_importtype_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_exporttype_vec_t {
    pub size: usize,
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
    pub unsafe fn i32_(&self) -> *mut i32 { &raw const *self as *mut i32 }

    #[inline(always)]
    pub unsafe fn f32_(&self) -> *mut f32 { &raw const *self as *mut f32 }

    #[inline(always)]
    pub unsafe fn f64_(&self) -> *mut f64 { &raw const *self as *mut f64 }

    #[inline(always)]
    pub unsafe fn ref_(&self) -> *mut *mut wasm_ref_t { &raw const *self as *mut *mut wasm_ref_t }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Name {
    pub size_: usize,
    pub data_: unique_ptr_i8_array,
}

impl rt::Destroy for Name {
    #[inline(always)]
    unsafe fn destroy(this: *mut Name) { Name::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec_unique_ptr_ExportType_destroyer {
    pub size_: usize,
    pub data_: unique_ptr_5116,
}

impl rt::Destroy for vec_unique_ptr_ExportType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_ExportType_destroyer) {
        vec_unique_ptr_ExportType_destroyer::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec_unique_ptr_Extern_destroyer {
    pub size_: usize,
    pub data_: unique_ptr_1c29,
}

impl rt::Destroy for vec_unique_ptr_Extern_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_Extern_destroyer) { vec_unique_ptr_Extern_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec_unique_ptr_ExternType_destroyer {
    pub size_: usize,
    pub data_: unique_ptr_ef9a,
}

impl rt::Destroy for vec_unique_ptr_ExternType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_ExternType_destroyer) {
        vec_unique_ptr_ExternType_destroyer::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec_unique_ptr_Frame_destroyer {
    pub size_: usize,
    pub data_: unique_ptr_unique_ptr_Frame_destroyer_array,
}

impl rt::Destroy for vec_unique_ptr_Frame_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_Frame_destroyer) { vec_unique_ptr_Frame_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec_unique_ptr_FuncType_destroyer {
    pub size_: usize,
    pub data_: unique_ptr_2de3,
}

impl rt::Destroy for vec_unique_ptr_FuncType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_FuncType_destroyer) { vec_unique_ptr_FuncType_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec_unique_ptr_GlobalType_destroyer {
    pub size_: usize,
    pub data_: unique_ptr_4eb0,
}

impl rt::Destroy for vec_unique_ptr_GlobalType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_GlobalType_destroyer) {
        vec_unique_ptr_GlobalType_destroyer::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec_unique_ptr_ImportType_destroyer {
    pub size_: usize,
    pub data_: unique_ptr_7ed1,
}

impl rt::Destroy for vec_unique_ptr_ImportType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_ImportType_destroyer) {
        vec_unique_ptr_ImportType_destroyer::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec_unique_ptr_MemoryType_destroyer {
    pub size_: usize,
    pub data_: unique_ptr_bdaf,
}

impl rt::Destroy for vec_unique_ptr_MemoryType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_MemoryType_destroyer) {
        vec_unique_ptr_MemoryType_destroyer::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec_unique_ptr_TableType_destroyer {
    pub size_: usize,
    pub data_: unique_ptr_4e3d,
}

impl rt::Destroy for vec_unique_ptr_TableType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_TableType_destroyer) { vec_unique_ptr_TableType_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec_unique_ptr_ValType_destroyer {
    pub size_: usize,
    pub data_: unique_ptr_8a25,
}

impl rt::Destroy for vec_unique_ptr_ValType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_unique_ptr_ValType_destroyer) { vec_unique_ptr_ValType_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec_Extern_ptr {
    pub size_: usize,
    pub data_: unique_ptr_Extern_ptr_array,
}

impl rt::Destroy for vec_Extern_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_Extern_ptr) { vec_Extern_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec_Val {
    pub size_: usize,
    pub data_: unique_ptr_Val_array,
}

impl rt::Destroy for vec_Val {
    #[inline(always)]
    unsafe fn destroy(this: *mut vec_Val) { vec_Val::dtor(this) }
}

impl Name {
    pub const invalid_size: usize = usize::MAX;
}

impl vec_unique_ptr_ExportType_destroyer {
    pub const invalid_size: usize = usize::MAX;
}

impl vec_unique_ptr_Extern_destroyer {
    pub const invalid_size: usize = usize::MAX;
}

impl vec_unique_ptr_ExternType_destroyer {
    pub const invalid_size: usize = usize::MAX;
}

impl vec_unique_ptr_Frame_destroyer {
    pub const invalid_size: usize = usize::MAX;
}

impl vec_unique_ptr_FuncType_destroyer {
    pub const invalid_size: usize = usize::MAX;
}

impl vec_unique_ptr_GlobalType_destroyer {
    pub const invalid_size: usize = usize::MAX;
}

impl vec_unique_ptr_ImportType_destroyer {
    pub const invalid_size: usize = usize::MAX;
}

impl vec_unique_ptr_MemoryType_destroyer {
    pub const invalid_size: usize = usize::MAX;
}

impl vec_unique_ptr_TableType_destroyer {
    pub const invalid_size: usize = usize::MAX;
}

impl vec_unique_ptr_ValType_destroyer {
    pub const invalid_size: usize = usize::MAX;
}

impl vec_Extern_ptr {
    pub const invalid_size: usize = usize::MAX;
}

impl vec_Val {
    pub const invalid_size: usize = usize::MAX;
}

impl Name {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::new_i8_ptr(
            size,
            if size != 0 {
                rt::operator_new_nothrow(rt::array_size::<i8>(size, 0)) as *mut i8
            } else {
                std::ptr::null_mut::<i8>()
            },
        )
    }
}

impl vec_unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::new_unique_ptr_ExportType_destroyer_ptr(
            size,
            if size != 0 {
                let p_1 = rt::start_array::<unique_ptr_ExportType_destroyer, _>(
                    rt::operator_new_nothrow(rt::array_size::<unique_ptr_ExportType_destroyer>(
                        size,
                        rt::array_cookie::<unique_ptr_ExportType_destroyer>(),
                    )),
                    size,
                );
                if !p_1.is_null() {
                    rt::construct_array(p_1, size, |e_2| *e_2 = unique_ptr_ExportType_destroyer::new_destroyer_0());
                }
                p_1
            } else {
                std::ptr::null_mut::<unique_ptr_ExportType_destroyer>()
            },
        )
    }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::new_unique_ptr_Extern_destroyer_ptr(
            size,
            if size != 0 {
                let p_1 = rt::start_array::<unique_ptr_Extern_destroyer, _>(
                    rt::operator_new_nothrow(rt::array_size::<unique_ptr_Extern_destroyer>(
                        size,
                        rt::array_cookie::<unique_ptr_Extern_destroyer>(),
                    )),
                    size,
                );
                if !p_1.is_null() {
                    rt::construct_array(p_1, size, |e_2| *e_2 = unique_ptr_Extern_destroyer::new_destroyer_0());
                }
                p_1
            } else {
                std::ptr::null_mut::<unique_ptr_Extern_destroyer>()
            },
        )
    }
}

impl vec_unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::new_unique_ptr_ExternType_destroyer_ptr(
            size,
            if size != 0 {
                let p_1 = rt::start_array::<unique_ptr_ExternType_destroyer, _>(
                    rt::operator_new_nothrow(rt::array_size::<unique_ptr_ExternType_destroyer>(
                        size,
                        rt::array_cookie::<unique_ptr_ExternType_destroyer>(),
                    )),
                    size,
                );
                if !p_1.is_null() {
                    rt::construct_array(p_1, size, |e_2| *e_2 = unique_ptr_ExternType_destroyer::new_destroyer_0());
                }
                p_1
            } else {
                std::ptr::null_mut::<unique_ptr_ExternType_destroyer>()
            },
        )
    }
}

impl vec_unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::new_unique_ptr_Frame_destroyer_ptr(
            size,
            if size != 0 {
                let p_1 = rt::start_array::<unique_ptr_Frame_destroyer, _>(
                    rt::operator_new_nothrow(rt::array_size::<unique_ptr_Frame_destroyer>(
                        size,
                        rt::array_cookie::<unique_ptr_Frame_destroyer>(),
                    )),
                    size,
                );
                if !p_1.is_null() {
                    rt::construct_array(p_1, size, |e_2| *e_2 = unique_ptr_Frame_destroyer::new_destroyer_0());
                }
                p_1
            } else {
                std::ptr::null_mut::<unique_ptr_Frame_destroyer>()
            },
        )
    }
}

impl vec_unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::new_unique_ptr_FuncType_destroyer_ptr(
            size,
            if size != 0 {
                let p_1 = rt::start_array::<unique_ptr_FuncType_destroyer, _>(
                    rt::operator_new_nothrow(rt::array_size::<unique_ptr_FuncType_destroyer>(
                        size,
                        rt::array_cookie::<unique_ptr_FuncType_destroyer>(),
                    )),
                    size,
                );
                if !p_1.is_null() {
                    rt::construct_array(p_1, size, |e_2| *e_2 = unique_ptr_FuncType_destroyer::new_destroyer_0());
                }
                p_1
            } else {
                std::ptr::null_mut::<unique_ptr_FuncType_destroyer>()
            },
        )
    }
}

impl vec_unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::new_unique_ptr_GlobalType_destroyer_ptr(
            size,
            if size != 0 {
                let p_1 = rt::start_array::<unique_ptr_GlobalType_destroyer, _>(
                    rt::operator_new_nothrow(rt::array_size::<unique_ptr_GlobalType_destroyer>(
                        size,
                        rt::array_cookie::<unique_ptr_GlobalType_destroyer>(),
                    )),
                    size,
                );
                if !p_1.is_null() {
                    rt::construct_array(p_1, size, |e_2| *e_2 = unique_ptr_GlobalType_destroyer::new_destroyer_0());
                }
                p_1
            } else {
                std::ptr::null_mut::<unique_ptr_GlobalType_destroyer>()
            },
        )
    }
}

impl vec_unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::new_unique_ptr_ImportType_destroyer_ptr(
            size,
            if size != 0 {
                let p_1 = rt::start_array::<unique_ptr_ImportType_destroyer, _>(
                    rt::operator_new_nothrow(rt::array_size::<unique_ptr_ImportType_destroyer>(
                        size,
                        rt::array_cookie::<unique_ptr_ImportType_destroyer>(),
                    )),
                    size,
                );
                if !p_1.is_null() {
                    rt::construct_array(p_1, size, |e_2| *e_2 = unique_ptr_ImportType_destroyer::new_destroyer_0());
                }
                p_1
            } else {
                std::ptr::null_mut::<unique_ptr_ImportType_destroyer>()
            },
        )
    }
}

impl vec_unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::new_unique_ptr_MemoryType_destroyer_ptr(
            size,
            if size != 0 {
                let p_1 = rt::start_array::<unique_ptr_MemoryType_destroyer, _>(
                    rt::operator_new_nothrow(rt::array_size::<unique_ptr_MemoryType_destroyer>(
                        size,
                        rt::array_cookie::<unique_ptr_MemoryType_destroyer>(),
                    )),
                    size,
                );
                if !p_1.is_null() {
                    rt::construct_array(p_1, size, |e_2| *e_2 = unique_ptr_MemoryType_destroyer::new_destroyer_0());
                }
                p_1
            } else {
                std::ptr::null_mut::<unique_ptr_MemoryType_destroyer>()
            },
        )
    }
}

impl vec_unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::new_unique_ptr_TableType_destroyer_ptr(
            size,
            if size != 0 {
                let p_1 = rt::start_array::<unique_ptr_TableType_destroyer, _>(
                    rt::operator_new_nothrow(rt::array_size::<unique_ptr_TableType_destroyer>(
                        size,
                        rt::array_cookie::<unique_ptr_TableType_destroyer>(),
                    )),
                    size,
                );
                if !p_1.is_null() {
                    rt::construct_array(p_1, size, |e_2| *e_2 = unique_ptr_TableType_destroyer::new_destroyer_0());
                }
                p_1
            } else {
                std::ptr::null_mut::<unique_ptr_TableType_destroyer>()
            },
        )
    }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::new_unique_ptr_ValType_destroyer_ptr(
            size,
            if size != 0 {
                let p_1 = rt::start_array::<unique_ptr_ValType_destroyer, _>(
                    rt::operator_new_nothrow(rt::array_size::<unique_ptr_ValType_destroyer>(
                        size,
                        rt::array_cookie::<unique_ptr_ValType_destroyer>(),
                    )),
                    size,
                );
                if !p_1.is_null() {
                    rt::construct_array(p_1, size, |e_2| *e_2 = unique_ptr_ValType_destroyer::new_destroyer_0());
                }
                p_1
            } else {
                std::ptr::null_mut::<unique_ptr_ValType_destroyer>()
            },
        )
    }
}

impl vec_Extern_ptr {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::new_Extern_ptr_ptr(
            size,
            if size != 0 {
                rt::operator_new_nothrow(rt::array_size::<*mut Extern>(size, 0)) as *mut *mut Extern
            } else {
                std::ptr::null_mut::<*mut Extern>()
            },
        )
    }
}

impl vec_Val {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::new_Val_ptr(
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
}

impl Name {
    #[inline]
    pub unsafe fn new_i8_ptr(size: usize, data: *mut i8) -> Self {
        Self { size_: size, data_: unique_ptr_i8_array::new_i8_ptr_496f(data) }
    }
}

impl vec_unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn new_unique_ptr_ExportType_destroyer_ptr(
        size: usize,
        data: *mut unique_ptr_ExportType_destroyer,
    ) -> Self {
        Self { size_: size, data_: unique_ptr_5116::new_5497(data) }
    }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn new_unique_ptr_Extern_destroyer_ptr(size: usize, data: *mut unique_ptr_Extern_destroyer) -> Self {
        Self { size_: size, data_: unique_ptr_1c29::new_66ca(data) }
    }
}

impl vec_unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn new_unique_ptr_ExternType_destroyer_ptr(
        size: usize,
        data: *mut unique_ptr_ExternType_destroyer,
    ) -> Self {
        Self { size_: size, data_: unique_ptr_ef9a::new_4c92(data) }
    }
}

impl vec_unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn new_unique_ptr_Frame_destroyer_ptr(size: usize, data: *mut unique_ptr_Frame_destroyer) -> Self {
        Self { size_: size, data_: unique_ptr_unique_ptr_Frame_destroyer_array::new_04eb(data) }
    }
}

impl vec_unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn new_unique_ptr_FuncType_destroyer_ptr(size: usize, data: *mut unique_ptr_FuncType_destroyer) -> Self {
        Self { size_: size, data_: unique_ptr_2de3::new_9bac(data) }
    }
}

impl vec_unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn new_unique_ptr_GlobalType_destroyer_ptr(
        size: usize,
        data: *mut unique_ptr_GlobalType_destroyer,
    ) -> Self {
        Self { size_: size, data_: unique_ptr_4eb0::new_8269(data) }
    }
}

impl vec_unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn new_unique_ptr_ImportType_destroyer_ptr(
        size: usize,
        data: *mut unique_ptr_ImportType_destroyer,
    ) -> Self {
        Self { size_: size, data_: unique_ptr_7ed1::new_5142(data) }
    }
}

impl vec_unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn new_unique_ptr_MemoryType_destroyer_ptr(
        size: usize,
        data: *mut unique_ptr_MemoryType_destroyer,
    ) -> Self {
        Self { size_: size, data_: unique_ptr_bdaf::new_93a1(data) }
    }
}

impl vec_unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn new_unique_ptr_TableType_destroyer_ptr(
        size: usize,
        data: *mut unique_ptr_TableType_destroyer,
    ) -> Self {
        Self { size_: size, data_: unique_ptr_4e3d::new_c395(data) }
    }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn new_unique_ptr_ValType_destroyer_ptr(size: usize, data: *mut unique_ptr_ValType_destroyer) -> Self {
        Self { size_: size, data_: unique_ptr_8a25::new_96de(data) }
    }
}

impl vec_Extern_ptr {
    #[inline]
    pub unsafe fn new_Extern_ptr_ptr(size: usize, data: *mut *mut Extern) -> Self {
        Self { size_: size, data_: unique_ptr_Extern_ptr_array::new_Extern_ptr_ptr_16a2(data) }
    }
}

impl vec_Val {
    #[inline]
    pub unsafe fn new_Val_ptr(size: usize, data: *mut Val) -> Self {
        Self { size_: size, data_: unique_ptr_Val_array::new_Val_ptr_20f0(data) }
    }
}

impl Name {
    #[inline]
    pub unsafe fn new_Name_ref(that: *mut Self) -> Self {
        let this = Self::new_i8_ptr((*that).size_, unique_ptr_i8_array::release(&raw mut (*that).data_));
        (*that).size_ = Self::invalid_size;
        this
    }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn new_vec_unique_ptr_Extern_destroyer_ref(that: *mut Self) -> Self {
        let this =
            Self::new_unique_ptr_Extern_destroyer_ptr((*that).size_, unique_ptr_1c29::release(&raw mut (*that).data_));
        (*that).size_ = Self::invalid_size;
        this
    }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn new_vec_unique_ptr_ValType_destroyer_ref(that: *mut Self) -> Self {
        let this =
            Self::new_unique_ptr_ValType_destroyer_ptr((*that).size_, unique_ptr_8a25::release(&raw mut (*that).data_));
        (*that).size_ = Self::invalid_size;
        this
    }
}

impl Name {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_i8_array::dtor(&raw mut (*this).data_); }
}

impl vec_unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_5116::dtor(&raw mut (*this).data_); }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_1c29::dtor(&raw mut (*this).data_); }
}

impl vec_unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ef9a::dtor(&raw mut (*this).data_); }
}

impl vec_unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_unique_ptr_Frame_destroyer_array::dtor(&raw mut (*this).data_); }
}

impl vec_unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_2de3::dtor(&raw mut (*this).data_); }
}

impl vec_unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_4eb0::dtor(&raw mut (*this).data_); }
}

impl vec_unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_7ed1::dtor(&raw mut (*this).data_); }
}

impl vec_unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_bdaf::dtor(&raw mut (*this).data_); }
}

impl vec_unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_4e3d::dtor(&raw mut (*this).data_); }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_8a25::dtor(&raw mut (*this).data_); }
}

impl vec_Extern_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Extern_ptr_array::dtor(&raw mut (*this).data_); }
}

impl vec_Val {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Val_array::dtor(&raw mut (*this).data_); }
}

impl Name {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).size_ != Self::invalid_size }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).size_ != Self::invalid_size }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).size_ != Self::invalid_size }
}

impl vec_Extern_ptr {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).size_ != Self::invalid_size }
}

impl vec_Val {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).size_ != Self::invalid_size }
}

impl Name {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl vec_unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl vec_unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl vec_unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl vec_unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl vec_unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl vec_unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl vec_unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl vec_unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl vec_Extern_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl vec_Val {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl Name {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const i8 { (*this).data_.get() }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut i8 { (*this).data_.get() }

    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut i8 {
        (*this).size_ = Self::invalid_size;
        unique_ptr_i8_array::release(&raw mut (*this).data_)
    }
}

impl vec_unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_ExportType_destroyer {
        (*this).size_ = Self::invalid_size;
        unique_ptr_5116::release(&raw mut (*this).data_)
    }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_Extern_destroyer {
        (*this).size_ = Self::invalid_size;
        unique_ptr_1c29::release(&raw mut (*this).data_)
    }
}

impl vec_unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_ExternType_destroyer {
        (*this).size_ = Self::invalid_size;
        unique_ptr_ef9a::release(&raw mut (*this).data_)
    }
}

impl vec_unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_Frame_destroyer {
        (*this).size_ = Self::invalid_size;
        unique_ptr_unique_ptr_Frame_destroyer_array::release(&raw mut (*this).data_)
    }
}

impl vec_unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_FuncType_destroyer {
        (*this).size_ = Self::invalid_size;
        unique_ptr_2de3::release(&raw mut (*this).data_)
    }
}

impl vec_unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_GlobalType_destroyer {
        (*this).size_ = Self::invalid_size;
        unique_ptr_4eb0::release(&raw mut (*this).data_)
    }
}

impl vec_unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_ImportType_destroyer {
        (*this).size_ = Self::invalid_size;
        unique_ptr_7ed1::release(&raw mut (*this).data_)
    }
}

impl vec_unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_MemoryType_destroyer {
        (*this).size_ = Self::invalid_size;
        unique_ptr_bdaf::release(&raw mut (*this).data_)
    }
}

impl vec_unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_TableType_destroyer {
        (*this).size_ = Self::invalid_size;
        unique_ptr_4e3d::release(&raw mut (*this).data_)
    }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_ValType_destroyer {
        (*this).size_ = Self::invalid_size;
        unique_ptr_8a25::release(&raw mut (*this).data_)
    }
}

impl vec_Val {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Val {
        (*this).size_ = Self::invalid_size;
        unique_ptr_Val_array::release(&raw mut (*this).data_)
    }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        (*this).size_ = Self::invalid_size;
        unique_ptr_1c29::reset(&raw mut (*this).data_, std::ptr::null_mut::<rt::c_void>());
    }
}

impl Name {
    #[inline]
    pub unsafe fn reset(this: *mut Self, that: *mut Self) {
        (*this).size_ = (*that).size_;
        unique_ptr_i8_array::reset_i8_ptr_0(
            &raw mut (*this).data_,
            unique_ptr_i8_array::release(&raw mut (*that).data_),
        );
        (*that).size_ = Self::invalid_size;
    }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn reset_vec_unique_ptr_Extern_destroyer_ref(this: *mut Self, that: *mut Self) {
        (*this).size_ = (*that).size_;
        unique_ptr_1c29::reset_3a53(&raw mut (*this).data_, unique_ptr_1c29::release(&raw mut (*that).data_));
        (*that).size_ = Self::invalid_size;
    }
}

impl vec_unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, that: *mut Self) {
        (*this).size_ = (*that).size_;
        unique_ptr_unique_ptr_Frame_destroyer_array::reset_unique_ptr_Frame_destroyer_ptr_0(
            &raw mut (*this).data_,
            unique_ptr_unique_ptr_Frame_destroyer_array::release(&raw mut (*that).data_),
        );
        (*that).size_ = Self::invalid_size;
    }
}

impl Name {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, that: *mut Self) -> *mut Self {
        Self::reset(this, that);
        this
    }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, that: *mut Self) -> *mut Self {
        Self::reset_vec_unique_ptr_Extern_destroyer_ref(this, that);
        this
    }
}

impl vec_unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, that: *mut Self) -> *mut Self {
        Self::reset(this, that);
        this
    }
}

impl vec_unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut unique_ptr_ExportType_destroyer {
        unique_ptr_5116::op_index(&raw const (*this).data_, i)
    }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut unique_ptr_Extern_destroyer {
        unique_ptr_1c29::op_index(&raw const (*this).data_, i)
    }
}

impl vec_unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut unique_ptr_ExternType_destroyer {
        unique_ptr_ef9a::op_index(&raw const (*this).data_, i)
    }
}

impl vec_unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut unique_ptr_Frame_destroyer {
        unique_ptr_unique_ptr_Frame_destroyer_array::op_index(&raw const (*this).data_, i)
    }
}

impl vec_unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut unique_ptr_FuncType_destroyer {
        unique_ptr_2de3::op_index(&raw const (*this).data_, i)
    }
}

impl vec_unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut unique_ptr_GlobalType_destroyer {
        unique_ptr_4eb0::op_index(&raw const (*this).data_, i)
    }
}

impl vec_unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut unique_ptr_ImportType_destroyer {
        unique_ptr_7ed1::op_index(&raw const (*this).data_, i)
    }
}

impl vec_unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut unique_ptr_MemoryType_destroyer {
        unique_ptr_bdaf::op_index(&raw const (*this).data_, i)
    }
}

impl vec_unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut unique_ptr_TableType_destroyer {
        unique_ptr_4e3d::op_index(&raw const (*this).data_, i)
    }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut unique_ptr_ValType_destroyer {
        unique_ptr_8a25::op_index(&raw const (*this).data_, i)
    }
}

impl vec_Extern_ptr {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut *mut Extern { (*this).data_.op_index(i) }
}

impl vec_Val {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: usize) -> *mut Val {
        unique_ptr_Val_array::op_index(&raw const (*this).data_, i)
    }
}

impl Name {
    #[inline]
    pub unsafe fn op_index(this: *const Self, i: usize) -> *const i8 { (*this).data_.op_index(i) }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, i: usize) -> *const unique_ptr_Extern_destroyer {
        unique_ptr_1c29::op_index(&raw const (*this).data_, i)
    }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, i: usize) -> *const unique_ptr_ValType_destroyer {
        unique_ptr_8a25::op_index(&raw const (*this).data_, i)
    }
}

impl vec_Extern_ptr {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, i: usize) -> *const *mut Extern { (*this).data_.op_index(i) }
}

impl vec_Val {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, i: usize) -> *const Val {
        unique_ptr_Val_array::op_index(&raw const (*this).data_, i)
    }
}

impl Name {
    #[inline]
    pub unsafe fn copy(ret: *mut Self, this: *const Self) {
        *ret = Self::new((*this).size_);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            let mut i: usize = 0;
            while i < (*this).size_ {
                *(*ret).data_.op_index(i) = *(*this).data_.op_index(i);
                i = i.wrapping_add(1);
            }
        }
        _v.forget();
    }
}

impl vec_unique_ptr_ValType_destroyer {
    // TODO: This can't be used for e.g. vec<Val>
    #[inline]
    pub unsafe fn deep_copy(ret: *mut Self, this: *const Self) {
        *ret = Self::new((*this).size_);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            let mut i: usize = 0;
            while i < (*this).size_ {
                {
                    rt::temp!(t_2, unique_ptr_ValType_destroyer);
                    *t_2.p() = ValType::copy((*unique_ptr_8a25::op_index(&raw const (*this).data_, i)).op_arrow());
                    let a_1 = t_2.live();
                    unique_ptr_ValType_destroyer::op_assign(unique_ptr_8a25::op_index(&raw const (*ret).data_, i), a_1)
                };
                i = i.wrapping_add(1);
            }
        }
        _v.forget();
    }
}

impl Name {
    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize) { *ret = Self::new(size); }
}

impl vec_unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize) { *ret = Self::new(size); }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize) { *ret = Self::new(size); }
}

impl vec_unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize) { *ret = Self::new(size); }
}

impl vec_unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize) { *ret = Self::new(size); }
}

impl vec_unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize) { *ret = Self::new(size); }
}

impl vec_unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize) { *ret = Self::new(size); }
}

impl vec_unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize) { *ret = Self::new(size); }
}

impl vec_unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize) { *ret = Self::new(size); }
}

impl vec_unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize) { *ret = Self::new(size); }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize) { *ret = Self::new(size); }
}

impl vec_Extern_ptr {
    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize) { *ret = Self::new(size); }
}

impl vec_Val {
    #[inline]
    pub unsafe fn make_uninitialized(ret: *mut Self, size: usize) { *ret = Self::new(size); }
}

impl Name {
    #[inline]
    pub unsafe fn make_usize(ret: *mut Self, size: usize, init: *mut i8) {
        *ret = Self::new(size);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            for i in 0..size {
                *(*ret).data_.op_index(i) = *init.add(i);
            }
        }
        _v.forget();
    }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn make_usize(ret: *mut Self, size: usize, init: *mut unique_ptr_ValType_destroyer) {
        *ret = Self::new(size);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            for i in 0..size {
                let a_1 = init.add(i);
                unique_ptr_ValType_destroyer::op_assign(unique_ptr_8a25::op_index(&raw const (*ret).data_, i), a_1);
            }
        }
        _v.forget();
    }
}

impl vec_Extern_ptr {
    #[inline]
    pub unsafe fn make(ret: *mut Self, size: usize, init: *mut *mut Extern) {
        *ret = Self::new(size);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            for i in 0..size {
                *(*ret).data_.op_index(i) = *init.add(i);
            }
        }
        _v.forget();
    }
}

impl vec_Val {
    #[inline]
    pub unsafe fn make_usize(ret: *mut Self, size: usize, init: *mut Val) {
        *ret = Self::new(size);
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            for i in 0..size {
                let a_1 = init.add(i);
                Val::op_assign(unique_ptr_Val_array::op_index(&raw const (*ret).data_, i), a_1);
            }
        }
        _v.forget();
    }
}

impl Name {
    #[inline]
    pub unsafe fn make_string(ret: *mut Self, s: *mut string) {
        *ret = Self::new(string::length(s));
        let _v = rt::guard(ret);
        if Self::to_bool(ret) {
            strncpy(Self::get(ret), string::data(s), string::length(s));
        }
        _v.forget();
    }

    // TODO(mvsc): MVSC requires this special case:
    #[inline]
    pub unsafe fn make(ret: *mut Self) { *ret = Self::new(0); }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn make(ret: *mut Self) { *ret = Self::new(0); }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn make(ret: *mut Self) { *ret = Self::new(0); }
}

impl vec_Val {
    #[inline]
    pub unsafe fn make(ret: *mut Self) { *ret = Self::new(0); }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn make_df98(
        ret: *mut Self,
        args: *mut unique_ptr_ValType_destroyer,
        args_2: *mut unique_ptr_ValType_destroyer,
        args_3: *mut unique_ptr_ValType_destroyer,
        args_4: *mut unique_ptr_ValType_destroyer,
        args_5: *mut unique_ptr_ValType_destroyer,
        args_6: *mut unique_ptr_ValType_destroyer,
        args_7: *mut unique_ptr_ValType_destroyer,
        args_8: *mut unique_ptr_ValType_destroyer,
        args_9: *mut unique_ptr_ValType_destroyer,
        args_10: *mut unique_ptr_ValType_destroyer,
        args_11: *mut unique_ptr_ValType_destroyer,
        args_12: *mut unique_ptr_ValType_destroyer,
        args_13: *mut unique_ptr_ValType_destroyer,
        args_14: *mut unique_ptr_ValType_destroyer,
    ) {
        let mut data: [unique_ptr_ValType_destroyer; 14] = [
            unique_ptr_ValType_destroyer::new(args),
            unique_ptr_ValType_destroyer::new(args_2),
            unique_ptr_ValType_destroyer::new(args_3),
            unique_ptr_ValType_destroyer::new(args_4),
            unique_ptr_ValType_destroyer::new(args_5),
            unique_ptr_ValType_destroyer::new(args_6),
            unique_ptr_ValType_destroyer::new(args_7),
            unique_ptr_ValType_destroyer::new(args_8),
            unique_ptr_ValType_destroyer::new(args_9),
            unique_ptr_ValType_destroyer::new(args_10),
            unique_ptr_ValType_destroyer::new(args_11),
            unique_ptr_ValType_destroyer::new(args_12),
            unique_ptr_ValType_destroyer::new(args_13),
            unique_ptr_ValType_destroyer::new(args_14),
        ];
        let _data = rt::guard(&raw mut data);
        Self::make_usize(ret, 14, &raw mut data as *mut unique_ptr_ValType_destroyer);
    }

    #[inline]
    pub unsafe fn make_2be5(
        ret: *mut Self,
        args: *mut unique_ptr_ValType_destroyer,
        args_2: *mut unique_ptr_ValType_destroyer,
        args_3: *mut unique_ptr_ValType_destroyer,
        args_4: *mut unique_ptr_ValType_destroyer,
        args_5: *mut unique_ptr_ValType_destroyer,
    ) {
        let mut data: [unique_ptr_ValType_destroyer; 5] = [
            unique_ptr_ValType_destroyer::new(args),
            unique_ptr_ValType_destroyer::new(args_2),
            unique_ptr_ValType_destroyer::new(args_3),
            unique_ptr_ValType_destroyer::new(args_4),
            unique_ptr_ValType_destroyer::new(args_5),
        ];
        let _data = rt::guard(&raw mut data);
        Self::make_usize(ret, 5, &raw mut data as *mut unique_ptr_ValType_destroyer);
    }

    #[inline]
    pub unsafe fn make_7649(
        ret: *mut Self,
        args: *mut unique_ptr_ValType_destroyer,
        args_2: *mut unique_ptr_ValType_destroyer,
        args_3: *mut unique_ptr_ValType_destroyer,
        args_4: *mut unique_ptr_ValType_destroyer,
    ) {
        let mut data: [unique_ptr_ValType_destroyer; 4] = [
            unique_ptr_ValType_destroyer::new(args),
            unique_ptr_ValType_destroyer::new(args_2),
            unique_ptr_ValType_destroyer::new(args_3),
            unique_ptr_ValType_destroyer::new(args_4),
        ];
        let _data = rt::guard(&raw mut data);
        Self::make_usize(ret, 4, &raw mut data as *mut unique_ptr_ValType_destroyer);
    }

    #[inline]
    pub unsafe fn make_d46a(
        ret: *mut Self,
        args: *mut unique_ptr_ValType_destroyer,
        args_2: *mut unique_ptr_ValType_destroyer,
    ) {
        let mut data: [unique_ptr_ValType_destroyer; 2] =
            [unique_ptr_ValType_destroyer::new(args), unique_ptr_ValType_destroyer::new(args_2)];
        let _data = rt::guard(&raw mut data);
        Self::make_usize(ret, 2, &raw mut data as *mut unique_ptr_ValType_destroyer);
    }

    #[inline]
    pub unsafe fn make_unique_ptr_ValType_destroyer(ret: *mut Self, args: *mut unique_ptr_ValType_destroyer) {
        let mut data: [unique_ptr_ValType_destroyer; 1] = [unique_ptr_ValType_destroyer::new(args)];
        let _data = rt::guard(&raw mut data);
        Self::make_usize(ret, 1, &raw mut data as *mut unique_ptr_ValType_destroyer);
    }
}

impl vec_Extern_ptr {
    #[inline]
    pub unsafe fn make_Func_ptr_Func_ptr(ret: *mut Self, args: *mut Func, args_2: *mut Func) {
        let mut data: [*mut Extern; 2] = [args as *mut Extern, args_2 as *mut Extern];
        Self::make(ret, 2, &raw mut data as *mut *mut Extern);
    }

    #[inline]
    pub unsafe fn make_Func_ptr(ret: *mut Self, args: *mut Func) {
        let mut data: [*mut Extern; 1] = [args as *mut Extern];
        Self::make(ret, 1, &raw mut data as *mut *mut Extern);
    }

    #[inline]
    pub unsafe fn make_Global_ptr_Func_ptr(ret: *mut Self, args: *mut Global, args_2: *mut Func) {
        let mut data: [*mut Extern; 2] = [args as *mut Extern, args_2 as *mut Extern];
        Self::make(ret, 2, &raw mut data as *mut *mut Extern);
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
        Self::make(ret, 4, &raw mut data as *mut *mut Extern);
    }
}

impl vec_Val {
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
        rt::large!(data, [Val; 14]);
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
        Self::make_usize(ret, 14, data as *mut Val);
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
        Self::make_usize(ret, 5, &raw mut data as *mut Val);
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
        Self::make_usize(ret, 4, &raw mut data as *mut Val);
    }

    #[inline]
    pub unsafe fn make_Val_Val(ret: *mut Self, args: *mut Val, args_2: *mut Val) {
        let mut data: [Val; 2] = [Val::new_Val_ref(args), Val::new_Val_ref(args_2)];
        let _data = rt::guard(&raw mut data);
        Self::make_usize(ret, 2, &raw mut data as *mut Val);
    }

    #[inline]
    pub unsafe fn make_Val(ret: *mut Self, args: *mut Val) {
        let mut data: [Val; 1] = [Val::new_Val_ref(args)];
        let _data = rt::guard(&raw mut data);
        Self::make_usize(ret, 1, &raw mut data as *mut Val);
    }
}

impl Name {
    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut i8) { *ret = Self::new_i8_ptr(size, data); }
}

impl vec_unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut unique_ptr_ExportType_destroyer) {
        *ret = Self::new_unique_ptr_ExportType_destroyer_ptr(size, data);
    }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut unique_ptr_Extern_destroyer) {
        *ret = Self::new_unique_ptr_Extern_destroyer_ptr(size, data);
    }
}

impl vec_unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut unique_ptr_ExternType_destroyer) {
        *ret = Self::new_unique_ptr_ExternType_destroyer_ptr(size, data);
    }
}

impl vec_unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut unique_ptr_Frame_destroyer) {
        *ret = Self::new_unique_ptr_Frame_destroyer_ptr(size, data);
    }
}

impl vec_unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut unique_ptr_FuncType_destroyer) {
        *ret = Self::new_unique_ptr_FuncType_destroyer_ptr(size, data);
    }
}

impl vec_unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut unique_ptr_GlobalType_destroyer) {
        *ret = Self::new_unique_ptr_GlobalType_destroyer_ptr(size, data);
    }
}

impl vec_unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut unique_ptr_ImportType_destroyer) {
        *ret = Self::new_unique_ptr_ImportType_destroyer_ptr(size, data);
    }
}

impl vec_unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut unique_ptr_MemoryType_destroyer) {
        *ret = Self::new_unique_ptr_MemoryType_destroyer_ptr(size, data);
    }
}

impl vec_unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut unique_ptr_TableType_destroyer) {
        *ret = Self::new_unique_ptr_TableType_destroyer_ptr(size, data);
    }
}

impl vec_unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut unique_ptr_ValType_destroyer) {
        *ret = Self::new_unique_ptr_ValType_destroyer_ptr(size, data);
    }
}

impl vec_Val {
    #[inline]
    pub unsafe fn adopt(ret: *mut Self, size: usize, data: *mut Val) { *ret = Self::new_Val_ptr(size, data); }
}

impl vec_unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn invalid(ret: *mut Self) {
        *ret = Self::new_unique_ptr_Extern_destroyer_ptr(
            Self::invalid_size,
            std::ptr::null_mut::<unique_ptr_Extern_destroyer>(),
        );
    }
}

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

pub unsafe fn make_own_Engine(ptr: *mut Engine) -> unique_ptr_Engine_destroyer {
    unique_ptr_Engine_destroyer::new_destroyer_0_Engine_ptr(ptr)
}

pub unsafe fn make_own_Extern(ptr: *mut Extern) -> unique_ptr_Extern_destroyer {
    unique_ptr_Extern_destroyer::new_destroyer_0_Extern_ptr(ptr)
}

pub unsafe fn make_own_Foreign(ptr: *mut Foreign) -> unique_ptr_Foreign_destroyer {
    unique_ptr_Foreign_destroyer::new_destroyer_0_Foreign_ptr(ptr)
}

pub unsafe fn make_own_Func(ptr: *mut Func) -> unique_ptr_Func_destroyer {
    unique_ptr_Func_destroyer::new_destroyer_0_Func_ptr(ptr)
}

pub unsafe fn make_own_Global(ptr: *mut Global) -> unique_ptr_Global_destroyer {
    unique_ptr_Global_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_Instance(ptr: *mut Instance) -> unique_ptr_Instance_destroyer {
    unique_ptr_Instance_destroyer::new_destroyer_0_Instance_ptr(ptr)
}

pub unsafe fn make_own_Memory(ptr: *mut Memory) -> unique_ptr_Memory_destroyer {
    unique_ptr_Memory_destroyer::new_destroyer_0_Memory_ptr(ptr)
}

pub unsafe fn make_own_Module(ptr: *mut Module) -> unique_ptr_Module_destroyer {
    unique_ptr_Module_destroyer::new_destroyer_0_Module_ptr(ptr)
}

pub unsafe fn make_own_Ref(ptr: *mut Ref) -> unique_ptr_Ref_destroyer {
    unique_ptr_Ref_destroyer::new_destroyer_0_Ref_ptr(ptr)
}

pub unsafe fn make_own_Shared_Module(ptr: *mut Shared_Module) -> unique_ptr_Shared_Module_destroyer {
    unique_ptr_Shared_Module_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_Store(ptr: *mut Store) -> unique_ptr_Store_destroyer {
    unique_ptr_Store_destroyer::new_destroyer_0_Store_ptr(ptr)
}

pub unsafe fn make_own_StoreImpl(ptr: *mut StoreImpl) -> unique_ptr_StoreImpl_destroyer {
    unique_ptr_StoreImpl_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_Table(ptr: *mut Table) -> unique_ptr_Table_destroyer {
    unique_ptr_Table_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_Trap(ptr: *mut Trap) -> unique_ptr_Trap_destroyer {
    unique_ptr_Trap_destroyer::new_destroyer_0_Trap_ptr(ptr)
}

pub unsafe fn make_own_wasm_config_t(ptr: *mut wasm_config_t) -> unique_ptr_wasm_config_t_destroyer {
    unique_ptr_wasm_config_t_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_wasm_exporttype_t(ptr: *mut wasm_exporttype_t) -> unique_ptr_wasm_exporttype_t_destroyer {
    unique_ptr_wasm_exporttype_t_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_wasm_extern_t(ptr: *mut wasm_extern_t) -> unique_ptr_wasm_extern_t_destroyer {
    unique_ptr_wasm_extern_t_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_wasm_externtype_t(ptr: *mut wasm_externtype_t) -> unique_ptr_wasm_externtype_t_destroyer {
    unique_ptr_wasm_externtype_t_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_wasm_frame_t(ptr: *mut wasm_frame_t) -> unique_ptr_wasm_frame_t_destroyer {
    unique_ptr_wasm_frame_t_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_wasm_functype_t(ptr: *mut wasm_functype_t) -> unique_ptr_wasm_functype_t_destroyer {
    unique_ptr_wasm_functype_t_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_wasm_globaltype_t(ptr: *mut wasm_globaltype_t) -> unique_ptr_wasm_globaltype_t_destroyer {
    unique_ptr_wasm_globaltype_t_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_wasm_importtype_t(ptr: *mut wasm_importtype_t) -> unique_ptr_wasm_importtype_t_destroyer {
    unique_ptr_wasm_importtype_t_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_wasm_memorytype_t(ptr: *mut wasm_memorytype_t) -> unique_ptr_wasm_memorytype_t_destroyer {
    unique_ptr_wasm_memorytype_t_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_wasm_ref_t(ptr: *mut wasm_ref_t) -> unique_ptr_wasm_ref_t_destroyer {
    unique_ptr_wasm_ref_t_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_wasm_tabletype_t(ptr: *mut wasm_tabletype_t) -> unique_ptr_wasm_tabletype_t_destroyer {
    unique_ptr_wasm_tabletype_t_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_wasm_trap_t(ptr: *mut wasm_trap_t) -> unique_ptr_wasm_trap_t_destroyer {
    unique_ptr_wasm_trap_t_destroyer::new_destroyer_0(ptr)
}

pub unsafe fn make_own_wasm_valtype_t(ptr: *mut wasm_valtype_t) -> unique_ptr_wasm_valtype_t_destroyer {
    unique_ptr_wasm_valtype_t_destroyer::new_destroyer_0(ptr)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Config {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Engine {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Store {
    pub _empty: u8,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableType {
    pub _empty: u8,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ref {
    pub _empty: u8,
}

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
    pub unsafe fn i32_(&self) -> *mut i32 { &raw const *self as *mut i32 }

    #[inline(always)]
    pub unsafe fn f32_(&self) -> *mut f32 { &raw const *self as *mut f32 }

    #[inline(always)]
    pub unsafe fn f64_(&self) -> *mut f64 { &raw const *self as *mut f64 }

    #[inline(always)]
    pub unsafe fn ref_(&self) -> *mut *mut Ref { &raw const *self as *mut *mut Ref }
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
    pub unsafe fn new_unique_ptr_Ref_destroyer_ref(r: *mut unique_ptr_Ref_destroyer) -> Self {
        let mut this = Self { kind_: val_kind::EXTERNREF, impl_: rt::room!(Val_impl_) };
        *this.impl_.ref_() = unique_ptr_Ref_destroyer::release(r);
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
    pub unsafe fn ref__unique_ptr_Ref_destroyer_ref(ret: *mut Self, x: *mut unique_ptr_Ref_destroyer) {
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
    pub unsafe fn release_ref(this: *mut Self) -> unique_ptr_Ref_destroyer {
        let ref_ = *(*this).impl_.ref_();
        *(*this).impl_.ref_() = std::ptr::null_mut::<Ref>();
        unique_ptr_Ref_destroyer::new_destroyer_0_Ref_ptr(ref_)
    }

    #[inline]
    pub unsafe fn copy(ret: *mut Self, this: *const Self) {
        if Self::is_ref(this) && !(*(*this).impl_.ref_()).is_null() {
            // TODO(mvsc): MVSC cannot handle this:
            // impl impl = {.ref = impl_.ref->copy().release()};
            let mut impl_ = rt::room!(Val_impl_);
            *impl_.ref_() = unique_ptr_Ref_destroyer::release(&mut rt::scoped(Ref::copy(*(*this).impl_.ref_())).0);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shared_Module {
    pub _empty: u8,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Func {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instance {
    pub _empty: u8,
}
