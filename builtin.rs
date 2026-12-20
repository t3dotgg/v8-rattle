// From <built-in>

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __va_list_tag {
    pub gp_offset: u32,
    pub fp_offset: u32,
    pub overflow_arg_area: *mut rt::c_void,
    pub reg_save_area: *mut rt::c_void,
}
