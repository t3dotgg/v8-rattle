// From third_party/wasm-api/wasm.h, third_party/wasm-api/wasm.hh

use crate::include::v8_maybe::NewWithZone;
use crate::lib::memory::{CallI8, CallWithPtr, DefaultDeleteArray, UniquePtrArray, unique_ptr};
use crate::src::wasm::c_api::{
    StoreImpl, wasm_config_t, wasm_exporttype_t, wasm_extern_t, wasm_externtype_t, wasm_frame_t, wasm_functype_t,
    wasm_globaltype_t, wasm_importtype_t, wasm_memorytype_t, wasm_ref_t, wasm_tabletype_t, wasm_trap_t, wasm_valtype_t,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_byte_vec_t {
    pub size: usize,
    pub data: Ptr<i8>,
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
    pub data: Ptr<Ptr<wasm_valtype_t>>,
}

// Function Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_functype_vec_t {
    // Function Types
    pub size: usize,
    // Function Types
    pub data: Ptr<Ptr<wasm_functype_t>>,
}

// Global Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_globaltype_vec_t {
    // Global Types
    pub size: usize,
    // Global Types
    pub data: Ptr<Ptr<wasm_globaltype_t>>,
}

// Table Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_tabletype_vec_t {
    // Table Types
    pub size: usize,
    // Table Types
    pub data: Ptr<Ptr<wasm_tabletype_t>>,
}

// Memory Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_memorytype_vec_t {
    // Memory Types
    pub size: usize,
    // Memory Types
    pub data: Ptr<Ptr<wasm_memorytype_t>>,
}

// Extern Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_externtype_vec_t {
    // Extern Types
    pub size: usize,
    // Extern Types
    pub data: Ptr<Ptr<wasm_externtype_t>>,
}

// Import Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_importtype_vec_t {
    // Import Types
    pub size: usize,
    // Import Types
    pub data: Ptr<Ptr<wasm_importtype_t>>,
}

