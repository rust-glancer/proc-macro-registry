export function plusOne(value) {
    return value + 1;
}

export class Buffer {
    len() {
        return 1;
    }

    withValue(value) {
        return value;
    }
}

export class Queue extends Buffer {
    constructor(size) {
        super();
        this.size = size;
    }

    static empty() {
        return new Queue(0);
    }
}
