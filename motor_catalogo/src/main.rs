#[derive(Debug, Clone)]
struct Libro {
    isbn: u32,
    titulo: String,
}
struct Nodo {
    libro: Libro,
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,
    altura: i32,
}

impl Nodo {
    fn nuevo(libro: Libro) -> Self {
        Nodo {
            libro,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

//FASE 1: Auditoría y Teoría Aplicada 
// Se utiliza .as_ref() para inspeccionar el nodo sin moverlo, cumpliendo con la auditoría (SEGUN)
fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

// Se utiliza .take() para extraer la propiedad del nodo temporalmente durante las rotaciones
fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    let mut x = y.izquierdo.take().expect("Hijo izquierdo ausente");
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x
}

fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    let mut y = x.derecho.take().expect("Hijo derecho ausente");
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

fn insertar(nodo_opt: Option<Box<Nodo>>, libro: Libro) -> Box<Nodo> {
    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(libro)),
        Some(n) => n,
    };

    let isbn_nuevo = libro.isbn;

    if isbn_nuevo < nodo.libro.isbn {
        nodo.izquierdo = Some(insertar(nodo.izquierdo.take(), libro));
    } else if isbn_nuevo > nodo.libro.isbn {
        nodo.derecho = Some(insertar(nodo.derecho.take(), libro));
    } else {
        return nodo;
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    if balance > 1 && isbn_nuevo < nodo.izquierdo.as_ref().unwrap().libro.isbn {
        return rotar_derecha(nodo);
    }
    if balance < -1 && isbn_nuevo > nodo.derecho.as_ref().unwrap().libro.isbn {
        return rotar_izquierda(nodo);
    }
    if balance > 1 && isbn_nuevo > nodo.izquierdo.as_ref().unwrap().libro.isbn {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }
    if balance < -1 && isbn_nuevo < nodo.derecho.as_ref().unwrap().libro.isbn {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }
    nodo
}

// FASE 2: Motor de Consulta 
// Busca un libro por ISBN de manera eficiente devolviendo una referencia.
fn buscar(nodo: &Option<Box<Nodo>>, isbn: u32) -> Option<&Libro> {
    match nodo {
        None => None,
        Some(n) => {
            if isbn == n.libro.isbn {
                Some(&n.libro)
            } else if isbn < n.libro.isbn {
                buscar(&n.izquierdo, isbn)
            } else {
                buscar(&n.derecho, isbn)
            }
        }
    }
}

fn encontrar_minimo(nodo: &Box<Nodo>) -> Libro {
    match &nodo.izquierdo {
        None => nodo.libro.clone(),
        Some(izq) => encontrar_minimo(izq),
    }
}

//FASE 3: Mantenimiento (Eliminación) 
// Elimina un nodo y reequilibra el árbol para mantener la propiedad AVL
fn eliminar(nodo_opt: Option<Box<Nodo>>, isbn: u32) -> Option<Box<Nodo>> {
    let mut nodo = match nodo_opt {
        None => return None,
        Some(n) => n,
    };

    if isbn < nodo.libro.isbn {
        nodo.izquierdo = eliminar(nodo.izquierdo.take(), isbn);
    } else if isbn > nodo.libro.isbn {
        nodo.derecho = eliminar(nodo.derecho.take(), isbn);
    } else {
        if nodo.izquierdo.is_none() {
            return nodo.derecho;
        } else if nodo.derecho.is_none() {
            return nodo.izquierdo;
        }

        let sucesor_libro = encontrar_minimo(nodo.derecho.as_ref().unwrap());
        nodo.libro = sucesor_libro.clone();
        nodo.derecho = eliminar(nodo.derecho.take(), sucesor_libro.isbn);
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    if balance > 1 && obtener_balance(nodo.izquierdo.as_ref().unwrap()) >= 0 {
        return Some(rotar_derecha(nodo));
    }
    if balance > 1 && obtener_balance(nodo.izquierdo.as_ref().unwrap()) < 0 {
        let izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(izq));
        return Some(rotar_derecha(nodo));
    }
    if balance < -1 && obtener_balance(nodo.derecho.as_ref().unwrap()) <= 0 {
        return Some(rotar_izquierda(nodo));
    }
    if balance < -1 && obtener_balance(nodo.derecho.as_ref().unwrap()) > 0 {
        let der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(der));
        return Some(rotar_izquierda(nodo));
    }

    Some(nodo)
}

//FASE 4: Funcionalidades Extendidas 
// Filtra los libros que se encuentran dentro de un rango específico
fn buscar_rango<'a>(nodo: &'a Option<Box<Nodo>>, min: u32, max: u32, res: &mut Vec<&'a Libro>) {
    if let Some(n) = nodo {
        if n.libro.isbn > min {
            buscar_rango(&n.izquierdo, min, max, res);
        }
        if n.libro.isbn >= min && n.libro.isbn <= max {
            res.push(&n.libro);
        }
        if n.libro.isbn < max {
            buscar_rango(&n.derecho, min, max, res);
        }
    }
}

fn imprimir(nodo: &Option<Box<Nodo>>, nivel: usize) {
    if let Some(n) = nodo {
        imprimir(&n.derecho, nivel + 1);
        println!("{:indent$}[ISBN: {}] {}", "", n.libro.isbn, n.libro.titulo, indent = nivel * 4);
        imprimir(&n.izquierdo, nivel + 1);
    }
}

fn main() {
    let mut raiz: Option<Box<Nodo>> = None;
    let datos = vec![
        (10, "El Quijote"), (20, "1984"), (30, "Hamlet"),
        (5, "Fahrenheit 451"), (2, "La Odisea"), (25, "El Principito"),
    ];

    println!("--- Sistema de Inventario de Librería (AVL) ---");
    for (isbn, titulo) in datos {
        let libro = Libro { isbn, titulo: titulo.to_string() };
        raiz = Some(insertar(raiz.take(), libro));
    }
    imprimir(&raiz, 0);

    println!("\n--- Fase 2: Búsqueda ---");
    if let Some(l) = buscar(&raiz, 25) {
        println!("Encontrado: {} (ISBN: {})", l.titulo, l.isbn);
    }

    println!("\n--- Fase 3: Eliminación (ISBN: 20) ---");
    raiz = eliminar(raiz.take(), 20);
    imprimir(&raiz, 0);

    println!("\n--- Fase 4: Búsqueda por Rango ---");
    let mut rango = Vec::new();
    buscar_rango(&raiz, 10, 30, &mut rango);
    for l in rango {
        println!("Rango: {} (ISBN: {})", l.titulo, l.isbn);
    }
}