// Export Types

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_exporttype_vec_t {
    // Export Types
    pub size: usize,
    // Export Types
    pub data: Ptr<Ptr<wasm_exporttype_t>>,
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
    pub unsafe fn i32_(&self) -> Ptr<i32> { Ptr::new(&raw const self.i64_ as *mut i32) }

    #[inline(always)]
    pub unsafe fn f32_(&self) -> Ptr<f32> { Ptr::new(&raw const self.i64_ as *mut f32) }

    #[inline(always)]
    pub unsafe fn f64_(&self) -> Ptr<f64> { Ptr::new(&raw const self.i64_ as *mut f64) }

    #[inline(always)]
    pub unsafe fn ref_(&self) -> Ptr<Ptr<wasm_ref_t>> { Ptr::new(&raw const self.i64_ as *mut Ptr<wasm_ref_t>) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_val_vec_t {
    pub size: usize,
    pub data: Ptr<wasm_val_t>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_frame_vec_t {
    pub size: usize,
    pub data: Ptr<Ptr<wasm_frame_t>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_extern_vec_t {
    pub size: usize,
    pub data: Ptr<Ptr<wasm_extern_t>>,
}

// Vectors

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec<T> {
    pub size: usize,
    pub data: UniquePtrArray<DefaultDeleteArray<[T; 0]>, T>,
}

pub type Name = vec<i8>;

pub const INVALID_SIZE: usize = usize::MAX;

impl<T: Copy> vec<T> {
    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self::with_data(
            size,
            if size != 0 { rt::operator_new_array_nothrow(rt::array_size::<T>(size, 0)).cast() } else { Ptr::null() },
        )
    }

    #[inline]
    pub unsafe fn with_data(size: usize, data: Ptr<T>) -> Self { Self { size, data: UniquePtrArray::with_ptr(data) } }

    #[inline]
    pub unsafe fn new_move(that: Ptr<Self>) -> Self {
        let this = Self::with_data(that.size, that.data.release());
        that.m().size = INVALID_SIZE;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        self.data.destroy();
    }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.size != INVALID_SIZE }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size }

    #[inline]
    pub unsafe fn release(&self) -> Ptr<T> {
        self.m().size = INVALID_SIZE;
        self.data.release()
    }

    #[inline]
    pub unsafe fn reset_with_that(&self, that: Ptr<Self>)
    where
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        self.m().size = that.size;
        self.data.reset_with_ptr(that.data.release());
        that.m().size = INVALID_SIZE;
    }

    #[inline]
    pub unsafe fn assign_move(&self, that: Ptr<Self>) -> Ptr<Self>
    where
        DefaultDeleteArray<[T; 0]>: CallI8<T>,
    {
        self.reset_with_that(that);
        self.p()
    }

    #[inline]
    pub unsafe fn index_mut(&self, i: usize) -> Ptr<T> { self.data.index_2(i) }

    #[inline]
    pub unsafe fn index_2(&self, i: usize) -> Ptr<T> { self.data.index(i) }

    #[inline]
    pub unsafe fn index(&self, i: usize) -> Ptr<T> { self.data.index_2(i) }

    #[inline]
    pub unsafe fn make_uninitialized(ret: Ptr<Self>, size: usize)
    where
        Self: New,
    {
        *ret.m() = <Self as New>::new(size);
    }

    #[inline]
    pub unsafe fn make_with_size(ret: Ptr<Self>, size: usize, init: Ptr<T>)
    where
        Self: rt::Destroy,
    {
        *ret.m() = Self::new(size);
        let _v = rt::guard(ret);
        if ret.to_bool() {
            for i in 0..size {
                *ret.data.index(i).m() = *init.add(i);
            }
        }
        core::mem::forget(_v);
    }

    /// TODO(mvsc): MVSC requires this special case:
    #[inline]
    pub unsafe fn make(ret: Ptr<Self>)
    where
        Self: New,
    {
        *ret.m() = <Self as New>::new(0);
    }

    #[inline]
    pub unsafe fn make_with_5_args(
        ret: Ptr<Self>,
        args: Ptr<T>,
        args_2: Ptr<T>,
        args_3: Ptr<T>,
        args_4: Ptr<T>,
        args_5: Ptr<T>,
    ) where
        T: rt::Destroy + NewWithZone<Ptr<T>, false, (), (), (), false>,
        Self: Make<T>,
    {
        rt::scoped!(
            [T; 5],
            data = [
                <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args),
                <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args_2),
                <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args_3),
                <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args_4),
                <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args_5)
            ]
        );
        <Self as Make<T>>::make(ret, 5, data.p().cast());
    }

    #[inline]
    pub unsafe fn make_with_4_args(ret: Ptr<Self>, args: Ptr<T>, args_2: Ptr<T>, args_3: Ptr<T>, args_4: Ptr<T>)
    where
        T: rt::Destroy + NewWithZone<Ptr<T>, false, (), (), (), false>,
        Self: Make<T>,
    {
        rt::scoped!(
            [T; 4],
            data = [
                <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args),
                <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args_2),
                <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args_3),
                <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args_4)
            ]
        );
        <Self as Make<T>>::make(ret, 4, data.p().cast());
    }

    #[inline]
    pub unsafe fn make_with_2_args(ret: Ptr<Self>, args: Ptr<T>, args_2: Ptr<T>)
    where
        T: rt::Destroy + NewWithZone<Ptr<T>, false, (), (), (), false>,
        Self: Make<T>,
    {
        rt::scoped!(
            [T; 2],
            data = [
                <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args),
                <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args_2)
            ]
        );
        <Self as Make<T>>::make(ret, 2, data.p().cast());
    }

    #[inline]
    pub unsafe fn make_with_arg(ret: Ptr<Self>, args: Ptr<T>)
    where
        T: rt::Destroy + NewWithZone<Ptr<T>, false, (), (), (), false>,
        Self: Make<T>,
    {
        rt::scoped!([T; 1], data = [<T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args)]);
        <Self as Make<T>>::make(ret, 1, data.p().cast());
    }

    #[inline]
    pub unsafe fn adopt(ret: Ptr<Self>, size: usize, data: Ptr<T>) { *ret.m() = Self::with_data(size, data); }
}

