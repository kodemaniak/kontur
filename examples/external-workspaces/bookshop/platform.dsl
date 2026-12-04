workspace "Bookshop" {
    namespace "acme.bookshop"
    !impliedRelationships false

    model {
        shop = softwareSystem "Platform Bookshop" {
            orders = container "Platform Orders"
        }
    }

    views {
        container shop "platform-internal" {
            include orders
        }
    }
}
