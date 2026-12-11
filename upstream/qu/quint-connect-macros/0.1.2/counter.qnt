module counter {
    var value: int
    action init = value' = 0
    action noop = value' = value
    action step = noop
    run noopTest = init.then(noop)
}