impl<T: Copy> vec<unique_ptr<T, destroyer>> {
    #[inline]
    pub unsafe fn from_usize(size: usize) -> Self {
        Self::with_data(
            size,
            if size != 0 {
                let p = rt::start_array::<unique_ptr<T, destroyer>, _>(
                    rt::operator_new_array_nothrow(rt::array_size::<unique_ptr<T, destroyer>>(
                        size,
                        rt::array_cookie::<unique_ptr<T, destroyer>>(),
                    )),
                    size,
                );
                if !p.is_null() {
                    rt::construct_array(p, size, |e_2| *e_2.m() = unique_ptr::<T, destroyer>::new());
                }
                p
            } else {
                Ptr::null()
            },
        )
    }
}

impl vec<Val> {
    #[inline]
    pub unsafe fn from_val(size: usize) -> Self {
        Self::with_data(
            size,
            if size != 0 {
                let p = rt::start_array::<Val, _>(
                    rt::operator_new_array_nothrow(rt::array_size::<Val>(size, rt::array_cookie::<Val>())),
                    size,
                );
                if !p.is_null() {
                    rt::construct_array(p, size, |e_2| *e_2.m() = Val::new());
                }
                p
            } else {
                Ptr::null()
            },
        )
    }
}

impl Name {
    #[inline]
    pub unsafe fn get(&self) -> Ptr<i8> { self.data.get() }

    #[inline]
    pub unsafe fn get_mut(&self) -> Ptr<i8> { self.data.get() }

    #[inline]
    pub unsafe fn copy(&self, ret: Ptr<Self>) {
        *ret.m() = Self::new(self.size);
        let _v = rt::guard(ret);
        if ret.to_bool() {
            let mut i: usize = 0;
            while i < self.size {
                *ret.data.index(i).m() = *self.data.index(i);
                i += 1;
            }
        }
        core::mem::forget(_v);
    }
}

impl vec<Ptr<Extern>> {
    #[inline]
    pub unsafe fn index_mut_extern(&self, i: usize) -> Ptr<Ptr<Extern>> { self.data.index(i) }
}

impl vec<unique_ptr<ValType, destroyer>> {
    /// TODO: This can't be used for e.g. vec<Val>
    #[inline]
    pub unsafe fn deep_copy(&self, ret: Ptr<Self>) {
        *ret.m() = Self::from_usize(self.size);
        let _v = rt::guard(ret);
        if ret.to_bool() {
            let mut i: usize = 0;
            while i < self.size {
                {
                    rt::scoped!(unique_ptr<ValType, destroyer>, t = self.data.index_2(i).copy());
                    ret.data.index_2(i).assign_move::<(), (), ()>(t.p());
                }
                i += 1;
            }
        }
        core::mem::forget(_v);
    }
}

impl vec<Ptr<Extern>> {
    #[inline]
    pub unsafe fn make_with_args<T: Copy>(ret: Ptr<Self>, args: Ptr<T>, args_2: Ptr<Func>) {
        let mut data: [Ptr<Extern>; 2] = [args.cast(), args_2.cast()];
        Self::make_with_size(ret, 2, data.p().cast());
    }
}

impl vec<unique_ptr<Extern, destroyer>> {
    #[inline]
    pub unsafe fn invalid(ret: Ptr<Self>) { *ret.m() = Self::with_data(INVALID_SIZE, Ptr::null()); }
}

impl<T: Copy> rt::Destroy for vec<T>
where
    DefaultDeleteArray<[T; 0]>: CallI8<T>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut vec<T>) { vec::<T>::destroy(&*this) }
}

rt::forward!(Name as New: new(size: usize) -> Self = Self::new);
rt::forward!(vec<Ptr<Extern>> as New: new(size: usize) -> Self = Self::new);

impl<T: Copy> New for vec<unique_ptr<T, destroyer>> {
    #[inline(always)]
    unsafe fn new(size: usize) -> Self { vec::<unique_ptr<T, destroyer>>::from_usize(size) }
}

rt::forward!(vec<Val> as New: new(size: usize) -> Self = Self::from_val);

