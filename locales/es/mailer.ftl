hello = Hola
-welcome-to-bofe = ¡Bienvenido a Bofe!

new-confirmation-email-body =
    {-hello} @{$username},

    Use este código para {$action
        [confirm_your_email] confirmar tu correo electrónico
        [confirm_your_login] confirmar tu inicio de sesión
        [reset_your_password] restablecer tu contraseña
        *[other] {$action}
    }:

    {$code}

    Si no reconoces esta acción, puedes ignorar este mensaje.

new-confirmation-email-subject = Código de confirmación

new-session-email-body =
    {-hello} @{$username},

    Alguien ha iniciado una nueva sesión desde:

    {$location}

    Si reconoces esta acción, puedes ignorar este mensaje.

    Si no, por favor contáctanos a la siguiente dirección de correo electrónico: {$support-email}

new-session-subject = Nueva sesión iniciada

welcome-email-body =
    Hola @{$username},

    {-welcome-to-bofe}

    Si tienes alguna pregunta, por favor contáctanos en la siguiente dirección de correo electrónico: {$support-email}

welcome-email-subject = {-welcome-to-bofe}
