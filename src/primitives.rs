// Max Binary Heap
#[derive(Debug)]
pub struct PriorityQueue<T> {
    inner: Vec<T>,
}

impl<T: PartialOrd + Clone> PriorityQueue<T> {
    pub fn new() -> Self {
        PriorityQueue { inner: Vec::new() }
    }

    pub fn insert(&mut self, element: T) {
        self.inner.push(element);
        self.sift_up();
    }

    fn sift_up(&mut self) {
        let mut i = self.inner.len() - 1;
        let heap = &mut self.inner;
        loop {
            if i == 0 {
                break;
            };
            let parent = (i - 1) / 2;
            if heap[i] > heap[parent] {
                heap.swap(i, parent);
                i = parent;
            } else {
                break;
            }
        }
    }

    pub fn find_max(&self) -> Option<&T> {
        self.inner.first()
    }

    pub fn delete_max(&mut self) -> Option<T> {
        let heap = &mut self.inner;
        let shrunk_element = heap.pop();
        let max = heap.remove(0);
        heap[0] = shrunk_element.unwrap();
        self.sift_down();
        Some(max)
    }

    fn sift_down(&mut self) {
        let heap = &mut self.inner;
        let size = heap.len();
        let mut i = 0;

        loop {
            let left = 2 * i + 1;
            let right = 2 * i + 2;

            let mut largest = i;

            if left < size && heap[left] > heap[largest] {
                largest = left;
            }

            if right < size && heap[right] > heap[largest] {
                largest = right;
            }

            if largest == i {
                break;
            }

            heap.swap(i, largest);
            i = largest;
        }
    }
}
