workspace "Bookshop" {
    namespace "acme.bookshop"
    !external "platform.dsl" as platform
    !impliedRelationships false

    model {
        shop = softwareSystem "Bookshop" {
            orders = container "Orders" "Accepts and tracks orders" "Rust"
            inventory = container "Inventory" "Tracks available books" "PostgreSQL" {
                tags "Database"
            }
        }
        order_inventory = orders -> inventory "Checks availability"
    }

    views {
        container shop "bookshop-internal" {
            include orders inventory
        }
    }
}
