workspace "Company" {
    namespace "acme.company"
    !external "../bookshop/bookshop.dsl" as bs
    !external "../bookshop/platform.dsl" as platform
    !impliedRelationships false

    model {
        customer = person "Customer"
        orders_relationship = customer -> bs.orders "Places an order"
        duplicate_orders_relationship = customer -> platform.orders "Checks the shared platform"
    }

    views {
        container bs.shop "company-orders" {
            include customer bs.orders platform.orders
        }
    }
}