pub trait New: Sized {
    unsafe fn new(size: usize) -> Self;
}

#[cfg(feature = "wasm_api_tests")]
rt::forward!(vec<unique_ptr<ValType, destroyer>> as Make<unique_ptr<ValType, destroyer>>: make(ret: Ptr<vec<unique_ptr<ValType, destroyer>>>, size: usize, init: Ptr<unique_ptr<ValType, destroyer>>) = Self::make_with_size_val_type);
#[cfg(feature = "wasm_api_tests")]
rt::forward!(vec<Val> as Make<Val>: make(ret: Ptr<vec<Val>>, size: usize, init: Ptr<Val>) = Self::make_with_size_val);

pub trait Make<T>: Sized {
    unsafe fn make(ret: Ptr<Self>, size: usize, init: Ptr<T>);
}

// Ownership

#[repr(C)]
#[derive(Clone, Copy)]
pub struct destroyer {
    pub _empty: u8,
}

impl destroyer {
    #[inline]
    pub unsafe fn call_config(&self, ptr: Ptr<Config>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_engine(&self, ptr: Ptr<Engine>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_export_type(&self, ptr: Ptr<ExportType>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_extern(&self, ptr: Ptr<Extern>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_extern_type(&self, ptr: Ptr<ExternType>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_foreign(&self, ptr: Ptr<Foreign>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_frame(&self, ptr: Ptr<Frame>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_func(&self, ptr: Ptr<Func>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_func_type(&self, ptr: Ptr<FuncType>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_global(&self, ptr: Ptr<Global>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_global_type(&self, ptr: Ptr<GlobalType>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_import_type(&self, ptr: Ptr<ImportType>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_instance(&self, ptr: Ptr<Instance>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_memory(&self, ptr: Ptr<Memory>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_memory_type(&self, ptr: Ptr<MemoryType>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_module(&self, ptr: Ptr<Module>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_ref(&self, ptr: Ptr<Ref>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_module_shared(&self, ptr: Ptr<Shared>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_store(&self, ptr: Ptr<Store>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_store_impl(&self, ptr: Ptr<StoreImpl>) { ptr.dispose(); }

    #[inline]
    pub unsafe fn call_table(&self, ptr: Ptr<Table>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_table_type(&self, ptr: Ptr<TableType>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_trap(&self, ptr: Ptr<Trap>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_val_type(&self, ptr: Ptr<ValType>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_wasm_config_t(&self, ptr: Ptr<wasm_config_t>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_wasm_exporttype_t(&self, ptr: Ptr<wasm_exporttype_t>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_wasm_extern_t(&self, ptr: Ptr<wasm_extern_t>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_wasm_externtype_t(&self, ptr: Ptr<wasm_externtype_t>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_wasm_frame_t(&self, ptr: Ptr<wasm_frame_t>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_wasm_functype_t(&self, ptr: Ptr<wasm_functype_t>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_wasm_globaltype_t(&self, ptr: Ptr<wasm_globaltype_t>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_wasm_importtype_t(&self, ptr: Ptr<wasm_importtype_t>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_wasm_memorytype_t(&self, ptr: Ptr<wasm_memorytype_t>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_wasm_ref_t(&self, ptr: Ptr<wasm_ref_t>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_wasm_tabletype_t(&self, ptr: Ptr<wasm_tabletype_t>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_wasm_trap_t(&self, ptr: Ptr<wasm_trap_t>) { ptr.destroy(); }

    #[inline]
    pub unsafe fn call_wasm_valtype_t(&self, ptr: Ptr<wasm_valtype_t>) { ptr.destroy(); }
}

rt::forward!(destroyer as CallWithPtr<Config>: call(&self, ptr: Ptr<Config>) = Self::call_config);
rt::forward!(destroyer as CallWithPtr<Engine>: call(&self, ptr: Ptr<Engine>) = Self::call_engine);
rt::forward!(destroyer as CallWithPtr<ExportType>: call(&self, ptr: Ptr<ExportType>) = Self::call_export_type);
rt::forward!(destroyer as CallWithPtr<Extern>: call(&self, ptr: Ptr<Extern>) = Self::call_extern);
rt::forward!(destroyer as CallWithPtr<ExternType>: call(&self, ptr: Ptr<ExternType>) = Self::call_extern_type);
rt::forward!(destroyer as CallWithPtr<Foreign>: call(&self, ptr: Ptr<Foreign>) = Self::call_foreign);
rt::forward!(destroyer as CallWithPtr<Frame>: call(&self, ptr: Ptr<Frame>) = Self::call_frame);
rt::forward!(destroyer as CallWithPtr<Func>: call(&self, ptr: Ptr<Func>) = Self::call_func);
rt::forward!(destroyer as CallWithPtr<FuncType>: call(&self, ptr: Ptr<FuncType>) = Self::call_func_type);
rt::forward!(destroyer as CallWithPtr<Global>: call(&self, ptr: Ptr<Global>) = Self::call_global);
rt::forward!(destroyer as CallWithPtr<GlobalType>: call(&self, ptr: Ptr<GlobalType>) = Self::call_global_type);
rt::forward!(destroyer as CallWithPtr<ImportType>: call(&self, ptr: Ptr<ImportType>) = Self::call_import_type);
rt::forward!(destroyer as CallWithPtr<Instance>: call(&self, ptr: Ptr<Instance>) = Self::call_instance);
rt::forward!(destroyer as CallWithPtr<Memory>: call(&self, ptr: Ptr<Memory>) = Self::call_memory);
rt::forward!(destroyer as CallWithPtr<MemoryType>: call(&self, ptr: Ptr<MemoryType>) = Self::call_memory_type);
rt::forward!(destroyer as CallWithPtr<Module>: call(&self, ptr: Ptr<Module>) = Self::call_module);
rt::forward!(destroyer as CallWithPtr<Ref>: call(&self, ptr: Ptr<Ref>) = Self::call_ref);
rt::forward!(destroyer as CallWithPtr<Shared>: call(&self, ptr: Ptr<Shared>) = Self::call_module_shared);
rt::forward!(destroyer as CallWithPtr<Store>: call(&self, ptr: Ptr<Store>) = Self::call_store);
rt::forward!(destroyer as CallWithPtr<StoreImpl>: call(&self, ptr: Ptr<StoreImpl>) = Self::call_store_impl);
rt::forward!(destroyer as CallWithPtr<Table>: call(&self, ptr: Ptr<Table>) = Self::call_table);
rt::forward!(destroyer as CallWithPtr<TableType>: call(&self, ptr: Ptr<TableType>) = Self::call_table_type);
rt::forward!(destroyer as CallWithPtr<Trap>: call(&self, ptr: Ptr<Trap>) = Self::call_trap);
rt::forward!(destroyer as CallWithPtr<ValType>: call(&self, ptr: Ptr<ValType>) = Self::call_val_type);
rt::forward!(destroyer as CallWithPtr<wasm_config_t>: call(&self, ptr: Ptr<wasm_config_t>) = Self::call_wasm_config_t);
rt::forward!(destroyer as CallWithPtr<wasm_exporttype_t>: call(&self, ptr: Ptr<wasm_exporttype_t>) = Self::call_wasm_exporttype_t);
rt::forward!(destroyer as CallWithPtr<wasm_extern_t>: call(&self, ptr: Ptr<wasm_extern_t>) = Self::call_wasm_extern_t);
rt::forward!(destroyer as CallWithPtr<wasm_externtype_t>: call(&self, ptr: Ptr<wasm_externtype_t>) = Self::call_wasm_externtype_t);
rt::forward!(destroyer as CallWithPtr<wasm_frame_t>: call(&self, ptr: Ptr<wasm_frame_t>) = Self::call_wasm_frame_t);
rt::forward!(destroyer as CallWithPtr<wasm_functype_t>: call(&self, ptr: Ptr<wasm_functype_t>) = Self::call_wasm_functype_t);
rt::forward!(destroyer as CallWithPtr<wasm_globaltype_t>: call(&self, ptr: Ptr<wasm_globaltype_t>) = Self::call_wasm_globaltype_t);
rt::forward!(destroyer as CallWithPtr<wasm_importtype_t>: call(&self, ptr: Ptr<wasm_importtype_t>) = Self::call_wasm_importtype_t);
rt::forward!(destroyer as CallWithPtr<wasm_memorytype_t>: call(&self, ptr: Ptr<wasm_memorytype_t>) = Self::call_wasm_memorytype_t);
rt::forward!(destroyer as CallWithPtr<wasm_ref_t>: call(&self, ptr: Ptr<wasm_ref_t>) = Self::call_wasm_ref_t);
rt::forward!(destroyer as CallWithPtr<wasm_tabletype_t>: call(&self, ptr: Ptr<wasm_tabletype_t>) = Self::call_wasm_tabletype_t);
rt::forward!(destroyer as CallWithPtr<wasm_trap_t>: call(&self, ptr: Ptr<wasm_trap_t>) = Self::call_wasm_trap_t);
rt::forward!(destroyer as CallWithPtr<wasm_valtype_t>: call(&self, ptr: Ptr<wasm_valtype_t>) = Self::call_wasm_valtype_t);

pub unsafe fn make_own<T: Copy>(ptr: Ptr<T>) -> unique_ptr<T, destroyer> { unique_ptr::with_ptr(ptr) }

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
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::VAR as u8 {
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
    pub const fn from_raw(number: u8) -> Self {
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
    pub unsafe fn is_ref(&self) -> bool { is_ref(self.kind()) }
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
    pub unsafe fn i32_(&self) -> Ptr<i32> { Ptr::new(&raw const self.i64_ as *mut i32) }

    #[inline(always)]
    pub unsafe fn f32_(&self) -> Ptr<f32> { Ptr::new(&raw const self.i64_ as *mut f32) }

    #[inline(always)]
    pub unsafe fn f64_(&self) -> Ptr<f64> { Ptr::new(&raw const self.i64_ as *mut f64) }

    #[inline(always)]
    pub unsafe fn ref_(&self) -> Ptr<Ptr<Ref>> { Ptr::new(&raw const self.i64_ as *mut Ptr<Ref>) }
}

impl Val {
    #[inline]
    pub unsafe fn with_kind(kind: ValKind, impl_: ValImpl) -> Self { Self { kind, impl_ } }

    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { kind: ValKind::EXTERNREF, impl_: rt::room!(ValImpl) };
        *this.impl_.ref_().m() = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn with_i32(i: i32) -> Self {
        let this = Self { kind: ValKind::I32, impl_: rt::room!(ValImpl) };
        *this.impl_.i32_().m() = i;
        this
    }

    #[inline]
    pub unsafe fn with_isize(i: isize) -> Self {
        let mut this = Self { kind: ValKind::I64, impl_: rt::room!(ValImpl) };
        this.impl_.i64_ = i;
        this
    }

    #[inline]
    pub unsafe fn with_f32(z: f32) -> Self {
        let this = Self { kind: ValKind::F32, impl_: rt::room!(ValImpl) };
        *this.impl_.f32_().m() = z;
        this
    }

    #[inline]
    pub unsafe fn with_f64(z: f64) -> Self {
        let this = Self { kind: ValKind::F64, impl_: rt::room!(ValImpl) };
        *this.impl_.f64_().m() = z;
        this
    }

    #[inline]
    pub unsafe fn with_ref(r: Ptr<unique_ptr<Ref, destroyer>>) -> Self {
        let this = Self { kind: ValKind::EXTERNREF, impl_: rt::room!(ValImpl) };
        *this.impl_.ref_().m() = r.release();
        this
    }

    #[inline]
    pub unsafe fn new_move(that: Ptr<Self>) -> Self {
        let this = Self { kind: that.kind, impl_: that.impl_ };
        if this.is_ref() {
            *that.impl_.ref_().m() = Ptr::null();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.reset(); }

    #[inline]
    pub unsafe fn is_ref(&self) -> bool { is_ref(self.kind) }

    #[inline]
    pub unsafe fn i32_with_i32(ret: Ptr<Self>, x: i32) { *ret.m() = Self::with_i32(x); }

    #[inline]
    pub unsafe fn i64_with_isize(ret: Ptr<Self>, x: isize) { *ret.m() = Self::with_isize(x); }

    #[inline]
    pub unsafe fn f32_with_f32(ret: Ptr<Self>, x: f32) { *ret.m() = Self::with_f32(x); }

    #[inline]
    pub unsafe fn f64_with_f64(ret: Ptr<Self>, x: f64) { *ret.m() = Self::with_f64(x); }

    #[inline]
    pub unsafe fn ref_with_ref(ret: Ptr<Self>, x: Ptr<unique_ptr<Ref, destroyer>>) { *ret.m() = Self::with_ref(x); }

    #[inline]
    pub unsafe fn reset(&self) {
        if self.is_ref() && !(*self.impl_.ref_()).is_null() {
            Ptr::to(&mut rt::zeroed!(destroyer)).call_ref(*self.impl_.ref_());
            *self.impl_.ref_().m() = Ptr::null();
        }
    }

    #[inline]
    pub unsafe fn reset_with_that(&self, that: Ptr<Self>) {
        self.reset();
        self.m().kind = that.kind;
        self.m().impl_ = that.impl_;
        if self.is_ref() {
            *that.impl_.ref_().m() = Ptr::null();
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, that: Ptr<Self>) -> Ptr<Self> {
        self.reset_with_that(that);
        self.p()
    }

    #[inline]
    pub unsafe fn kind(&self) -> ValKind { self.kind }

    #[inline]
    pub unsafe fn i32(&self) -> i32 { *self.impl_.i32_() }

    #[inline]
    pub unsafe fn i64(&self) -> isize { self.impl_.i64_ }

    #[inline]
    pub unsafe fn f32(&self) -> f32 { *self.impl_.f32_() }

    #[inline]
    pub unsafe fn f64(&self) -> f64 { *self.impl_.f64_() }

    #[inline]
    pub unsafe fn ref_(&self) -> Ptr<Ref> { *self.impl_.ref_() }

    #[inline]
    pub unsafe fn release_ref(&self) -> unique_ptr<Ref, destroyer> {
        let ref_ = *self.impl_.ref_();
        *self.impl_.ref_().m() = Ptr::null();
        unique_ptr::with_ptr(ref_)
    }

    #[inline]
    pub unsafe fn copy(&self, ret: Ptr<Self>) {
        if self.is_ref() && !(*self.impl_.ref_()).is_null() {
            // TODO(mvsc): MVSC cannot handle this:
            // impl impl = {.ref = impl_.ref->copy().release()};
            let impl_ = rt::room!(ValImpl);
            *impl_.ref_().m() = Ptr::to(&mut rt::scoped((*self.impl_.ref_()).copy()).0).release();
            *ret.m() = Self::with_kind(self.kind, impl_);
        } else {
            *ret.m() = Self::with_kind(self.kind, self.impl_);
        }
    }
}

impl rt::Destroy for Val {
    #[inline(always)]
    unsafe fn destroy(this: *mut Val) { Val::destroy(&*this) }
}

rt::forward!(Val as NewWithZone<Ptr<Val>, false, (), (), (), false>: new(that: Ptr<Val>) -> Self = Self::new_move);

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

rt::derives!(Trap as Ref);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module {
    pub _empty: u8,
}

rt::derives!(Module as Ref);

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

rt::derives!(Foreign as Ref);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extern {
    pub _empty: u8,
}

rt::derives!(Extern as Ref);

// Function Instances

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Func {
    pub _empty: u8,
}

rt::derives!(Func as Extern);

// Global Instances

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global {
    pub _empty: u8,
}

rt::derives!(Global as Extern);

// Table Instances

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table {
    pub _empty: u8,
}

rt::derives!(Table as Extern);

// Memory Instances

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory {
    pub _empty: u8,
}

rt::derives!(Memory as Extern);

// Module Instances

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instance {
    pub _empty: u8,
}

rt::derives!(Instance as Ref);
