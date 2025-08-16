use bootloader::bootinfo::{MemoryMap, MemoryRegionType};
use x86_64::{
    structures::paging::{
        FrameAllocator, Mapper, Page, PageTable, PhysFrame, Size4KiB, Translate,
    },
    PhysAddr, VirtAddr,
};

/// Inicializa o sistema de memória
pub fn init(boot_info: &'static BootInfo) {
    // Inicializa o frame allocator
    let mut frame_allocator = BootInfoFrameAllocator::init(&boot_info.memory_map);
    
    // Inicializa o heap global
    init_heap(&mut frame_allocator);
}

/// Frame allocator baseado no boot info
pub struct BootInfoFrameAllocator {
    memory_map: &'static MemoryMap,
    next: usize,
}

impl BootInfoFrameAllocator {
    /// Inicializa o frame allocator
    pub fn init(memory_map: &'static MemoryMap) -> Self {
        BootInfoFrameAllocator {
            memory_map,
            next: 0,
        }
    }

    /// Retorna os frames disponíveis
    fn usable_frames(&self) -> impl Iterator<Item = PhysFrame> {
        let regions = self.memory_map.iter();
        let usable_regions = regions.filter(|r| r.region_type == MemoryRegionType::Usable);
        let usable_ranges = usable_regions.map(|r| r.range.start_addr()..r.range.end_addr());
        let frame_addresses = usable_ranges.flat_map(|r| r.step_by(4096));
        frame_addresses.map(|addr| PhysFrame::containing_address(PhysAddr::new(addr)))
    }
}

unsafe impl FrameAllocator<Size4KiB> for BootInfoFrameAllocator {
    fn allocate_frame(&mut self) -> Option<PhysFrame> {
        let frame = self.usable_frames().nth(self.next);
        self.next += 1;
        frame
    }
}

/// Inicializa o heap global
fn init_heap(frame_allocator: &mut impl FrameAllocator<Size4KiB>) {
    use x86_64::VirtAddr;
    use linked_list_allocator::LockedHeap;

    const HEAP_START: usize = 0x_4444_4444_0000;
    const HEAP_SIZE: usize = 100 * 1024; // 100 KiB

    let heap_start = VirtAddr::new(HEAP_START as u64);
    let heap_end = heap_start + HEAP_SIZE - 1u64;
    let heap_start_page = Page::containing_address(heap_start);
    let heap_end_page = Page::containing_address(heap_end);

    // Mapeia as páginas do heap
    for page in Page::range_inclusive(heap_start_page, heap_end_page) {
        let frame = frame_allocator
            .allocate_frame()
            .ok_or(())
            .expect("no frames available");
        let flags = x86_64::structures::paging::PageTableFlags::PRESENT
            | x86_64::structures::paging::PageTableFlags::WRITABLE;
        unsafe {
            map_page(page, frame, flags, frame_allocator);
        }
    }

    // Inicializa o allocator do heap
    unsafe {
        ALLOCATOR.lock().init(HEAP_START, HEAP_SIZE);
    }
}

/// Mapeia uma página virtual para um frame físico
unsafe fn map_page(
    page: Page<Size4KiB>,
    frame: PhysFrame<Size4KiB>,
    flags: x86_64::structures::paging::PageTableFlags,
    frame_allocator: &mut impl FrameAllocator<Size4KiB>,
) {
    use x86_64::registers::control::Cr3;

    let (level_4_table_frame, _) = Cr3::read();
    let level_4_table = active_level_4_table(level_4_table_frame);
    let level_3_table = level_4_table
        .next_table_create(page.p4_index(), frame_allocator)
        .unwrap();
    let level_2_table = level_3_table
        .next_table_create(page.p3_index(), frame_allocator)
        .unwrap();
    let level_1_table = level_2_table
        .next_table_create(page.p2_index(), frame_allocator)
        .unwrap();

    let entry = level_1_table[page.p1_index()];
    if entry.is_unused() {
        entry.set_frame(frame, flags | x86_64::structures::paging::PageTableFlags::PRESENT);
    } else {
        panic!("page already mapped");
    }
}

/// Retorna a tabela de páginas ativa
fn active_level_4_table(
    level_4_table_frame: PhysFrame,
) -> &'static mut PageTable {
    use x86_64::VirtAddr;

    let level_4_table_phys = level_4_table_frame.start_address();
    let level_4_table_virt = VirtAddr::new(0xffff_ffff_ffff_f000);
    let page_table_ptr: *mut PageTable = level_4_table_virt.as_mut_ptr();
    unsafe { &mut *page_table_ptr }
}

/// Allocator global do heap
#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

/// Handler de erro de alocação
#[alloc_error_handler]
fn alloc_error_handler(layout: alloc::alloc::Layout) -> ! {
    panic!("allocation error: {:?}", layout)
}
